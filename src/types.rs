use crate::steam_interfaces::UserStatsReceived_t;
use std::collections::BTreeMap;
use std::os::raw::c_int;
use std::sync::mpsc::Sender;
use std::sync::{Arc, Mutex};
use std::thread::JoinHandle;

#[derive(Clone)]
pub struct Achievement {
    pub id: String,
    pub name: String,
    pub achieved: bool,
}

pub type CallbackListener = Sender<UserStatsReceived_t>;
pub type CallbackManager = Arc<Mutex<BTreeMap<c_int, CallbackListener>>>;

pub struct CallbackThread {
    pub join_handle: Option<JoinHandle<()>>,
    pub shutdown_signal: Sender<()>,
}
