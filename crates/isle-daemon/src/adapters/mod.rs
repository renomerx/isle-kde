//! Platform adapters: capability-detected, event-driven, never polling.

pub mod audio;
pub mod backlight;
pub mod klipper;
pub mod mpris;
pub mod notify_mirror;
pub mod sysmon;

use crate::state::Shared;

/// Re-apply settings that affect adapters (called after Settings1 changes).
pub async fn apply_settings(state: &Shared, conn: &zbus::Connection) {
    // Media lyrics toggle is pushed by the frontend (SetLyrics); nothing else
    // to do today. Kept as the single hook for future adapter reconfiguration.
    let _ = (state, conn);
}
