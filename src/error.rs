use std::error::Error;
use std::fmt;
use std::path::PathBuf;
use std::sync::mpsc::RecvTimeoutError;

#[derive(Debug)]
pub enum SteamApiError {
    Registry(std::io::Error),
    SteamNotFound,
    InterfaceNotFound(String),
    DllLoad {
        path: PathBuf,
        source: libloading::Error,
    },
    InvalidPath(String),
    PathCanonicalization(std::io::Error),
    WorkingDirectoryChange(std::io::Error),
    InvalidAchievementName(String),
    NoAchievementsFound,
    StatsRequestFailed,
    CallbackTimeout(RecvTimeoutError),
    UserNotLoggedOn,
}

impl fmt::Display for SteamApiError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            SteamApiError::Registry(e) => write!(f, "Registry error: {}", e),
            SteamApiError::SteamNotFound => {
                write!(
                    f,
                    "Could not find Steam installation path in registry, Steam probably isn't installed."
                )
            }
            SteamApiError::InterfaceNotFound(iface) => {
                write!(f, "Failed to create Steam interface: {}", iface)
            }
            SteamApiError::DllLoad { path, source } => {
                write!(
                    f,
                    "Failed to load DLL from path '{}': {}",
                    path.display(),
                    source
                )
            }
            SteamApiError::InvalidPath(path) => {
                write!(f, "The path found in registry is invalid: {}", path)
            }
            SteamApiError::PathCanonicalization(e) => {
                write!(f, "Could not resolve DLL path: {}", e)
            }
            SteamApiError::WorkingDirectoryChange(e) => {
                write!(f, "Failed to change working directory: {}", e)
            }
            SteamApiError::InvalidAchievementName(name) => {
                write!(f, "The achievement name '{}' is invalid.", name)
            }
            SteamApiError::NoAchievementsFound => {
                write!(f, "No achievements found for the game.")
            }
            SteamApiError::StatsRequestFailed => {
                write!(
                    f,
                    "Steam reported failure to request stats. The request may have been invalid."
                )
            }
            SteamApiError::CallbackTimeout(e) => {
                write!(f, "Timed out waiting for Steam callback: {}", e)
            }
            SteamApiError::UserNotLoggedOn => {
                write!(f, "Please log into Steam.")
            }
        }
    }
}

impl Error for SteamApiError {}

impl From<RecvTimeoutError> for SteamApiError {
    fn from(e: RecvTimeoutError) -> Self {
        SteamApiError::CallbackTimeout(e)
    }
}

impl From<std::ffi::NulError> for SteamApiError {
    fn from(e: std::ffi::NulError) -> Self {
        SteamApiError::InvalidAchievementName(e.to_string())
    }
}

impl From<libloading::Error> for SteamApiError {
    fn from(e: libloading::Error) -> Self {
        SteamApiError::DllLoad {
            path: "Unknown".into(),
            source: e,
        }
    }
}
