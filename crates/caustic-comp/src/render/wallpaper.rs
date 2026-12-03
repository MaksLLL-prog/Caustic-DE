//! Загрузка картинки обоев в GL-текстуру.
use anyhow::{anyhow, Result};
use smithay::reexports::glow::{self, Context, HasContext, Texture};
use std::path::Path;

pub struct WallpaperTexture {
    pub texture: Texture,
    pub width: f32,
    pub height: f32,
}

/// Декодирует файл (png/jpeg/webp), уменьшает до 4K и загружает как RGBA8 с мипмапами.
pub unsafe fn load(gl: &Context, path: &Path) -> Result<WallpaperTexture> {
    let mut img = image::open(path).map_err(|e| anyhow!("{}: {e}", path.display()))?;
    if img.width() > 3840 || img.height() > 2160 {
        img = img.resize(3840, 2160, image::imageops::FilterType::Triangle);
    }
    let rgba = img.to_rgba8();
    let (w, h) = (rgba.width() as i32, rgba.height() as i32);

    let tex = gl.create_texture().map_err(|e| anyhow!(e))?;
    gl.bind_texture(glow::TEXTURE_2D, Some(tex));
    gl.pixel_store_i32(glow::UNPACK_ALIGNMENT, 1);
    gl.tex_image_2d(
        glow::TEXTURE_2D,
        0,
        glow::RGBA8 as i32,
        w,
        h,
        0,
        glow::RGBA,
        glow::UNSIGNED_BYTE,
        glow::PixelUnpackData::Slice(Some(rgba.as_raw())),
    );
    gl.generate_mipmap(glow::TEXTURE_2D);
    gl.tex_parameter_i32(
        glow::TEXTURE_2D,
        glow::TEXTURE_MIN_FILTER,
        glow::LINEAR_MIPMAP_LINEAR as i32,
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
    Ok(WallpaperTexture {
        texture: tex,
        width: w as f32,
        height: h as f32,
    })
}
