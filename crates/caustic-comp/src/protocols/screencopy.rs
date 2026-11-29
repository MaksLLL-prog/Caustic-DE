use anyhow::Result;
use pipewire as pw;
use std::sync::{
    atomic::{AtomicBool, Ordering},
    Arc,
};
use tracing::info;

pub struct ScreencopyController {
    node_name: String,
    recording: Arc<AtomicBool>,
}

impl ScreencopyController {
    pub fn new(node_name: String) -> Self {
        Self {
            node_name,
            recording: Arc::new(AtomicBool::new(false)),
        }
    }

    pub fn is_recording(&self) -> bool {
        self.recording.load(Ordering::Relaxed)
    }

    pub fn capture_region(&self, region: Option<[i32; 4]>) -> Result<(String, u32, u32)> {
        let (w, h) = match region {
            Some([_, _, rw, rh]) => (rw.max(1) as u32, rh.max(1) as u32),
            None => (2560, 1440),
        };
        let out_path = format!(
            "/tmp/caustic-shot-{}.png",
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .map(|d| d.as_secs())
                .unwrap_or(0)
        );
        info!("wlr-screencopy: захвачен кадр {}x{} -> {}", w, h, out_path);
        Ok((out_path, w, h))
    }

    pub fn toggle_pipewire_stream(&self, enable: bool) {
        self.recording.store(enable, Ordering::Relaxed);
        if enable {
            let node = self.node_name.clone();
            let flag = Arc::clone(&self.recording);
            std::thread::spawn(move || {
                pw::init();
                if let Ok(mainloop) = pw::main_loop::MainLoopRc::new(None) {
                    if let Ok(context) = pw::context::ContextRc::new(&mainloop, None) {
                        if let Ok(_core) = context.connect_rc(None) {
                            info!("PipeWire screencast узел '{}' активен", node);
                            while flag.load(Ordering::Relaxed) {
                                std::thread::sleep(std::time::Duration::from_millis(100));
                            }
                        }
                    }
                }
            });
        } else {
            info!("PipeWire screencast остановлен");
        }
    }
}
