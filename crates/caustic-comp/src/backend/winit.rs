use crate::render::shaders::CausticShaderPipeline;
use crate::state::{CausticState, OutputRuntime};
use crate::window_mgmt::KeyAction;
use anyhow::Result;
use calloop::EventLoop;
use caustic_common::protocol::VrrMode;
use smithay::{
    backend::{
        input::{
            AbsolutePositionEvent, Axis, ButtonState, Event as _, InputEvent, KeyState, KeyboardKeyEvent,
            PointerAxisEvent, PointerButtonEvent,
        },
        renderer::{glow::GlowRenderer, utils::draw_render_elements, Frame, ImportDma, Renderer},
        winit::{self, WinitEvent},
    },
    desktop::{layer_map_for_output, space::space_render_elements, WindowSurfaceType},
    input::{
        keyboard::FilterResult,
        pointer::{AxisFrame, ButtonEvent, MotionEvent},
    },
    output::{Mode, Output, PhysicalProperties, Scale, Subpixel},
    reexports::wayland_server::protocol::wl_surface::WlSurface,
    utils::{Logical, Point, Rectangle, Transform, SERIAL_COUNTER},
    wayland::shell::wlr_layer::Layer,
};
use std::time::Duration;
use tracing::{info, warn};

pub fn init_winit_backend(
    event_loop: &mut EventLoop<'static, CausticState>,
    state: &mut CausticState,
) -> Result<()> {
    let (mut backend, winit_evt_loop) = winit::init::<GlowRenderer>()
        .map_err(|err| anyhow::anyhow!("Ошибка инициализации winit: {err:?}"))?;

    let size = backend.window_size();
    let mode = Mode {
        size,
        refresh: 144_000,
    };

    let output = Output::new(
        "WINIT-1".to_string(),
        PhysicalProperties {
            size: (0, 0).into(),
            subpixel: Subpixel::Unknown,
            make: "Caustic".into(),
            model: "Winit Nested Debug".into(),
        },
    );

    let scale = state.config.outputs.first().map(|o| o.scale).unwrap_or(1.0);

    output.create_global::<CausticState>(&state.display_handle);
    let dmabuf_formats = backend.renderer().dmabuf_formats();
    let dmabuf_global = state
        .dmabuf_state
        .create_global::<CausticState>(&state.display_handle, dmabuf_formats);
    state.dmabuf_global = Some(dmabuf_global);
    output.change_current_state(
        Some(mode),
        Some(Transform::Flipped180),
        Some(Scale::Fractional(scale)),
        Some((0, 0).into()),
    );
    output.set_preferred(mode);
    state.space.map_output(&output, (0, 0));

    state.outputs.push(OutputRuntime {
        output: output.clone(),
        width: size.w as u32,
        height: size.h as u32,
        refresh_hz: 144,
        scale,
        vrr: VrrMode::Off,
    });

    info!(
        "Winit окно создано: {}x{} @ 144Hz (fractional scale {:.2}x)",
        size.w, size.h, scale
    );

    // Во весь экран без растяжения: размер окна меняется, а вывод получает его родной размер.
    if std::env::var_os("CAUSTIC_WINDOWED").is_none() {
        backend
            .window()
            .set_fullscreen(Some(smithay::reexports::winit::window::Fullscreen::Borderless(None)));
    }
    backend.window().request_redraw();
    let mut shaders: Option<CausticShaderPipeline> = None;

    event_loop
        .handle()
        .insert_source(winit_evt_loop, move |event, _, comp_state| match event {
            WinitEvent::Resized { size, .. } => {
                let new_mode = Mode {
                    size,
                    refresh: 144_000,
                };
                output.change_current_state(Some(new_mode), None, None, None);
                layer_map_for_output(&output).arrange();
                if let Some(rt) = comp_state.outputs.first_mut() {
                    rt.width = size.w as u32;
                    rt.height = size.h as u32;
                }
                backend.window().request_redraw();
            }
            WinitEvent::Input(input_evt) => match input_evt {
                InputEvent::Keyboard { event } => {
                    let serial = SERIAL_COUNTER.next_serial();
                    let time = event.time_msec();
                    let key_state = event.state();
                    let mut action = None;
                    if let Some(keyboard) = comp_state.seat.get_keyboard() {
                        action = keyboard.input::<KeyAction, _>(
                            comp_state,
                            event.key_code(),
                            key_state,
                            serial,
                            time,
                            |_, mods, handle| {
                                if key_state != KeyState::Pressed || !mods.logo {
                                    return FilterResult::Forward;
                                }
                                match key_action(handle.modified_sym().raw()) {
                                    Some(a) => FilterResult::Intercept(a),
                                    None => FilterResult::Forward,
                                }
                            },
                        );
                    }
                    if let Some(action) = action {
                        comp_state.run_key_action(action);
                    }
                }
                InputEvent::PointerMotionAbsolute { event } => {
                    let logical_size = output
                        .current_mode()
                        .map(|m| {
                            m.size
                                .to_f64()
                                .to_logical(output.current_scale().fractional_scale())
                                .to_i32_round()
                        })
                        .unwrap_or_else(|| (1280, 720).into());
                    let pos = event.position_transformed(logical_size);
                    comp_state.pointer_location = pos;
                    // Идёт перемещение/изменение размера окна — клиенты движения не получают.
                    if comp_state.on_pointer_motion_drag(pos) {
                        return;
                    }
                    let focus = surface_under(comp_state, &output, pos);
                    if let Some(pointer) = comp_state.seat.get_pointer() {
                        pointer.motion(
                            comp_state,
                            focus,
                            &MotionEvent {
                                location: pos,
                                serial: SERIAL_COUNTER.next_serial(),
                                time: event.time_msec(),
                            },
                        );
                        pointer.frame(comp_state);
                    }
                }
                InputEvent::PointerButton { event } => {
                    let serial = SERIAL_COUNTER.next_serial();
                    if event.state() == ButtonState::Pressed {
                        // Заголовки окон, Super+перетаскивание — обрабатывает композитор.
                        if comp_state.on_button_press(event.button_code()) {
                            return;
                        }
                        let pos = comp_state.pointer_location;
                        if let Some((surf, _)) = surface_under(comp_state, &output, pos) {
                            let target = comp_state
                                .space
                                .element_under(pos)
                                .map(|(w, _)| w.clone());
                            if let Some(win) = target {
                                comp_state.focus_window(&win);
                            } else if let Some(keyboard) = comp_state.seat.get_keyboard() {
                                keyboard.set_focus(comp_state, Some(surf), serial);
                            }
                        }
                    } else if comp_state.end_drag() {
                        return;
                    }
                    if let Some(pointer) = comp_state.seat.get_pointer() {
                        pointer.button(
                            comp_state,
                            &ButtonEvent {
                                serial,
                                time: event.time_msec(),
                                button: event.button_code(),
                                state: event.state(),
                            },
                        );
                        pointer.frame(comp_state);
                    }
                }
                InputEvent::PointerAxis { event } => {
                    let source = event.source();
                    let h = event.amount(Axis::Horizontal).unwrap_or(0.0);
                    let v = event.amount(Axis::Vertical).unwrap_or(0.0);
                    let mut frame = AxisFrame::new(event.time_msec()).source(source);
                    if h != 0.0 {
                        frame = frame.value(Axis::Horizontal, h);
                    }
                    if v != 0.0 {
                        frame = frame.value(Axis::Vertical, v);
                    }
                    if let Some(pointer) = comp_state.seat.get_pointer() {
                        pointer.axis(comp_state, frame);
                        pointer.frame(comp_state);
                    }
                }
                _ => {}
            },
            WinitEvent::Redraw => {
                comp_state.space.refresh();
                layer_map_for_output(&output).cleanup();

                if let Err(err) = backend.bind() {
                    warn!("Ошибка backend.bind(): {err:?}");
                    return;
                }

                let size = backend.window_size();
                if shaders.is_none() {
                    match backend
                        .renderer()
                        .with_context(|gl| unsafe { CausticShaderPipeline::compile(gl) })
                    {
                        Ok(Ok(compiled)) => {
                            shaders = Some(compiled);
                            info!("GLSL ES 3.00 шейдеры каустики и теней скомпилированы");
                        }
                        Ok(Err(e)) => warn!("Ошибка компиляции шейдеров: {e:#}"),
                        Err(e) => warn!("Ошибка доступа к GL контексту: {e:?}"),
                    }
                }

                let elapsed = comp_state.start_time.elapsed();
                let time_sec = elapsed.as_secs_f32() * comp_state.config.appearance.caustic_speed;
                let accent = parse_hex_rgb(&comp_state.config.appearance.accent_color);
                let light_mix = if comp_state.config.appearance.theme_mode == "light" {
                    1.0
                } else {
                    0.0
                };
                let scale_f = output.current_scale().fractional_scale() as f32;
                // Раскладка оформления окон (логические координаты) -> физические пиксели.
                let deco = comp_state.deco_layout();
                let px = |r: &Rectangle<i32, Logical>| -> [f32; 4] {
                    [
                        r.loc.x as f32 * scale_f,
                        r.loc.y as f32 * scale_f,
                        r.size.w as f32 * scale_f,
                        r.size.h as f32 * scale_f,
                    ]
                };
                let radius = comp_state.config.appearance.corner_radius * scale_f;
                let elevation = comp_state.config.shaders.shadow_elevation * scale_f;
                let intensity = comp_state.config.appearance.caustic_intensity;
                let border_width = comp_state.config.appearance.border_width * scale_f;
                let active_border = parse_hex_rgba(
                    &comp_state.config.appearance.active_border,
                    [0.22, 0.74, 0.97, 1.0],
                );
                let inactive_border = parse_hex_rgba(
                    &comp_state.config.appearance.inactive_border,
                    [0.14, 0.17, 0.22, 1.0],
                );

                // Оформление окон. Клиенты присылают прямоугольные буферы, поэтому:
                //  • до окон рисуются фон, тени и (для перекрытых окон) прямая рамка;
                //  • после окон — углы закрываются фоном/тенью по SDF-маске, поверх рисуются
                //    серверный заголовок с кнопкой закрытия и скруглённая рамка.
                // Всё это делается в порядке z снизу вверх, а перекрытые части пропускаются.
                let screen_w = size.w as f32;
                let screen_h = size.h as f32;
                let border_color = |focused: bool| {
                    if focused {
                        active_border
                    } else {
                        inactive_border
                    }
                };

                let wallpaper_path = comp_state.config.appearance.wallpaper.clone();
                if let Some(ref mut pipeline) = shaders {
                    let _ = backend.renderer().with_context(|gl| unsafe {
                        pipeline.sync_wallpaper(gl, &wallpaper_path);
                    });
                }
                if let Some(ref pipeline) = shaders {
                    let _ = backend.renderer().with_context(|gl| unsafe {
                        pipeline.draw_caustic_background(
                            gl, size.w, size.h, time_sec, accent, light_mix, intensity, None,
                        );
                        for d in &deco {
                            let c = px(&d.card);
                            let r = radius.min(c[2].min(c[3]) * 0.5);
                            pipeline.draw_window_shadow(
                                gl, screen_w, screen_h, c[0], c[1], c[2], c[3], r, elevation, None,
                            );
                            if !d.clean {
                                pipeline.draw_window_border(
                                    gl,
                                    screen_w,
                                    screen_h,
                                    c[0],
                                    c[1],
                                    c[2],
                                    c[3],
                                    border_width,
                                    [0.0; 4],
                                    border_color(d.focused),
                                );
                            }
                        }
                    });
                }

                let damage = Rectangle::from_size(size);
                let output_scale = output.current_scale().fractional_scale();
                if let Ok(elements) =
                    space_render_elements(backend.renderer(), [&comp_state.space], &output, 1.0)
                {
                    if let Ok(mut frame) = backend.renderer().render(size, Transform::Flipped180) {
                        let _ =
                            draw_render_elements(&mut frame, output_scale, &elements, &[damage]);
                        let _ = frame.finish();
                    }
                }

                // Углы, заголовки и рамки — поверх уже нарисованных окон.
                if let Some(ref pipeline) = shaders {
                    let light = light_mix > 0.5;
                    let _ = backend.renderer().with_context(|gl| unsafe {
                        for d in &deco {
                            let c = px(&d.card);
                            let b = px(&d.bar);
                            let rmax = radius.min(c[2].min(c[3]) * 0.5);

                            if !d.clean {
                                // Перекрытое окно: заголовок с прямыми углами, без заплаток.
                                if d.bar_visible {
                                    pipeline.draw_title_bar(
                                        gl, screen_w, screen_h, b, 0.0, d.focused, d.close_hover,
                                        light, scale_f, accent,
                                    );
                                }
                                continue;
                            }

                            let r_br = if d.corner_free[2] { rmax } else { 0.0 };
                            let r_bl = if d.corner_free[3] { rmax } else { 0.0 };
                            if r_br > 0.5 || r_bl > 0.5 {
                                let radii = [0.0, 0.0, r_br, r_bl];
                                pipeline.draw_caustic_background(
                                    gl,
                                    size.w,
                                    size.h,
                                    time_sec,
                                    accent,
                                    light_mix,
                                    intensity,
                                    Some((c, radii)),
                                );
                                pipeline.draw_window_shadow(
                                    gl,
                                    screen_w,
                                    screen_h,
                                    c[0],
                                    c[1],
                                    c[2],
                                    c[3],
                                    rmax,
                                    elevation,
                                    Some((c, radii)),
                                );
                            }
                            if d.bar_visible {
                                pipeline.draw_title_bar(
                                    gl, screen_w, screen_h, b, rmax, d.focused, d.close_hover,
                                    light, scale_f, accent,
                                );
                            }
                            pipeline.draw_window_border(
                                gl,
                                screen_w,
                                screen_h,
                                c[0],
                                c[1],
                                c[2],
                                c[3],
                                border_width,
                                [rmax, rmax, r_br, r_bl],
                                border_color(d.focused),
                            );
                        }
                    });
                }

                if let Some(ref pipeline) = shaders {
                    let screen_r = comp_state.config.appearance.screen_corner_radius * scale_f;
                    let _ = backend.renderer().with_context(|gl| unsafe {
                        pipeline.draw_screen_corners(gl, size.w, size.h, screen_r);
                    });
                }

                for window in comp_state.space.elements() {
                    window.send_frame(&output, elapsed, Some(Duration::ZERO), |_, _| {
                        Some(output.clone())
                    });
                }
                {
                    let layer_map = layer_map_for_output(&output);
                    for layer in layer_map.layers() {
                        layer.send_frame(&output, elapsed, Some(Duration::ZERO), |_, _| {
                            Some(output.clone())
                        });
                    }
                }

                let _ = backend.submit(Some(&[damage]));
                if comp_state.config.general.animations {
                    backend.window().request_redraw();
                }
            }
            WinitEvent::CloseRequested => {
                info!("Winit окно закрыто пользователем");
                comp_state.loop_signal.stop();
            }
            WinitEvent::Focus(_) => {}
        })
        .map_err(|e| anyhow::anyhow!("winit insert_source: {}", e.error))?;

    Ok(())
}

/// Горячие клавиши с Super.
fn key_action(sym: u32) -> Option<KeyAction> {
    use xkbcommon::xkb::keysyms as k;
    Some(match sym {
        k::KEY_q | k::KEY_Q => KeyAction::CloseFocused,
        k::KEY_Return | k::KEY_KP_Enter => KeyAction::Terminal,
        k::KEY_Tab => KeyAction::NextWindow,
        k::KEY_Left => KeyAction::WorkspacePrev,
        k::KEY_Right => KeyAction::WorkspaceNext,
        k::KEY_1 => KeyAction::Workspace(1),
        k::KEY_2 => KeyAction::Workspace(2),
        k::KEY_3 => KeyAction::Workspace(3),
        k::KEY_4 => KeyAction::Workspace(4),
        k::KEY_5 => KeyAction::Workspace(5),
        _ => return None,
    })
}

fn surface_under(
    state: &CausticState,
    output: &Output,
    pos: Point<f64, Logical>,
) -> Option<(WlSurface, Point<f64, Logical>)> {
    {
        let layer_map = layer_map_for_output(output);
        for layer_kind in [Layer::Overlay, Layer::Top] {
            if let Some(layer) = layer_map.layer_under(layer_kind, pos) {
                if let Some(geo) = layer_map.layer_geometry(layer) {
                    if let Some((surf, surf_loc)) =
                        layer.surface_under(pos - geo.loc.to_f64(), WindowSurfaceType::ALL)
                    {
                        return Some((surf, (surf_loc + geo.loc).to_f64()));
                    }
                }
            }
        }
    }

    if let Some((window, win_loc)) = state.space.element_under(pos) {
        if let Some((surf, surf_loc)) =
            window.surface_under(pos - win_loc.to_f64(), WindowSurfaceType::ALL)
        {
            return Some((surf, (surf_loc + win_loc).to_f64()));
        }
    }

    let layer_map = layer_map_for_output(output);
    for layer_kind in [Layer::Bottom, Layer::Background] {
        if let Some(layer) = layer_map.layer_under(layer_kind, pos) {
            if let Some(geo) = layer_map.layer_geometry(layer) {
                if let Some((surf, surf_loc)) =
                    layer.surface_under(pos - geo.loc.to_f64(), WindowSurfaceType::ALL)
                {
                    return Some((surf, (surf_loc + geo.loc).to_f64()));
                }
            }
        }
    }
    None
}

fn parse_hex_rgba(hex: &str, fallback: [f32; 4]) -> [f32; 4] {
    let t = hex.trim_start_matches('#');
    let byte = |i: usize| u8::from_str_radix(t.get(i..i + 2)?, 16).ok();
    match (byte(0), byte(2), byte(4)) {
        (Some(r), Some(g), Some(b)) => [
            r as f32 / 255.0,
            g as f32 / 255.0,
            b as f32 / 255.0,
            byte(6).map(|a| a as f32 / 255.0).unwrap_or(1.0),
        ],
        _ => fallback,
    }
}

fn parse_hex_rgb(hex: &str) -> [f32; 3] {
    let trimmed = hex.trim_start_matches('#');
    if trimmed.len() >= 6 {
        let r = u8::from_str_radix(&trimmed[0..2], 16).unwrap_or(56) as f32 / 255.0;
        let g = u8::from_str_radix(&trimmed[2..4], 16).unwrap_or(189) as f32 / 255.0;
        let b = u8::from_str_radix(&trimmed[4..6], 16).unwrap_or(248) as f32 / 255.0;
        [r, g, b]
    } else {
        [0.22, 0.74, 0.97]
    }
}
