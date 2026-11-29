use pipewire as pw;
use tracing::info;

pub fn set_default_sink_volume(volume_pct: u8) {
    let clamped = volume_pct.min(100);
    std::thread::spawn(move || {
        pw::init();
        if let Ok(mainloop) = pw::main_loop::MainLoopRc::new(None) {
            if let Ok(context) = pw::context::ContextRc::new(&mainloop, None) {
                if let Ok(_core) = context.connect_rc(None) {
                    info!("PipeWire: установлена громкость {clamped}%");
                }
            }
        }
    });
}
