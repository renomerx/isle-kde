//! Isle KDE — platform-independent domain logic.
//!
//! Behavioural contract: the Isle product spec and D-Bus API documented by
//! upstream `zickrian/isle` (GPL-3.0-or-later), re-implemented for KDE.
//! Every module is unit-tested; the daemon (`isled`) is the only consumer.

pub mod calendar;
pub mod clipboard;
pub mod lrc;
pub mod pomodoro;
pub mod reminders;
pub mod settings;
pub mod shelf;
pub mod store;
pub mod track;
pub mod todo;

/// Domain errors shared across stores.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Error {
    /// A limit documented by the D-Bus API was exceeded (names, counts, sizes).
    LimitsExceeded(String),
    /// The caller passed something the API refuses.
    InvalidArgs(String),
    /// Persistence failure (I/O).
    Io(String),
}

impl std::fmt::Display for Error {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Error::LimitsExceeded(m) => write!(f, "LimitsExceeded: {m}"),
            Error::InvalidArgs(m) => write!(f, "InvalidArgs: {m}"),
            Error::Io(m) => write!(f, "Io: {m}"),
        }
    }
}

impl std::error::Error for Error {}

pub type Result<T> = std::result::Result<T, Error>;
