use anyhow::{anyhow, Result};
use caustic_common::ShaderUniforms;
use smithay::reexports::glow::{self, Buffer, Context, HasContext, Program, VertexArray};
use std::cell::Cell;

#[allow(dead_code)]
pub struct CausticShaderPipeline {
    pub caustic_bg_program: Program,
    pub surface_program: Program,
    pub blur_down_program: Program,
    pub blur_up_program: Program,
    pub shadow_program: Program,
    pub border_program: Program,
    pub title_bar_program: Program,
    pub wallpaper_program: Program,
    pub screen_corners_program: Program,
    /// Текущие обои и путь, из которого они загружены.
    pub wallpaper: Option<(String, super::wallpaper::WallpaperTexture)>,
    failed_wallpaper: String,
    pub text_program: Program,
    fade_alpha: Cell<f32>,
    quad_vao: VertexArray,
    quad_vbo: Buffer,
}

#[allow(dead_code)]
impl CausticShaderPipeline {
    pub unsafe fn compile(gl: &Context) -> Result<Self> {
        let vert = include_str!("../../../../shaders/rounded_surface.vert");
        let caustic_frag = include_str!("../../../../shaders/caustic_bg.frag");
        let surface_frag = include_str!("../../../../shaders/rounded_surface.frag");
        let down_frag = include_str!("../../../../shaders/kawase_down.frag");
        let up_frag = include_str!("../../../../shaders/kawase_up.frag");
        let shadow_frag = include_str!("../../../../shaders/drop_shadow.frag");
        let border_frag = include_str!("../../../../shaders/window_border.frag");
        let title_frag = include_str!("../../../../shaders/title_bar.frag");
        let text_frag = include_str!("../../../../shaders/text.frag");
        let wall_frag = include_str!("../../../../shaders/wallpaper.frag");
        let corners_frag = include_str!("../../../../shaders/screen_corners.frag");

        // Единичный квад [0..1, 0..1]: (a_pos.x, a_pos.y, a_uv.x, a_uv.y)
        #[rustfmt::skip]
        let vertices: [f32; 24] = [
            0.0, 0.0,  0.0, 0.0,
            1.0, 0.0,  1.0, 0.0,
            1.0, 1.0,  1.0, 1.0,
            0.0, 0.0,  0.0, 0.0,
            1.0, 1.0,  1.0, 1.0,
            0.0, 1.0,  0.0, 1.0,
        ];
        let byte_slice: &[u8] = std::slice::from_raw_parts(
            vertices.as_ptr() as *const u8,
            std::mem::size_of_val(&vertices),
        );

        let quad_vao = gl.create_vertex_array().map_err(|e| anyhow!(e))?;
        let quad_vbo = gl.create_buffer().map_err(|e| anyhow!(e))?;
        gl.bind_vertex_array(Some(quad_vao));
        gl.bind_buffer(glow::ARRAY_BUFFER, Some(quad_vbo));
        gl.buffer_data_u8_slice(glow::ARRAY_BUFFER, byte_slice, glow::STATIC_DRAW);
        let stride = (4 * std::mem::size_of::<f32>()) as i32;
        gl.enable_vertex_attrib_array(0);
        gl.vertex_attrib_pointer_f32(0, 2, glow::FLOAT, false, stride, 0);
        gl.enable_vertex_attrib_array(1);
        gl.vertex_attrib_pointer_f32(
            1,
            2,
            glow::FLOAT,
            false,
            stride,
            (2 * std::mem::size_of::<f32>()) as i32,
        );
        gl.bind_buffer(glow::ARRAY_BUFFER, None);
        gl.bind_vertex_array(None);

        Ok(Self {
            caustic_bg_program: link_program(gl, vert, caustic_frag)?,
            surface_program: link_program(gl, vert, surface_frag)?,
            blur_down_program: link_program(gl, vert, down_frag)?,
            blur_up_program: link_program(gl, vert, up_frag)?,
            shadow_program: link_program(gl, vert, shadow_frag)?,
            border_program: link_program(gl, vert, border_frag)?,
            title_bar_program: link_program(gl, vert, title_frag)?,
            wallpaper_program: link_program(gl, vert, wall_frag)?,
            screen_corners_program: link_program(gl, vert, corners_frag)?,
            wallpaper: None,
            failed_wallpaper: String::new(),
            text_program: link_program(gl, vert, text_frag)?,
            fade_alpha: Cell::new(0.0),
            quad_vao,
            quad_vbo,
        })
    }

    pub unsafe fn draw_caustic_background(
        &self,
        gl: &Context,
        width: i32,
        height: i32,
        time_sec: f32,
        accent_rgb: [f32; 3],
        light_mix: f32,
        intensity: f32,
        // Some((прямоугольник окна, радиусы tl/tr/br/bl)) — перерисовать фон только в углах
        // окна вне скругления
        mask: Option<([f32; 4], [f32; 4])>,
    ) {
        let w = width.max(1) as f32;
        let h = height.max(1) as f32;
        let proj = ortho_rect(0.0, 0.0, w, h, w, h);

        gl.viewport(0, 0, width, height);
        gl.disable(glow::SCISSOR_TEST);
        gl.disable(glow::DEPTH_TEST);
        gl.disable(glow::CULL_FACE);
        if mask.is_some() {
            gl.enable(glow::BLEND);
            gl.blend_func(glow::SRC_ALPHA, glow::ONE_MINUS_SRC_ALPHA);
        } else {
            gl.disable(glow::BLEND);
        }

        if let Some((_, wp)) = &self.wallpaper {
            let prog = self.wallpaper_program;
            // GL_DITHER включён по умолчанию и даёт «шахматную» сетку на мягких градиентах теней
            gl.disable(glow::DITHER);
            gl.use_program(Some(prog));
            if let Some(loc) = gl.get_uniform_location(prog, "u_projection") {
                gl.uniform_matrix_4_f32_slice(Some(&loc), false, &proj);
            }
            if let Some(loc) = gl.get_uniform_location(prog, "u_size") {
                gl.uniform_2_f32(Some(&loc), w, h);
            }
            if let Some(loc) = gl.get_uniform_location(prog, "u_resolution") {
                gl.uniform_2_f32(Some(&loc), w, h);
            }
            if let Some(loc) = gl.get_uniform_location(prog, "u_tex_size") {
                gl.uniform_2_f32(Some(&loc), wp.width, wp.height);
            }
            let (rect, mr) = mask.unwrap_or(([0.0; 4], [0.0; 4]));
            if let Some(loc) = gl.get_uniform_location(prog, "u_mask_rect") {
                gl.uniform_4_f32(Some(&loc), rect[0], rect[1], rect[2], rect[3]);
            }
            if let Some(loc) = gl.get_uniform_location(prog, "u_mask_radii") {
                gl.uniform_4_f32(Some(&loc), mr[0], mr[1], mr[2], mr[3]);
            }
            if let Some(loc) = gl.get_uniform_location(prog, "u_fade_alpha") {
                gl.uniform_1_f32(Some(&loc), self.fade_alpha.get());
            }
            gl.active_texture(glow::TEXTURE0);
            gl.bind_texture(glow::TEXTURE_2D, Some(wp.texture));
            if let Some(loc) = gl.get_uniform_location(prog, "u_tex") {
                gl.uniform_1_i32(Some(&loc), 0);
            }
            gl.bind_vertex_array(Some(self.quad_vao));
            gl.draw_arrays(glow::TRIANGLES, 0, 6);
            gl.bind_vertex_array(None);
            gl.bind_texture(glow::TEXTURE_2D, None);
            gl.use_program(None);
            return;
        }

        // GL_DITHER включён по умолчанию и даёт «шахматную» сетку на мягких градиентах теней

        gl.disable(glow::DITHER);

        gl.use_program(Some(self.caustic_bg_program));
        if let Some(loc) = gl.get_uniform_location(self.caustic_bg_program, "u_projection") {
            gl.uniform_matrix_4_f32_slice(Some(&loc), false, &proj);
        }
        if let Some(loc) = gl.get_uniform_location(self.caustic_bg_program, "u_size") {
            gl.uniform_2_f32(Some(&loc), w, h);
        }
        if let Some(loc) = gl.get_uniform_location(self.caustic_bg_program, "u_resolution") {
            gl.uniform_2_f32(Some(&loc), w, h);
        }
        if let Some(loc) = gl.get_uniform_location(self.caustic_bg_program, "u_time") {
            gl.uniform_1_f32(Some(&loc), time_sec);
        }
        if let Some(loc) = gl.get_uniform_location(self.caustic_bg_program, "u_accent") {
            gl.uniform_3_f32(Some(&loc), accent_rgb[0], accent_rgb[1], accent_rgb[2]);
        }
        if let Some(loc) = gl.get_uniform_location(self.caustic_bg_program, "u_light_mix") {
            gl.uniform_1_f32(Some(&loc), light_mix);
        }
        if let Some(loc) = gl.get_uniform_location(self.caustic_bg_program, "u_intensity") {
            gl.uniform_1_f32(Some(&loc), intensity);
        }
        let (rect, mask_radii) = mask.unwrap_or(([0.0; 4], [0.0; 4]));
        if let Some(loc) = gl.get_uniform_location(self.caustic_bg_program, "u_mask_rect") {
            gl.uniform_4_f32(Some(&loc), rect[0], rect[1], rect[2], rect[3]);
        }
        if let Some(loc) = gl.get_uniform_location(self.caustic_bg_program, "u_mask_radii") {
            gl.uniform_4_f32(
                Some(&loc),
                mask_radii[0],
                mask_radii[1],
                mask_radii[2],
                mask_radii[3],
            );
        }

        if let Some(loc) = gl.get_uniform_location(self.caustic_bg_program, "u_fade_alpha") {
            gl.uniform_1_f32(Some(&loc), self.fade_alpha.get());
        }
        gl.bind_vertex_array(Some(self.quad_vao));
        gl.draw_arrays(glow::TRIANGLES, 0, 6);
        gl.bind_vertex_array(None);
        gl.use_program(None);
    }

    /// Проявление окна: поверх карточки рисуется фон с заданной непрозрачностью.
    #[allow(clippy::too_many_arguments)]
    pub unsafe fn draw_fade_cover(
        &self,
        gl: &Context,
        width: i32,
        height: i32,
        time_sec: f32,
        accent_rgb: [f32; 3],
        light_mix: f32,
        intensity: f32,
        rect: [f32; 4],
        radius: f32,
        alpha: f32,
    ) {
        self.fade_alpha.set(alpha.clamp(0.0, 1.0));
        self.draw_caustic_background(
            gl,
            width,
            height,
            time_sec,
            accent_rgb,
            light_mix,
            intensity,
            Some((rect, [radius.max(0.5); 4])),
        );
        self.fade_alpha.set(0.0);
    }

    /// Готовая текстура с альфа-маской текста, рисуется цветом `color`.
    #[allow(clippy::too_many_arguments)]
    pub unsafe fn draw_text(
        &self,
        gl: &Context,
        screen_w: f32,
        screen_h: f32,
        tex: glow::Texture,
        rect: [f32; 4],
        color: [f32; 4],
    ) {
        let [x, y, w, h] = rect;
        let proj = ortho_rect(x, y, w, h, screen_w.max(1.0), screen_h.max(1.0));
        let prog = self.text_program;
        gl.enable(glow::BLEND);
        gl.blend_func(glow::SRC_ALPHA, glow::ONE_MINUS_SRC_ALPHA);
        // GL_DITHER включён по умолчанию и даёт «шахматную» сетку на мягких градиентах теней
        gl.disable(glow::DITHER);
        gl.use_program(Some(prog));
        if let Some(loc) = gl.get_uniform_location(prog, "u_projection") {
            gl.uniform_matrix_4_f32_slice(Some(&loc), false, &proj);
        }
        if let Some(loc) = gl.get_uniform_location(prog, "u_size") {
            gl.uniform_2_f32(Some(&loc), w, h);
        }
        if let Some(loc) = gl.get_uniform_location(prog, "u_color") {
            gl.uniform_4_f32(Some(&loc), color[0], color[1], color[2], color[3]);
        }
        gl.active_texture(glow::TEXTURE0);
        gl.bind_texture(glow::TEXTURE_2D, Some(tex));
        if let Some(loc) = gl.get_uniform_location(prog, "u_tex") {
            gl.uniform_1_i32(Some(&loc), 0);
        }
        gl.bind_vertex_array(Some(self.quad_vao));
        gl.draw_arrays(glow::TRIANGLES, 0, 6);
        gl.bind_vertex_array(None);
        gl.bind_texture(glow::TEXTURE_2D, None);
        gl.use_program(None);
    }

    #[allow(clippy::too_many_arguments)]
    pub unsafe fn draw_window_shadow(
        &self,
        gl: &Context,
        screen_w: f32,
        screen_h: f32,
        x: f32,
        y: f32,
        w: f32,
        h: f32,
        radius: f32,
        elevation: f32,
        // Some((прямоугольник, радиусы)) — тень только в углах окна вне скругления
        corner_mask: Option<([f32; 4], [f32; 4])>,
    ) {
        if elevation <= 0.5 || w <= 1.0 || h <= 1.0 {
            return;
        }
        let sx = x - elevation;
        let sy = y - elevation * 0.65;
        let sw = w + elevation * 2.0;
        let sh = h + elevation * 2.0;
        let proj = ortho_rect(sx, sy, sw, sh, screen_w.max(1.0), screen_h.max(1.0));

        gl.enable(glow::BLEND);
        gl.blend_func(glow::SRC_ALPHA, glow::ONE_MINUS_SRC_ALPHA);

        // GL_DITHER включён по умолчанию и даёт «шахматную» сетку на мягких градиентах теней

        gl.disable(glow::DITHER);

        gl.use_program(Some(self.shadow_program));
        if let Some(loc) = gl.get_uniform_location(self.shadow_program, "u_projection") {
            gl.uniform_matrix_4_f32_slice(Some(&loc), false, &proj);
        }
        if let Some(loc) = gl.get_uniform_location(self.shadow_program, "u_size") {
            gl.uniform_2_f32(Some(&loc), sw, sh);
        }
        if let Some(loc) = gl.get_uniform_location(self.shadow_program, "u_radius") {
            gl.uniform_1_f32(Some(&loc), radius);
        }
        if let Some(loc) = gl.get_uniform_location(self.shadow_program, "u_elevation") {
            gl.uniform_1_f32(Some(&loc), elevation);
        }
        if let Some(loc) = gl.get_uniform_location(self.shadow_program, "u_origin") {
            gl.uniform_2_f32(Some(&loc), sx, sy);
        }
        let (mask_rect, mask_radii) = corner_mask.unwrap_or(([0.0; 4], [0.0; 4]));
        if let Some(loc) = gl.get_uniform_location(self.shadow_program, "u_mask_rect") {
            gl.uniform_4_f32(
                Some(&loc),
                mask_rect[0],
                mask_rect[1],
                mask_rect[2],
                mask_rect[3],
            );
        }
        if let Some(loc) = gl.get_uniform_location(self.shadow_program, "u_mask_radii") {
            gl.uniform_4_f32(
                Some(&loc),
                mask_radii[0],
                mask_radii[1],
                mask_radii[2],
                mask_radii[3],
            );
        }

        gl.bind_vertex_array(Some(self.quad_vao));
        gl.draw_arrays(glow::TRIANGLES, 0, 6);
        gl.bind_vertex_array(None);
        gl.use_program(None);
    }

    /// Рамка активного/неактивного окна по внешнему краю скруглённого контура (рисуется после окна).
    #[allow(clippy::too_many_arguments)]
    pub unsafe fn draw_window_border(
        &self,
        gl: &Context,
        screen_w: f32,
        screen_h: f32,
        x: f32,
        y: f32,
        w: f32,
        h: f32,
        border_width: f32,
        radii: [f32; 4],
        color: [f32; 4],
    ) {
        if border_width <= 0.1 || w <= 1.0 || h <= 1.0 {
            return;
        }
        let sx = x - border_width;
        let sy = y - border_width;
        let sw = w + border_width * 2.0;
        let sh = h + border_width * 2.0;
        let proj = ortho_rect(sx, sy, sw, sh, screen_w.max(1.0), screen_h.max(1.0));

        gl.enable(glow::BLEND);
        gl.blend_func(glow::SRC_ALPHA, glow::ONE_MINUS_SRC_ALPHA);

        // GL_DITHER включён по умолчанию и даёт «шахматную» сетку на мягких градиентах теней

        gl.disable(glow::DITHER);

        gl.use_program(Some(self.border_program));
        if let Some(loc) = gl.get_uniform_location(self.border_program, "u_projection") {
            gl.uniform_matrix_4_f32_slice(Some(&loc), false, &proj);
        }
        if let Some(loc) = gl.get_uniform_location(self.border_program, "u_size") {
            gl.uniform_2_f32(Some(&loc), sw, sh);
        }
        if let Some(loc) = gl.get_uniform_location(self.border_program, "u_border_width") {
            gl.uniform_1_f32(Some(&loc), border_width);
        }
        if let Some(loc) = gl.get_uniform_location(self.border_program, "u_radii") {
            gl.uniform_4_f32(Some(&loc), radii[0], radii[1], radii[2], radii[3]);
        }
        if let Some(loc) = gl.get_uniform_location(self.border_program, "u_color") {
            gl.uniform_4_f32(Some(&loc), color[0], color[1], color[2], color[3]);
        }

        gl.bind_vertex_array(Some(self.quad_vao));
        gl.draw_arrays(glow::TRIANGLES, 0, 6);
        gl.bind_vertex_array(None);
        gl.use_program(None);
    }

    /// Серверный заголовок окна: фон, акцентная линия у активного, кнопка закрытия.
    #[allow(clippy::too_many_arguments)]
    pub unsafe fn draw_title_bar(
        &self,
        gl: &Context,
        screen_w: f32,
        screen_h: f32,
        rect: [f32; 4],
        radius: f32,
        active: bool,
        hover_close: bool,
        light: bool,
        scale: f32,
        accent: [f32; 3],
    ) {
        let [x, y, w, h] = rect;
        if w <= 1.0 || h <= 1.0 {
            return;
        }
        let proj = ortho_rect(x, y, w, h, screen_w.max(1.0), screen_h.max(1.0));
        gl.enable(glow::BLEND);
        gl.blend_func(glow::SRC_ALPHA, glow::ONE_MINUS_SRC_ALPHA);
        let prog = self.title_bar_program;
        // GL_DITHER включён по умолчанию и даёт «шахматную» сетку на мягких градиентах теней
        gl.disable(glow::DITHER);
        gl.use_program(Some(prog));
        if let Some(loc) = gl.get_uniform_location(prog, "u_projection") {
            gl.uniform_matrix_4_f32_slice(Some(&loc), false, &proj);
        }
        let set1 = |name: &str, v: f32| {
            if let Some(loc) = gl.get_uniform_location(prog, name) {
                gl.uniform_1_f32(Some(&loc), v);
            }
        };
        if let Some(loc) = gl.get_uniform_location(prog, "u_size") {
            gl.uniform_2_f32(Some(&loc), w, h);
        }
        if let Some(loc) = gl.get_uniform_location(prog, "u_accent") {
            gl.uniform_3_f32(Some(&loc), accent[0], accent[1], accent[2]);
        }
        set1("u_radius", radius);
        set1("u_active", if active { 1.0 } else { 0.0 });
        set1("u_hover_close", if hover_close { 1.0 } else { 0.0 });
        set1("u_light", if light { 1.0 } else { 0.0 });
        set1("u_scale", scale);
        gl.bind_vertex_array(Some(self.quad_vao));
        gl.draw_arrays(glow::TRIANGLES, 0, 6);
        gl.bind_vertex_array(None);
        gl.use_program(None);
    }

    /// Синхронизирует обои с конфигом (пусто — каустика). Ошибку загрузки логирует один раз.
    pub unsafe fn sync_wallpaper(&mut self, gl: &Context, path: &str) {
        let cur = self
            .wallpaper
            .as_ref()
            .map(|(p, _)| p.as_str())
            .unwrap_or("");
        if cur == path || self.failed_wallpaper == path {
            return;
        }
        self.failed_wallpaper.clear();
        if let Some((_, old)) = self.wallpaper.take() {
            gl.delete_texture(old.texture);
        }
        if path.is_empty() {
            return;
        }
        let full = if let Some(rest) = path.strip_prefix("~/") {
            std::env::var("HOME")
                .map(|h| format!("{h}/{rest}"))
                .unwrap_or_else(|_| path.to_string())
        } else {
            path.to_string()
        };
        match super::wallpaper::load(gl, std::path::Path::new(&full)) {
            Ok(t) => self.wallpaper = Some((path.to_string(), t)),
            Err(err) => {
                tracing::warn!("Обои не загружены: {err:#}");
                // запоминаем путь с пустой «заглушкой», чтобы не повторять попытки каждый кадр
                self.failed_wallpaper = path.to_string();
            }
        }
    }

    /// Скругление углов экрана: чёрные углы поверх всего.
    pub unsafe fn draw_screen_corners(&self, gl: &Context, w: i32, h: i32, radius: f32) {
        if radius < 0.5 {
            return;
        }
        let (wf, hf) = (w.max(1) as f32, h.max(1) as f32);
        let proj = ortho_rect(0.0, 0.0, wf, hf, wf, hf);
        let prog = self.screen_corners_program;
        gl.viewport(0, 0, w, h);
        gl.disable(glow::SCISSOR_TEST);
        gl.enable(glow::BLEND);
        gl.blend_func(glow::SRC_ALPHA, glow::ONE_MINUS_SRC_ALPHA);
        // GL_DITHER включён по умолчанию и даёт «шахматную» сетку на мягких градиентах теней
        gl.disable(glow::DITHER);
        gl.use_program(Some(prog));
        if let Some(loc) = gl.get_uniform_location(prog, "u_projection") {
            gl.uniform_matrix_4_f32_slice(Some(&loc), false, &proj);
        }
        if let Some(loc) = gl.get_uniform_location(prog, "u_size") {
            gl.uniform_2_f32(Some(&loc), wf, hf);
        }
        if let Some(loc) = gl.get_uniform_location(prog, "u_resolution") {
            gl.uniform_2_f32(Some(&loc), wf, hf);
        }
        if let Some(loc) = gl.get_uniform_location(prog, "u_radius") {
            gl.uniform_1_f32(Some(&loc), radius);
        }
        gl.bind_vertex_array(Some(self.quad_vao));
        gl.draw_arrays(glow::TRIANGLES, 0, 6);
        gl.bind_vertex_array(None);
        gl.use_program(None);
    }

    pub unsafe fn apply_uniforms(&self, gl: &Context, u: &ShaderUniforms) {
        // GL_DITHER включён по умолчанию и даёт «шахматную» сетку на мягких градиентах теней
        gl.disable(glow::DITHER);
        gl.use_program(Some(self.surface_program));
        if let Some(loc) = gl.get_uniform_location(self.surface_program, "u_radius") {
            gl.uniform_1_f32(Some(&loc), u.corner_radius);
        }
        if let Some(loc) = gl.get_uniform_location(self.surface_program, "u_specular") {
            gl.uniform_1_f32(Some(&loc), u.specular_strength);
        }
        gl.use_program(None);
    }
}

fn ortho_rect(x: f32, y: f32, w: f32, h: f32, screen_w: f32, screen_h: f32) -> [f32; 16] {
    [
        2.0 * w / screen_w,
        0.0,
        0.0,
        0.0,
        0.0,
        -2.0 * h / screen_h,
        0.0,
        0.0,
        0.0,
        0.0,
        1.0,
        0.0,
        2.0 * x / screen_w - 1.0,
        1.0 - 2.0 * y / screen_h,
        0.0,
        1.0,
    ]
}

unsafe fn link_program(gl: &Context, vert_src: &str, frag_src: &str) -> Result<Program> {
    let program = gl.create_program().map_err(|e| anyhow!(e))?;
    let vs = compile_stage(gl, glow::VERTEX_SHADER, vert_src)?;
    let fs = compile_stage(gl, glow::FRAGMENT_SHADER, frag_src)?;
    gl.attach_shader(program, vs);
    gl.attach_shader(program, fs);
    gl.link_program(program);
    if !gl.get_program_link_status(program) {
        return Err(anyhow!(gl.get_program_info_log(program)));
    }
    gl.delete_shader(vs);
    gl.delete_shader(fs);
    Ok(program)
}

unsafe fn compile_stage(gl: &Context, kind: u32, src: &str) -> Result<glow::Shader> {
    let shader = gl.create_shader(kind).map_err(|e| anyhow!(e))?;
    gl.shader_source(shader, src);
    gl.compile_shader(shader);
    if !gl.get_shader_compile_status(shader) {
        return Err(anyhow!(gl.get_shader_info_log(shader)));
    }
    Ok(shader)
}
