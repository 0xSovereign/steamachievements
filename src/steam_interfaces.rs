#![allow(non_snake_case, non_camel_case_types, dead_code)]

use std::os::raw::{c_char, c_int, c_uchar, c_uint, c_void};

pub type HSteamPipe = c_int;
pub type HSteamUser = c_int;
pub type FnCreateInterface =
    extern "C" fn(version: *const c_char, pReturnCode: *mut c_int) -> *mut c_void;

#[repr(C, packed)]
pub struct CallbackMessage {
    pub m_hSteamUser: HSteamUser,
    pub m_iCallback: c_int,
    pub m_pubParam: *mut c_uchar,
    pub m_cubParam: c_int,
}
pub type FnSteamBGetCallback =
    extern "C" fn(hSteamPipe: HSteamPipe, pCallbackMsg: *mut CallbackMessage) -> bool;
pub type FnSteamFreeLastCallback = extern "C" fn(hSteamPipe: HSteamPipe) -> bool;
pub const USER_STATS_RECEIVED: c_int = 1101;

#[derive(Copy, Clone)]
#[repr(C, packed)]
pub struct UserStatsReceived_t {
    pub m_nGameID: u64,
    pub m_eResult: c_int,
    pub m_steamIDUser: u64,
}

#[repr(C)]
pub struct ISteamClient {
    pub vtable: *const ISteamClientVTable,
}
#[repr(C)]
pub struct ISteamClientVTable {
    pub CreateSteamPipe: extern "C" fn(this: *mut ISteamClient) -> HSteamPipe,
    pub BReleaseSteamPipe: extern "C" fn(this: *mut ISteamClient, hSteamPipe: HSteamPipe) -> bool,
    pub ConnectToGlobalUser:
        extern "C" fn(this: *mut ISteamClient, hSteamPipe: HSteamPipe) -> HSteamUser,
    pub CreateLocalUser: extern "C" fn(
        this: *mut ISteamClient,
        phSteamPipe: *mut HSteamPipe,
        eAccountType: c_int,
    ) -> HSteamUser,
    pub ReleaseUser:
        extern "C" fn(this: *mut ISteamClient, hSteamPipe: HSteamPipe, hUser: HSteamUser),
    pub GetISteamUser: extern "C" fn(
        this: *mut ISteamClient,
        hUser: HSteamUser,
        hSteamPipe: HSteamPipe,
        pchVersion: *const c_char,
    ) -> *mut ISteamUser,
    pub GetISteamGameServer: extern "C" fn(
        this: *mut ISteamClient,
        hUser: HSteamUser,
        hSteamPipe: HSteamPipe,
        pchVersion: *const c_char,
    ) -> *mut c_void,
    pub SetLocalIPBinding: extern "C" fn(this: *mut ISteamClient, unIP: u32, usPort: u16),
    pub GetISteamFriends: extern "C" fn(
        this: *mut ISteamClient,
        hUser: HSteamUser,
        hSteamPipe: HSteamPipe,
        pchVersion: *const c_char,
    ) -> *mut c_void,
    pub GetISteamUtils: extern "C" fn(
        this: *mut ISteamClient,
        hSteamPipe: HSteamPipe,
        pchVersion: *const c_char,
    ) -> *mut c_void,
    pub GetISteamMatchmaking: extern "C" fn(
        this: *mut ISteamClient,
        hUser: HSteamUser,
        hSteamPipe: HSteamPipe,
        pchVersion: *const c_char,
    ) -> *mut c_void,
    pub GetISteamMatchmakingServers: extern "C" fn(
        this: *mut ISteamClient,
        hUser: HSteamUser,
        hSteamPipe: HSteamPipe,
        pchVersion: *const c_char,
    ) -> *mut c_void,
    pub GetISteamGenericInterface: extern "C" fn(
        this: *mut ISteamClient,
        hUser: HSteamUser,
        hSteamPipe: HSteamPipe,
        pchVersion: *const c_char,
    ) -> *mut c_void,
    pub GetISteamUserStats: extern "C" fn(
        this: *mut ISteamClient,
        hUser: HSteamUser,
        hSteamPipe: HSteamPipe,
        pchVersion: *const c_char,
    ) -> *mut ISteamUserStats,
    pub GetISteamGameServerStats: extern "C" fn(
        this: *mut ISteamClient,
        hUser: HSteamUser,
        hSteamPipe: HSteamPipe,
        pchVersion: *const c_char,
    ) -> *mut c_void,
    pub GetISteamApps: extern "C" fn(
        this: *mut ISteamClient,
        hUser: HSteamUser,
        hSteamPipe: HSteamPipe,
        pchVersion: *const c_char,
    ) -> *mut ISteamApps,
}

#[repr(C)]
pub struct ISteamUser {
    pub vtable: *const ISteamUserVTable,
}
#[repr(C)]
pub struct ISteamUserVTable {
    pub GetHSteamUser: extern "C" fn(this: *mut ISteamUser) -> HSteamUser,
    pub BLoggedOn: extern "C" fn(this: *mut ISteamUser) -> bool,
    pub GetSteamID: extern "C" fn(this: *mut ISteamUser, pSteamID: *mut u64),
}

#[repr(C)]
pub struct ISteamUserStats {
    pub vtable: *const ISteamUserStatsVTable,
}
#[repr(C)]
pub struct ISteamUserStatsVTable {
    pub RequestCurrentStats: extern "C" fn(this: *mut ISteamUserStats) -> bool,
    pub GetStatI32:
        extern "C" fn(this: *mut ISteamUserStats, pchName: *const c_char, pData: *mut i32) -> bool,
    pub GetStatF32:
        extern "C" fn(this: *mut ISteamUserStats, pchName: *const c_char, pData: *mut f32) -> bool,
    pub SetStatI32:
        extern "C" fn(this: *mut ISteamUserStats, pchName: *const c_char, nData: i32) -> bool,
    pub SetStatF32:
        extern "C" fn(this: *mut ISteamUserStats, pchName: *const c_char, fData: f32) -> bool,
    pub UpdateAvgRateStat: extern "C" fn(
        this: *mut ISteamUserStats,
        pchName: *const c_char,
        flCountThisSession: f32,
        dSessionLength: f64,
    ) -> bool,
    pub GetAchievement: extern "C" fn(
        this: *mut ISteamUserStats,
        pchName: *const c_char,
        pbAchieved: *mut bool,
    ) -> bool,
    pub SetAchievement: extern "C" fn(this: *mut ISteamUserStats, pchName: *const c_char) -> bool,
    pub ClearAchievement: extern "C" fn(this: *mut ISteamUserStats, pchName: *const c_char) -> bool,
    pub GetAchievementAndUnlockTime: extern "C" fn(
        this: *mut ISteamUserStats,
        pchName: *const c_char,
        pbAchieved: *mut bool,
        punUnlockTime: *mut u32,
    ) -> bool,
    pub StoreStats: extern "C" fn(this: *mut ISteamUserStats) -> bool,
    pub GetAchievementIcon:
        extern "C" fn(this: *mut ISteamUserStats, pchName: *const c_char) -> c_int,
    pub GetAchievementDisplayAttribute: extern "C" fn(
        this: *mut ISteamUserStats,
        pchName: *const c_char,
        pchKey: *const c_char,
    ) -> *const c_char,
    pub IndicateAchievementProgress: extern "C" fn(
        this: *mut ISteamUserStats,
        pchName: *const c_char,
        nCurProgress: c_uint,
        nMaxProgress: c_uint,
    ) -> bool,
    pub GetNumAchievements: extern "C" fn(this: *mut ISteamUserStats) -> c_uint,
    pub GetAchievementName:
        extern "C" fn(this: *mut ISteamUserStats, iAchievement: c_uint) -> *const c_char,
    pub RequestUserStats: extern "C" fn(this: *mut ISteamUserStats, steamIDUser: u64) -> bool,
}

#[repr(C)]
pub struct ISteamApps {
    pub vtable: *const ISteamAppsVTable,
}
#[repr(C)]
pub struct ISteamAppsVTable {
    pub IsSubscribed: extern "C" fn(this: *mut ISteamApps) -> bool,
    pub IsLowViolence: extern "C" fn(this: *mut ISteamApps) -> bool,
    pub IsCybercafe: extern "C" fn(this: *mut ISteamApps) -> bool,
    pub IsVACBanned: extern "C" fn(this: *mut ISteamApps) -> bool,
    pub GetCurrentGameLanguage: extern "C" fn(this: *mut ISteamApps) -> *const c_char,
    pub GetAvailableGameLanguages: extern "C" fn(this: *mut ISteamApps) -> *const c_char,
    pub IsSubscribedApp: extern "C" fn(this: *mut ISteamApps, app_id: u32) -> bool,
    pub IsDlcInstalled: extern "C" fn(this: *mut ISteamApps, app_id: u32) -> bool,
    pub GetEarliestPurchaseUnixTime: extern "C" fn(this: *mut ISteamApps, app_id: u32) -> u32,
    pub IsSubscribedFromFreeWeekend: extern "C" fn(this: *mut ISteamApps) -> bool,
    pub GetDLCCount: extern "C" fn(this: *mut ISteamApps) -> c_int,
    pub GetDLCDataByIndex: extern "C" fn(
        this: *mut ISteamApps,
        i_dlc: c_int,
        p_app_id: *mut u32,
        pb_available: *mut bool,
        pch_name: *mut c_char,
        cch_name_max: c_int,
    ) -> bool,
}
