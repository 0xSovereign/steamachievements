use crate::error::SteamApiError;
use crate::ffi;
use crate::steam_interfaces::{
    CallbackMessage, FnSteamBGetCallback, FnSteamFreeLastCallback, HSteamPipe, ISteamApps,
    ISteamClient, ISteamUser, ISteamUserStats, USER_STATS_RECEIVED, UserStatsReceived_t,
};
use crate::types::{Achievement, CallbackManager, CallbackThread};
use libloading::Symbol;
use log::{debug, info, trace, warn};
use std::collections::BTreeMap;
use std::env;
use std::ffi::{CStr, CString};
use std::os::raw::{c_char, c_int};
use std::sync::mpsc::{self, Receiver};
use std::thread;
use std::time::Duration;

pub struct SteamApi {
    user_stats: *mut ISteamUserStats,
    apps: *mut ISteamApps,
    callback_manager: CallbackManager,
    callback_thread: CallbackThread,
    pub achievement_app_id: u32,
}

unsafe impl Send for SteamApi {}
unsafe impl Sync for SteamApi {}

impl SteamApi {
    pub fn new(base_app_id: u32) -> Result<Self, SteamApiError> {
        let mut base_api = Self::init_for_app_id(base_app_id)?;

        debug!("Requesting stats for App ID...");
        base_api.request_stats()?;

        if !base_api.get_achievement_names().is_empty() {
            info!(
                "Found achievements on base App ID {}. Success!",
                base_app_id
            );
            return Ok(base_api);
        }

        warn!("No achievements found on App ID.");
        let dlc_app_ids = base_api.get_dlc_app_ids();
        for dlc_id in dlc_app_ids {
            base_api.shutdown();
            if let Ok(dlc_api) = Self::init_for_app_id(dlc_id) {
                dlc_api.request_stats()?;
                if !dlc_api.get_achievement_names().is_empty() {
                    return Ok(dlc_api);
                }
            }
        }

        Err(SteamApiError::NoAchievementsFound)
    }

    fn init_for_app_id(app_id: u32) -> Result<Self, SteamApiError> {
        let mut exe_path = env::current_exe().map_err(SteamApiError::PathCanonicalization)?;
        exe_path.pop();
        let app_id_path = exe_path.join("steam_appid.txt");
        std::fs::write(&app_id_path, app_id.to_string())
            .map_err(SteamApiError::WorkingDirectoryChange)?;
        debug!("Created {} for App ID: {}", app_id_path.display(), app_id);

        let handles = ffi::SteamApiHandles::new()?;

        debug!("Creating interfaces...");
        let client_ptr =
            (handles.create_interface)(ffi::STEAM_CLIENT_VERSION.as_ptr(), std::ptr::null_mut());
        if client_ptr.is_null() {
            return Err(SteamApiError::InterfaceNotFound("ISteamClient".to_string()));
        }
        let client = client_ptr as *mut ISteamClient;
        debug!("ISteamClient OK");

        let pipe = unsafe { ((*(*client).vtable).CreateSteamPipe)(client) };
        let user_handle = unsafe { ((*(*client).vtable).ConnectToGlobalUser)(client, pipe) };

        let user_ptr = unsafe {
            ((*(*client).vtable).GetISteamUser)(
                client,
                user_handle,
                pipe,
                ffi::STEAM_USER_VERSION.as_ptr(),
            ) as *mut ISteamUser
        };
        if user_ptr.is_null() {
            return Err(SteamApiError::InterfaceNotFound("ISteamUser".to_string()));
        }

        if !unsafe { ((*(*user_ptr).vtable).BLoggedOn)(user_ptr) } {
            return Err(SteamApiError::UserNotLoggedOn);
        }
        debug!("ISteamUser OK");

        let apps_ptr = unsafe {
            ((*(*client).vtable).GetISteamApps)(
                client,
                user_handle,
                pipe,
                ffi::STEAM_APPS_VERSION.as_ptr(),
            ) as *mut ISteamApps
        };
        if apps_ptr.is_null() {
            return Err(SteamApiError::InterfaceNotFound("ISteamApps".to_string()));
        }

        let user_stats_ptr = unsafe {
            ((*(*client).vtable).GetISteamUserStats)(
                client,
                user_handle,
                pipe,
                ffi::STEAM_USER_STATS_VERSION.as_ptr(),
            ) as *mut ISteamUserStats
        };
        if user_stats_ptr.is_null() {
            return Err(SteamApiError::InterfaceNotFound(
                "ISteamUserStats".to_string(),
            ));
        }

        debug!(
            "Pausing for 1 second to allow Steam client to start up. Oddly enough it can fuck up."
        );
        thread::sleep(Duration::from_secs(1));

        let callback_manager = std::sync::Arc::new(std::sync::Mutex::new(BTreeMap::new()));
        let (shutdown_tx, shutdown_rx) = mpsc::channel();
        let thread_manager = std::sync::Arc::clone(&callback_manager);

        let join_handle = Some(thread::spawn(move || {
            callback_loop(
                pipe,
                handles.get_callback,
                handles.free_last_callback,
                thread_manager,
                shutdown_rx,
            );
        }));

        info!("Steam API initialized for: {}.", app_id);
        Ok(SteamApi {
            user_stats: user_stats_ptr,
            apps: apps_ptr,
            callback_manager,
            callback_thread: CallbackThread {
                join_handle,
                shutdown_signal: shutdown_tx,
            },
            achievement_app_id: app_id,
        })
    }

    pub fn shutdown(&mut self) {
        if let Some(handle) = self.callback_thread.join_handle.take() {
            let _ = self.callback_thread.shutdown_signal.send(());
            let _ = handle.join();
        }
    }

    pub fn get_all_achievements(&self) -> Vec<Achievement> {
        let mut achievements = Vec::new();
        let num_achievements =
            unsafe { ((*(*self.user_stats).vtable).GetNumAchievements)(self.user_stats) };

        for i in 0..num_achievements {
            let id = unsafe {
                CStr::from_ptr(((*(*self.user_stats).vtable).GetAchievementName)(
                    self.user_stats,
                    i,
                ))
            }
            .to_string_lossy()
            .into_owned();

            let name = self.get_achievement_display_attribute(&id, "name");

            let mut achieved = false;
            let c_id = CString::new(id.as_str()).unwrap();
            unsafe {
                ((*(*self.user_stats).vtable).GetAchievement)(
                    self.user_stats,
                    c_id.as_ptr(),
                    &mut achieved,
                );
            }

            achievements.push(Achievement { id, name, achieved });
        }
        achievements
    }

    pub fn set_achievement(&self, name: &str) -> Result<bool, SteamApiError> {
        let c_name = CString::new(name)?;
        Ok(unsafe {
            ((*(*self.user_stats).vtable).SetAchievement)(self.user_stats, c_name.as_ptr())
        })
    }

    pub fn clear_achievement(&self, name: &str) -> Result<bool, SteamApiError> {
        let c_name = CString::new(name)?;
        Ok(unsafe {
            ((*(*self.user_stats).vtable).ClearAchievement)(self.user_stats, c_name.as_ptr())
        })
    }

    pub fn store_stats(&self) -> bool {
        unsafe { ((*(*self.user_stats).vtable).StoreStats)(self.user_stats) }
    }

    fn request_stats(&self) -> Result<(), SteamApiError> {
        let receiver = self.wait_for_callback(USER_STATS_RECEIVED);

        if !unsafe { ((*(*self.user_stats).vtable).RequestCurrentStats)(self.user_stats) } {
            return Err(SteamApiError::StatsRequestFailed);
        }
        debug!("ISteamUserStats::RequestCurrentStats returned: true");

        debug!(
            "Waiting for UserStatsReceived_t (ID: {}) callback",
            USER_STATS_RECEIVED
        );
        let result_data = receiver.recv_timeout(Duration::from_secs(10))?;

        let (game_id, result_code, user_id) = (
            result_data.m_nGameID,
            result_data.m_eResult,
            result_data.m_steamIDUser,
        );
        debug!(
            "Main thread received data via channel: GameID={}, Result={}, UserID={}",
            game_id, result_code, user_id
        );

        if result_code == 1 {
            info!("Received UserStatsReceived_t callback.");
            Ok(())
        } else {
            warn!(
                "UserStatsReceived_t callback returned an error: {}",
                result_code
            );
            Err(SteamApiError::StatsRequestFailed)
        }
    }

    fn wait_for_callback(&self, callback_id: c_int) -> Receiver<UserStatsReceived_t> {
        let (tx, rx) = mpsc::channel();
        self.callback_manager
            .lock()
            .unwrap()
            .insert(callback_id, tx);
        rx
    }

    fn get_achievement_display_attribute(&self, ach_name: &str, key: &str) -> String {
        let c_ach_name = CString::new(ach_name).unwrap();
        let c_key = CString::new(key).unwrap();
        unsafe {
            let value_ptr = ((*(*self.user_stats).vtable).GetAchievementDisplayAttribute)(
                self.user_stats,
                c_ach_name.as_ptr(),
                c_key.as_ptr(),
            );
            if value_ptr.is_null() {
                String::new()
            } else {
                CStr::from_ptr(value_ptr).to_string_lossy().into_owned()
            }
        }
    }

    fn get_achievement_names(&self) -> Vec<String> {
        let num_achievements =
            unsafe { ((*(*self.user_stats).vtable).GetNumAchievements)(self.user_stats) };
        (0..num_achievements)
            .map(|i| {
                unsafe {
                    CStr::from_ptr(((*(*self.user_stats).vtable).GetAchievementName)(
                        self.user_stats,
                        i,
                    ))
                }
                .to_string_lossy()
                .into_owned()
            })
            .collect()
    }

    fn get_dlc_app_ids(&self) -> Vec<u32> {
        let mut dlc_app_ids = Vec::new();
        let dlc_count = unsafe { ((*(*self.apps).vtable).GetDLCCount)(self.apps) };
        for i in 0..dlc_count {
            let mut app_id: u32 = 0;
            let mut available: bool = false;
            let mut name_buffer: Vec<c_char> = vec![0; 255];
            if unsafe {
                ((*(*self.apps).vtable).GetDLCDataByIndex)(
                    self.apps,
                    i,
                    &mut app_id,
                    &mut available,
                    name_buffer.as_mut_ptr(),
                    name_buffer.len() as c_int,
                )
            } {
                if available
                    && unsafe { ((*(*self.apps).vtable).IsDlcInstalled)(self.apps, app_id) }
                {
                    dlc_app_ids.push(app_id);
                }
            }
        }
        dlc_app_ids
    }
}

impl Drop for SteamApi {
    fn drop(&mut self) {
        self.shutdown();
        info!("SteamApi instance dropped.");
    }
}

fn callback_loop(
    pipe: HSteamPipe,
    get_callback: Symbol<FnSteamBGetCallback>,
    free_last_callback: Symbol<FnSteamFreeLastCallback>,
    manager: CallbackManager,
    shutdown_rx: Receiver<()>,
) {
    let mut msg = CallbackMessage {
        m_hSteamUser: 0,
        m_iCallback: 0,
        m_pubParam: std::ptr::null_mut(),
        m_cubParam: 0,
    };
    loop {
        if shutdown_rx.try_recv().is_ok() {
            debug!("Callback thread received shutdown signal.");
            break;
        }

        while get_callback(pipe, &mut msg) {
            let callback_id = msg.m_iCallback;
            trace!("Callback thread received message: ID={}", callback_id);
            if callback_id == USER_STATS_RECEIVED {
                if let Some(sender) = manager.lock().unwrap().remove(&callback_id) {
                    let data = unsafe {
                        std::ptr::read_unaligned(msg.m_pubParam as *const UserStatsReceived_t)
                    };
                    let (game_id, result, user_id) =
                        (data.m_nGameID, data.m_eResult, data.m_steamIDUser);
                    debug!(
                        "Callback thread received data: GameID={}, Result={}, UserID={}",
                        game_id, result, user_id
                    );

                    if let Err(e) = sender.send(data) {
                        warn!("Failed to send callback message to listener: {}", e);
                    }
                }
            }
            free_last_callback(pipe);
        }
        thread::sleep(Duration::from_millis(16));
    }
}
