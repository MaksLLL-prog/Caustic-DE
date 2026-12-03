//! Растеризация заголовков окон (fontdue) в GL-текстуры с кэшем.
use anyhow::{anyhow, Result};
use smithay::reexports::glow::{self, Context, HasContext, Texture};
use std::collections::HashMap;

pub struct TitleText {
    font: Option<fontdue::Font>,
    cache: HashMap<(String, u32, u32), Option<(Texture, f32, f32)>>,
}

impl TitleText {
    pub fn load() -> Self {
        let font = find_font()
            .and_then(|p| std::fs::read(p).ok())
            .and_then(|bytes| {
                fontdue::Font::from_bytes(bytes, fontdue::FontSettings::default()).ok()
            });
        if font.is_none() {
            tracing::warn!("Шрифт для заголовков не найден (установите inter-font или ttf-dejavu)");
        }
        Self {
            font,
            cache: HashMap::new(),
        }
    }

    /// Текстура строки, обрезанной с «…» до `max_w` пикселей; размер в пикселях.
    pub unsafe fn get(
        &mut self,
        gl: &Context,
        text: &str,
        px: f32,
        max_w: f32,
    ) -> Option<(Texture, f32, f32)> {
        let font = self.font.as_ref()?;
        let key = (text.to_string(), px as u32, max_w as u32);
        if let Some(hit) = self.cache.get(&key) {
            return *hit;
        }
        if self.cache.len() > 256 {
            for (_, v) in self.cache.drain() {
                if let Some((t, _, _)) = v {
                    gl.delete_texture(t);
                }
            }
        }
        let made = raster(gl, font, text, px, max_w).ok();
        self.cache.insert(key, made);
        made
    }
}

fn find_font() -> Option<String> {
    for query in ["Inter", "sans-serif"] {
        let out = std::process::Command::new("fc-match")
            .args(["-f", "%{file}", query])
            .output()
            .ok()?;
        let path = String::from_utf8(out.stdout).ok()?;
        if path.ends_with(".ttf") || path.ends_with(".otf") {
            return Some(path);
        }
    }
    [
        "/usr/share/fonts/TTF/DejaVuSans.ttf",
        "/usr/share/fonts/dejavu/DejaVuSans.ttf",
    ]
    .iter()
    .find(|p| std::path::Path::new(p).is_file())
    .map(|p| p.to_string())
}

unsafe fn raster(
    gl: &Context,
    font: &fontdue::Font,
    text: &str,
    px: f32,
    max_w: f32,
) -> Result<(Texture, f32, f32)> {
    let adv = |c: char| font.metrics(c, px).advance_width;
    let mut chars: Vec<char> = text.chars().filter(|c| !c.is_control()).collect();
    let total: f32 = chars.iter().map(|&c| adv(c)).sum();
    if total > max_w {
        let ell = adv('…');
        let mut w = 0.0;
        let mut keep = 0;
        for (i, &c) in chars.iter().enumerate() {
            if w + adv(c) + ell > max_w {
                break;
            }
            w += adv(c);
            keep = i + 1;
        }
        chars.truncate(keep);
        chars.push('…');
    }
    if chars.is_empty() {
        return Err(anyhow!("пусто"));
    }
    let lm = font
        .horizontal_line_metrics(px)
        .ok_or_else(|| anyhow!("нет метрик"))?;
    let width = chars.iter().map(|&c| adv(c)).sum::<f32>().ceil() as usize + 2;
    let height = (lm.ascent - lm.descent).ceil() as usize + 2;
    let mut alpha = vec![0u8; width * height];
    let mut pen = 0.0f32;
    for &c in &chars {
        let (m, bitmap) = font.rasterize(c, px);
        let x0 = (pen + m.xmin as f32).round() as i32;
        let y0 = (lm.ascent - m.height as f32 - m.ymin as f32).round() as i32;
        for gy in 0..m.height {
            for gx in 0..m.width {
                let (x, y) = (x0 + gx as i32, y0 + gy as i32);
                if x >= 0 && y >= 0 && (x as usize) < width && (y as usize) < height {
                    let i = y as usize * width + x as usize;
                    alpha[i] = alpha[i].max(bitmap[gy * m.width + gx]);
                }
            }
        }
        pen += m.advance_width;
    }
    let mut rgba = Vec::with_capacity(width * height * 4);
    for a in alpha {
        rgba.extend_from_slice(&[255, 255, 255, a]);
    }
    let tex = gl.create_texture().map_err(|e| anyhow!(e))?;
    gl.bind_texture(glow::TEXTURE_2D, Some(tex));
    gl.pixel_store_i32(glow::UNPACK_ALIGNMENT, 1);
    gl.tex_image_2d(
        glow::TEXTURE_2D,
        0,
        glow::RGBA8 as i32,
        width as i32,
        height as i32,
        0,
        glow::RGBA,
        glow::UNSIGNED_BYTE,
        glow::PixelUnpackData::Slice(Some(rgba.as_slice())),
    );
    gl.tex_parameter_i32(
        glow::TEXTURE_2D,
        glow::TEXTURE_MIN_FILTER,
        glow::LINEAR as i32,
    );
    gl.tex_parameter_i32(
        glow::TEXTURE_2D,
        glow::TEXTURE_MAG_FILTER,
        glow::LINEAR as i32,
    );
    gl.tex_parameter_i32(
        glow::TEXTURE_2D,
        glow::TEXTURE_WRAP_S,
        glow::CLAMP_TO_EDGE as i32,
    );
    gl.tex_parameter_i32(
        glow::TEXTURE_2D,
        glow::TEXTURE_WRAP_T,
        glow::CLAMP_TO_EDGE as i32,
    );
    gl.bind_texture(glow::TEXTURE_2D, None);
    Ok((tex, width as f32, height as f32))
}
