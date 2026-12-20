//! Brightness adapter: sysfs backlight + **udev netlink** (kernel uevents,
//! zero polling). Capability: `/sys/class/backlight/*` (laptops). External
//! monitors via DDC/CI are out of scope in v1 (documented).

use std::os::fd::AsRawFd;

use crate::state::{BrightnessState, Shared};

const NETLINK_KOBJECT_UEVENT: i32 = 15;

pub struct Backlight {
    pub dir: std::path::PathBuf,
    pub max: u32,
}

/// First usable backlight device (sorted for determinism).
pub fn find_backlight() -> Option<Backlight> {
    let mut dirs: Vec<std::path::PathBuf> = std::fs::read_dir("/sys/class/backlight")
        .ok()?
        .filter_map(|e| e.ok())
        .map(|e| e.path())
        .collect();
    dirs.sort();
    for dir in dirs {
        let max: u32 = std::fs::read_to_string(dir.join("max_brightness"))
            .ok()?
            .trim()
            .parse()
            .ok()?;
        if max > 0 {
            return Some(Backlight { dir, max });
        }
    }
    None
}

fn read_percent(b: &Backlight) -> i32 {
    let cur: u32 = std::fs::read_to_string(b.dir.join("brightness"))
        .ok()
        .and_then(|s| s.trim().parse().ok())
        .unwrap_or(0);
    ((cur as f64 / b.max as f64) * 100.0).round() as i32
}

pub async fn start(state: Shared, conn: zbus::Connection) {
    let Some(bl) = find_backlight() else {
        log::info!("/sys/class/backlight empty — brightness features hidden");
        let mut b = state.brightness.lock().unwrap_or_else(|e| e.into_inner());
        *b = BrightnessState { available: false, ..Default::default() };
        drop(b);
        publish(&state, &conn).await;
        return;
    };
    {
        let mut b = state.brightness.lock().unwrap_or_else(|e| e.into_inner());
        *b = BrightnessState {
            available: true,
            percent: read_percent(&bl),
            device: bl.dir.file_name().map(|f| f.to_string_lossy().into_owned()).unwrap_or_default(),
        };
    }
    publish(&state, &conn).await;

    // udev netlink: kernel uevents. SUBSYSTEM=backlight events signal changes
    // made by ANY client (PowerDevil, keys, other tools) — zero polling.
    loop {
        let Ok(mut fd) = UdevSocket::open() else {
            log::info!("udev netlink unavailable — brightness updates on demand only");
            return;
        };
        while let Some(event) = fd.next_event().await {
            if event.contains("SUBSYSTEM=backlight") {
                {
                    let mut b = state.brightness.lock().unwrap_or_else(|e| e.into_inner());
                    b.percent = read_percent(&bl);
                }
                publish(&state, &conn).await;
            }
        }
    }
}

/// Minimal NETLINK_KOBJECT_UEVENT socket (group 1 = kernel uevents).
struct UdevSocket {
    sock: std::net::UdpSocket,
}

impl UdevSocket {
    fn open() -> std::io::Result<UdevSocket> {
        // std has no netlink; libc it is (NETLINK_KOBJECT_UEVENT, group 1).
        let fd = unsafe { libc::socket(libc::AF_NETLINK, libc::SOCK_DGRAM | libc::SOCK_CLOEXEC, NETLINK_KOBJECT_UEVENT) };
        if fd < 0 {
            return Err(std::io::Error::last_os_error());
        }
        let mut addr: libc::sockaddr_nl = unsafe { std::mem::zeroed() };
        addr.nl_family = libc::AF_NETLINK as u16;
        addr.nl_groups = 1;
        let r = unsafe {
            libc::bind(
                fd,
                &addr as *const libc::sockaddr_nl as *const libc::sockaddr,
                std::mem::size_of::<libc::sockaddr_nl>() as u32,
            )
        };
        if r < 0 {
            let e = std::io::Error::last_os_error();
            unsafe { libc::close(fd) };
            return Err(e);
        }
        let sock = unsafe { std::net::UdpSocket::from_raw_fd_owned(fd) };
        Ok(UdevSocket { sock })
    }

    /// Wait for the next uevent (async via spawn_blocking on recv).
    async fn next_event(&mut self) -> Option<String> {
        let fd = self.sock.as_raw_fd();
        let res = tokio::task::spawn_blocking(move || {
            let mut buf = [0u8; 4096];
            let n = unsafe { libc::recv(fd, buf.as_mut_ptr() as *mut libc::c_void, buf.len(), 0) };
            if n <= 0 {
                return None;
            }
            Some(String::from_utf8_lossy(&buf[..n as usize]).into_owned())
        })
        .await
        .ok()??;
        Some(res)
    }
}

trait FromRawFdOwned: Sized {
    unsafe fn from_raw_fd_owned(fd: i32) -> Self;
}

impl FromRawFdOwned for std::net::UdpSocket {
    unsafe fn from_raw_fd_owned(fd: i32) -> Self {
        use std::os::fd::FromRawFd;
        <std::net::UdpSocket as FromRawFd>::from_raw_fd(fd)
    }
}

pub async fn set_percent(state: &Shared, conn: &zbus::Connection, percent: i32) -> zbus::fdo::Result<()> {
    let Some(bl) = find_backlight() else {
        return Err(crate::jsonbus::err_unavailable("no backlight device"));
    };
    let pct = percent.clamp(1, 100); // never 0: keep the panel visible
    let value = ((pct as f64 / 100.0) * bl.max as f64).round() as u32;
    std::fs::write(bl.dir.join("brightness"), value.to_string())
        .map_err(|e| zbus::fdo::Error::Failed(format!("write brightness: {e}")))?;
    {
        let mut b = state.brightness.lock().unwrap_or_else(|e| e.into_inner());
        b.percent = pct;
    }
    publish(state, conn).await;
    Ok(())
}

pub async fn publish(state: &Shared, conn: &zbus::Connection) {
    let st = {
        let b = state.brightness.lock().unwrap_or_else(|e| e.into_inner());
        serde_json::to_string(&*b).unwrap_or_default()
    };
    let _ = crate::jsonbus::emit_props(
        conn,
        &format!("{}.Brightness1", crate::state::IFACE_ROOT),
        &[("State", st.clone())],
    )
    .await;
    let _ = crate::jsonbus::emit_signal(
        conn,
        &format!("{}.Brightness1", crate::state::IFACE_ROOT),
        "Changed",
        &st,
    )
    .await;
}
