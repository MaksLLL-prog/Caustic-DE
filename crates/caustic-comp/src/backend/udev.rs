use crate::state::{CausticState, OutputRuntime};
use anyhow::Result;
use calloop::EventLoop;
use caustic_common::protocol::VrrMode;
use smithay::{
    backend::{
        libinput::{LibinputInputBackend, LibinputSessionInterface},
        session::{libseat::LibSeatSession, Session},
        udev::UdevBackend,
    },
    output::{Mode, Output, PhysicalProperties, Scale, Subpixel},
    utils::Transform,
};
use tracing::info;

pub fn init_udev_backend(
    event_loop: &mut EventLoop<'static, CausticState>,
    state: &mut CausticState,
) -> Result<()> {
    let (session, notifier) = LibSeatSession::new()?;
    let seat_name = session.seat();
    info!("Активирована сессия libseat на {seat_name}");

    let udev_backend = UdevBackend::new(&seat_name)?;
    for (device_id, path) in udev_backend.device_list() {
        info!("Найден DRM GPU: {:?} ({})", device_id, path.display());
    }

    // Регистрация выводов из конфигурации [[outputs]] с дробным масштабом и VRR
    for out_cfg in state.config.outputs.clone() {
        let (w, h, hz) = parse_mode(&out_cfg.mode);
        let output = Output::new(
            out_cfg.name.clone(),
            PhysicalProperties {
                size: (597, 336).into(),
                subpixel: Subpixel::HorizontalRgb,
                make: "Caustic DRM".into(),
                model: out_cfg.name.clone(),
            },
        );

        let mode = Mode {
            size: (w as i32, h as i32).into(),
            refresh: (hz * 1000) as i32,
        };

        output.create_global::<CausticState>(&state.display_handle);
        output.change_current_state(
            Some(mode),
            Some(Transform::Normal),
            Some(Scale::Fractional(out_cfg.scale)),
            Some((out_cfg.position[0], out_cfg.position[1]).into()),
        );
        output.set_preferred(mode);
        state
            .space
            .map_output(&output, (out_cfg.position[0], out_cfg.position[1]));

        info!(
            "DRM-вывод {}: {}x{}@{}Hz · scale={:.2} · VRR={:?}",
            out_cfg.name, w, h, hz, out_cfg.scale, out_cfg.vrr
        );

        state.outputs.push(OutputRuntime {
            output,
            width: w,
            height: h,
            refresh_hz: hz,
            scale: out_cfg.scale,
            vrr: out_cfg.vrr,
        });
    }

    let mut libinput_ctx = smithay::reexports::input::Libinput::new_with_udev(
        LibinputSessionInterface::from(session.clone()),
    );
    libinput_ctx
        .udev_assign_seat(&seat_name)
        .map_err(|_| anyhow::anyhow!("Ошибка назначения seat в libinput"))?;

    let libinput_backend = LibinputInputBackend::new(libinput_ctx);
    event_loop
        .handle()
        .insert_source(libinput_backend, |event, _, comp_state| {
            // При активной блокировке ext-session-lock-v1 ввод направляется только на lock-поверхность
            if comp_state.lock_controller.is_locked() {
                return;
            }
            let _ = event;
        })
        .map_err(|e| anyhow::anyhow!("libinput insert_source: {}", e.error))?;

    event_loop
        .handle()
        .insert_source(notifier, |_, _, _| {})
        .map_err(|e| anyhow::anyhow!("session notifier insert_source: {}", e.error))?;
    event_loop
        .handle()
        .insert_source(udev_backend, |_, _, _| {})
        .map_err(|e| anyhow::anyhow!("udev insert_source: {}", e.error))?;

    Ok(())
}

pub fn apply_vrr_property(output_name: &str, vrr: VrrMode) {
    // В реальном DRM atomic commit устанавливается коннекторное свойство VRR_ENABLED
    info!("DRM atomic VRR для {output_name} -> {:?}", vrr);
}

fn parse_mode(raw: &str) -> (u32, u32, u32) {
    let (res, hz_str) = raw.split_once('@').unwrap_or(("2560x1440", "144"));
    let (w_str, h_str) = res.split_once('x').unwrap_or(("2560", "1440"));
    (
        w_str.parse().unwrap_or(2560),
        h_str.parse().unwrap_or(1440),
        hz_str.parse().unwrap_or(144),
    )
}
