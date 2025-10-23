#![cfg(target_os = "windows")]

use crate::error::SteamApiError;
use std::path::PathBuf;
use winreg::RegKey;
use winreg::enums::*;

pub(crate) fn get_steam_path() -> Result<PathBuf, SteamApiError> {
    let hkcu = RegKey::predef(HKEY_CURRENT_USER);
    let steam_key = hkcu
        .open_subkey("Software\\Valve\\Steam")
        .map_err(|_| SteamApiError::SteamNotFound)?;

    let steam_path_str: String = steam_key
        .get_value("SteamPath")
        .map_err(SteamApiError::Registry)?;

    Ok(PathBuf::from(steam_path_str))
}
