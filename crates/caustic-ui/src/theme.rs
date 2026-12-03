use caustic_common::CausticConfig;
use iced::{Color, Font};

/// Основной шрифт интерфейса. Если Inter не установлен (`sudo pacman -S inter-font`),
/// используется системный sans-serif.
pub const FONT: Font = Font::with_name("Inter");

// Постоянные отступы (px). Размеры, зависящие от конфига, считает `Theme`.
pub const BAR_PAD_TOP: f32 = 6.0;
pub const BAR_PAD_BOTTOM: f32 = 14.0; // blur 10 + offset 3
pub const BAR_PAD_SIDE: f32 = 12.0;

pub const TILE_GAP: f32 = 9.0;
pub const DOCK_ITEMS: f32 = 6.0;
pub const DOCK_MAX_EXTRA: f32 = 6.0;
pub const DOCK_SEPARATOR: f32 = 1.0;
pub const DOCK_INNER_PAD_X: f32 = 12.0;
pub const DOCK_INNER_PAD_TOP: f32 = 9.0;
pub const DOCK_INNER_PAD_BOTTOM: f32 = 6.0;
pub const DOCK_INDICATOR_H: f32 = 3.0;
pub const DOCK_INDICATOR_GAP: f32 = 4.0;
pub const DOCK_SHADOW_PAD_X: f32 = 16.0;
/// 8 под тень + место для подсказки над плиткой
pub const DOCK_SHADOW_PAD_TOP: f32 = 40.0;
pub const DOCK_SHADOW_PAD_BOTTOM: f32 = 16.0;

/// Всё, что оболочка берёт из `[appearance]` и `[shell]` конфига: цвета, скругления, размеры.
#[derive(Debug, Clone)]
pub struct Theme {
    pub dark: bool,
    pub accent: Color,
    /// акцент, читаемый как цвет текста на фоне стекла
    pub accent_fg: Color,
    /// цвет текста/иконок на заливке акцентом
    #[allow(dead_code)]
    pub accent_on: Color,
    pub text: Color,
    pub text_muted: Color,
    pub text_dim: Color,
    pub icon: Color,
    pub glass_bg: Color,
    pub glass_border: Color,
    pub tooltip_bg: Color,
    pub ok: Color,
    pub warn: Color,
    pub danger: Color,
    /// база полупрозрачных подложек: белая на тёмной теме, тёмная на светлой
    ink: Color,
    pub corner: f32,
    /// высота карточки верхней панели
    pub bar_h: f32,
    /// сторона плитки дока
    pub tile: f32,
}

impl Default for Theme {
    fn default() -> Self {
        Self::build("dark", "#38BDF8", 12.0, 38, 64)
    }
}

impl Theme {
    pub fn from_config(cfg: &CausticConfig) -> Self {
        Self::build(
            &cfg.appearance.theme_mode,
            &cfg.appearance.accent_color,
            cfg.appearance.corner_radius,
            cfg.shell.bar_height,
            cfg.shell.dock_height,
        )
    }

    pub fn load() -> Self {
        CausticConfig::load_from_file(&CausticConfig::default_path())
            .map(|c| Self::from_config(&c))
            .unwrap_or_default()
    }

    pub fn build(
        mode: &str,
        accent_hex: &str,
        corner: f32,
        bar_height: u32,
        dock_height: u32,
    ) -> Self {
        // "auto" определить из оболочки нельзя — считаем тёмной.
        let dark = mode != "light";
        let accent = parse_hex(accent_hex).unwrap_or(Color::from_rgb(0.2196, 0.7412, 0.9725));
        let luma = 0.299 * accent.r + 0.587 * accent.g + 0.114 * accent.b;
        let accent_on = if luma > 0.55 {
            Color::from_rgb(0.027, 0.051, 0.086)
        } else {
            Color::WHITE
        };
        let accent_fg = if dark {
            mix(accent, Color::WHITE, 0.35)
        } else {
            mix(accent, Color::BLACK, 0.40)
        };

        let fixed_v =
            DOCK_INNER_PAD_TOP + DOCK_INNER_PAD_BOTTOM + DOCK_INDICATOR_GAP + DOCK_INDICATOR_H;
        let tile = (dock_height as f32 - fixed_v).clamp(30.0, 64.0);
        let bar_h = (bar_height as f32).clamp(28.0, 64.0);
        let corner = corner.clamp(0.0, 24.0);

        if dark {
            Self {
                dark,
                accent,
                accent_fg,
                accent_on,
                text: Color::from_rgb(0.902, 0.929, 0.953),
                text_muted: Color::from_rgb(0.796, 0.835, 0.882),
                text_dim: Color::from_rgb(0.455, 0.514, 0.592),
                icon: Color::from_rgb(0.796, 0.835, 0.882),
                glass_bg: Color::from_rgba(0.043, 0.063, 0.102, 0.82),
                glass_border: Color::from_rgba(0.68, 0.86, 1.0, 0.16),
                tooltip_bg: Color::from_rgba(0.043, 0.063, 0.102, 0.96),
                ok: Color::from_rgb(0.204, 0.827, 0.6),
                warn: Color::from_rgb(0.984, 0.749, 0.141),
                danger: Color::from_rgb(0.973, 0.443, 0.443),
                ink: Color::WHITE,
                corner,
                bar_h,
                tile,
            }
        } else {
            Self {
                dark,
                accent,
                accent_fg,
                accent_on,
                text: Color::from_rgb(0.059, 0.090, 0.165),
                text_muted: Color::from_rgb(0.20, 0.255, 0.333),
                text_dim: Color::from_rgb(0.42, 0.47, 0.55),
                icon: Color::from_rgb(0.20, 0.255, 0.333),
                glass_bg: Color::from_rgba(0.96, 0.975, 0.99, 0.84),
                glass_border: Color::from_rgba(0.059, 0.090, 0.165, 0.14),
                tooltip_bg: Color::from_rgba(0.98, 0.985, 0.995, 0.97),
                ok: Color::from_rgb(0.02, 0.59, 0.41),
                warn: Color::from_rgb(0.71, 0.33, 0.04),
                danger: Color::from_rgb(0.86, 0.15, 0.15),
                ink: Color::from_rgb(0.059, 0.090, 0.165),
                corner,
                bar_h,
                tile,
            }
        }
    }

    /// Палитра для стандартных виджетов iced (кнопки, ползунки, поля ввода) в стиле рабочего стола.
    pub fn iced_theme(&self) -> iced::Theme {
        let background = if self.dark {
            Color::from_rgb(0.047, 0.067, 0.106)
        } else {
            Color::from_rgb(0.949, 0.961, 0.976)
        };
        iced::Theme::custom(
            "Caustic".to_string(),
            iced::theme::Palette {
                background,
                text: self.text,
                primary: self.accent,
                success: self.ok,
                danger: self.danger,
            },
        )
    }

    /// Полупрозрачная подложка поверх стекла.
    pub fn tint(&self, alpha: f32) -> Color {
        Color {
            a: alpha,
            ..self.ink
        }
    }

    pub fn accent_a(&self, alpha: f32) -> Color {
        Color {
            a: alpha,
            ..self.accent
        }
    }

    // Радиусы выводятся из corner_radius, чтобы вся оболочка скруглена согласованно.
    pub fn r_bar(&self) -> f32 {
        self.corner
    }
    pub fn r_dock(&self) -> f32 {
        self.corner * 1.5
    }
    pub fn r_tile(&self) -> f32 {
        self.corner
    }
    pub fn r_small(&self) -> f32 {
        (self.corner * 0.6).max(3.0)
    }

    // --- размеры поверхностей layer-shell ---
    pub fn bar_surface_h(&self) -> u32 {
        (BAR_PAD_TOP + self.bar_h + BAR_PAD_BOTTOM) as u32
    }
    pub fn bar_exclusive(&self) -> i32 {
        (BAR_PAD_TOP + self.bar_h + 6.0) as i32
    }
    pub fn dock_capsule_w(&self) -> f32 {
        DOCK_ITEMS * self.tile + DOCK_SEPARATOR + DOCK_ITEMS * TILE_GAP + 2.0 * DOCK_INNER_PAD_X
    }
    pub fn dock_capsule_h(&self) -> f32 {
        DOCK_INNER_PAD_TOP
            + self.tile
            + DOCK_INDICATOR_GAP
            + DOCK_INDICATOR_H
            + DOCK_INNER_PAD_BOTTOM
    }
    pub fn dock_surface_w(&self) -> u32 {
        // запас под значки запущенных приложений, которых нет среди закреплённых
        (self.dock_capsule_w() + DOCK_MAX_EXTRA * (self.tile + TILE_GAP) + 2.0 * DOCK_SHADOW_PAD_X)
            as u32
    }
    pub fn dock_surface_h(&self) -> u32 {
        (self.dock_capsule_h() + DOCK_SHADOW_PAD_TOP + DOCK_SHADOW_PAD_BOTTOM) as u32
    }
    pub fn dock_exclusive(&self) -> i32 {
        (self.dock_capsule_h() + DOCK_SHADOW_PAD_BOTTOM + 4.0) as i32
    }
}

fn mix(a: Color, b: Color, t: f32) -> Color {
    Color::from_rgb(
        a.r + (b.r - a.r) * t,
        a.g + (b.g - a.g) * t,
        a.b + (b.b - a.b) * t,
    )
}

fn parse_hex(hex: &str) -> Option<Color> {
    let t = hex.trim().trim_start_matches('#');
    let byte = |i: usize| u8::from_str_radix(t.get(i..i + 2)?, 16).ok();
    Some(Color::from_rgb8(byte(0)?, byte(2)?, byte(4)?))
}
