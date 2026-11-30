use crate::render::shaders::CausticShaderPipeline;
use crate::state::{CausticState, OutputRuntime};
use anyhow::Result;
use calloop::EventLoop;
use caustic_common::protocol::VrrMode;
use smithay::{
    backend::{
        input::{
            AbsolutePositionEvent, Axis, ButtonState, Event as _, InputEvent, KeyboardKeyEvent,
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
                    if let Some(keyboard) = comp_state.seat.get_keyboard() {
                        keyboard.input::<(), _>(
                            comp_state,
                            event.key_code(),
                            event.state(),
                            serial,
                            time,
                            |_, _, _| FilterResult::Forward,
                        );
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
                        let pos = comp_state.pointer_location;
                        if let Some((surf, _)) = surface_under(comp_state, &output, pos) {
                            if let Some((win, _)) = comp_state
                                .space
                                .element_under(pos)
                                .map(|(w, l)| (w.clone(), l))
                            {
                                comp_state.space.raise_element(&win, true);
                            }
                            if let Some(keyboard) = comp_state.seat.get_keyboard() {
                                keyboard.set_focus(comp_state, Some(surf), serial);
                            }
                        }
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
                let win_shadows: Vec<(f32, f32, f32, f32, bool)> = comp_state
                    .space
                    .elements()
                    .filter_map(|w| {
                        comp_state
                            .space
                            .element_geometry(w)
                            .map(|g| (g, comp_state.is_focused(w)))
                    })
                    .map(|(g, focused)| {
                        (
                            g.loc.x as f32 * scale_f,
                            g.loc.y as f32 * scale_f,
                            g.size.w as f32 * scale_f,
                            g.size.h as f32 * scale_f,
                            focused,
                        )
                    })
                    .collect();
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

                // Скругление окон: окна приходят от клиентов прямоугольными, поэтому после их
                // отрисовки углы закрываются фоном и тенью по SDF-маске. Окна, перекрытые другими
                // окнами, и окна на весь экран остаются прямоугольными (под углом может быть не фон).
                let screen_w = size.w as f32;
                let screen_h = size.h as f32;
                let overlaps = |a: &(f32, f32, f32, f32, bool), b: &(f32, f32, f32, f32, bool)| {
                    a.0 < b.0 + b.2 && b.0 < a.0 + a.2 && a.1 < b.1 + b.3 && b.1 < a.1 + a.3
                };
                let corner_radii: Vec<f32> = win_shadows
                    .iter()
                    .enumerate()
                    .map(|(i, wnd)| {
                        let fullscreen = wnd.2 >= screen_w - 1.0 && wnd.3 >= screen_h - 1.0;
                        let covered = win_shadows
                            .iter()
                            .enumerate()
                            .any(|(j, other)| j != i && overlaps(wnd, other));
                        if fullscreen || covered {
                            0.0
                        } else {
                            radius.min(wnd.2.min(wnd.3) * 0.5)
                        }
                    })
                    .collect();

                if let Some(ref pipeline) = shaders {
                    let _ = backend.renderer().with_context(|gl| unsafe {
                        pipeline.draw_caustic_background(
                            gl, size.w, size.h, time_sec, accent, light_mix, intensity, None,
                        );
                        for (wx, wy, ww, wh, _) in &win_shadows {
                            pipeline.draw_window_shadow(
                                gl, screen_w, screen_h, *wx, *wy, *ww, *wh, radius, elevation,
                                false,
                            );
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

                // Углы окон и рамки — поверх уже нарисованных окон.
                if let Some(ref pipeline) = shaders {
                    let _ = backend.renderer().with_context(|gl| unsafe {
                        for (i, (wx, wy, ww, wh, focused)) in win_shadows.iter().enumerate() {
                            let r = corner_radii[i];
                            if r > 0.5 {
                                pipeline.draw_caustic_background(
                                    gl,
                                    size.w,
                                    size.h,
                                    time_sec,
                                    accent,
                                    light_mix,
                                    intensity,
                                    Some(([*wx, *wy, *ww, *wh], r)),
                                );
                                pipeline.draw_window_shadow(
                                    gl, screen_w, screen_h, *wx, *wy, *ww, *wh, r, elevation, true,
                                );
                            }
                            pipeline.draw_window_border(
                                gl,
                                screen_w,
                                screen_h,
                                *wx,
                                *wy,
                                *ww,
                                *wh,
                                border_width,
                                r,
                                if *focused {
                                    active_border
                                } else {
                                    inactive_border
                                },
                            );
                        }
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
