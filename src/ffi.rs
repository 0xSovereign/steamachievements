use crate::error::SteamApiError;
use crate::steam_interfaces::{FnCreateInterface, FnSteamBGetCallback, FnSteamFreeLastCallback};
use crate::utils;
use libloading::{Library, Symbol};
use log::{debug, info};
use once_cell::sync::Lazy;
use std::env;
use std::ffi::CString;

#[cfg(target_pointer_width = "64")]
const STEAM_CLIENT_DLL: &str = "steamclient64.dll";
#[cfg(target_pointer_width = "32")]
const STEAM_CLIENT_DLL: &str = "steamclient.dll";

pub static STEAM_CLIENT_VERSION: Lazy<CString> =
    Lazy::new(|| CString::new("SteamClient012").unwrap());
pub static STEAM_APPS_VERSION: Lazy<CString> =
    Lazy::new(|| CString::new("STEAMAPPS_INTERFACE_VERSION008").unwrap());
pub static STEAM_USER_STATS_VERSION: Lazy<CString> =
    Lazy::new(|| CString::new("STEAMUSERSTATS_INTERFACE_VERSION012").unwrap());
pub static STEAM_USER_VERSION: Lazy<CString> = Lazy::new(|| CString::new("SteamUser021").unwrap());

pub struct SteamApiHandles {
    _library: &'static Library,
    pub create_interface: Symbol<'static, FnCreateInterface>,
    pub get_callback: Symbol<'static, FnSteamBGetCallback>,
    pub free_last_callback: Symbol<'static, FnSteamFreeLastCallback>,
}

impl SteamApiHandles {
    pub fn new() -> Result<Self, SteamApiError> {
        let steam_path = utils::get_steam_path()?;
        let dll_path = steam_path.join(STEAM_CLIENT_DLL);

        let original_dir = env::current_dir().map_err(SteamApiError::WorkingDirectoryChange)?;
        env::set_current_dir(&steam_path).map_err(SteamApiError::WorkingDirectoryChange)?;

        let library = Box::new(unsafe { Library::new(&dll_path) }?);
        let library_static: &'static Library = Box::leak(library);

        env::set_current_dir(&original_dir).map_err(SteamApiError::WorkingDirectoryChange)?;
        info!("Loaded {} from {}", STEAM_CLIENT_DLL, dll_path.display());

        unsafe {
            let create_interface: Symbol<'static, FnCreateInterface> =
                library_static.get(b"CreateInterface\0")?;
            let get_callback: Symbol<'static, FnSteamBGetCallback> =
                library_static.get(b"Steam_BGetCallback\0")?;
            let free_last_callback: Symbol<'static, FnSteamFreeLastCallback> =
                library_static.get(b"Steam_FreeLastCallback\0")?;

            debug!("Symbols loaded.");

            Ok(SteamApiHandles {
                _library: library_static,
                create_interface,
                get_callback,
                free_last_callback,
            })
        }
    }
}
