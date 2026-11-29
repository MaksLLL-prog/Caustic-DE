use crate::state::CausticState;
use smithay::{
    reexports::wayland_server::protocol::wl_output::WlOutput,
    wayland::session_lock::{
        LockSurface, SessionLockHandler, SessionLockManagerState, SessionLocker,
    },
};
use std::sync::{
    atomic::{AtomicBool, Ordering},
    Arc,
};
use tracing::{info, warn};

pub struct SessionLockController {
    pam_service: String,
    locked: Arc<AtomicBool>,
    active_locker: Option<SessionLocker>,
}

impl SessionLockController {
    pub fn new(pam_service: String) -> Self {
        Self {
            pam_service,
            locked: Arc::new(AtomicBool::new(false)),
            active_locker: None,
        }
    }

    pub fn is_locked(&self) -> bool {
        self.locked.load(Ordering::Relaxed)
    }

    pub fn lock(&mut self) {
        self.locked.store(true, Ordering::SeqCst);
        info!("ext-session-lock-v1: сессия заблокирована");
    }

    pub fn verify_pam_and_unlock(&mut self, username: &str, password: &str) -> bool {
        let Ok(mut auth) = pam::Authenticator::with_password(&self.pam_service) else {
            warn!("Не удалось открыть PAM-сервис {}", self.pam_service);
            return false;
        };
        auth.get_handler().set_credentials(username, password);
        if auth.authenticate().is_ok() {
            self.locked.store(false, Ordering::SeqCst);
            self.active_locker = None;
            info!("PAM-аутентификация успешна, сессия разблокирована");
            true
        } else {
            warn!("Неверный пароль PAM для пользователя {username}");
            false
        }
    }
}

impl SessionLockHandler for CausticState {
    fn lock_state(&mut self) -> &mut SessionLockManagerState {
        &mut self.session_lock_state
    }

    fn lock(&mut self, confirmation: SessionLocker) {
        self.lock_controller.active_locker = Some(confirmation);
        self.lock_controller.lock();
        if let Some(locker) = self.lock_controller.active_locker.take() {
            locker.lock();
        }
    }

    fn unlock(&mut self) {
        self.lock_controller.locked.store(false, Ordering::SeqCst);
        info!("ext-session-lock-v1: разблокировано клиентом");
    }

    fn new_surface(&mut self, _surface: LockSurface, _output: WlOutput) {
        info!("Создана lock-поверхность для вывода");
    }
}
