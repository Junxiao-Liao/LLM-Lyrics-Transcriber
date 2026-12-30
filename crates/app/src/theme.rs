use gpui::{px, rgb, rgba, Pixels, Rgba, WindowAppearance};
use lyrics_storage::app_settings::ThemePreference;

#[derive(Clone, Copy, Debug)]
pub struct Theme {
    pub canvas: Rgba,
    pub panel: Rgba,
    pub elevated: Rgba,
    pub selected: Rgba,
    pub selected_segment: Rgba,
    pub border_subtle: Rgba,
    pub border_default: Rgba,
    pub border_focus: Rgba,
    pub text_primary: Rgba,
    pub text_secondary: Rgba,
    pub accent_fill: Rgba,
    pub accent_fill_hover: Rgba,
    pub accent_ink: Rgba,
    pub accent_text: Rgba,
    pub accent_subtle: Rgba,
    pub text_selection: Rgba,
    pub text_selection_unfocused: Rgba,
    pub status_success: Rgba,
    pub status_warning: Rgba,
    pub status_error: Rgba,
    pub shadow: Rgba,
    pub font_scale: f32,
}

impl Theme {
    pub fn dark() -> Self {
        Self {
            canvas: rgb(0x171512),
            panel: rgb(0x1E1B17),
            elevated: rgb(0x2A2620),
            selected: rgb(0x38322A),
            selected_segment: rgb(0x4A4339),
            border_subtle: rgb(0x2F2A24),
            border_default: rgb(0x4A4339),
            border_focus: rgb(0xF4EFE7),
            text_primary: rgb(0xF4EFE7),
            text_secondary: rgb(0xB5AC9E),
            accent_fill: rgb(0xF0B458),
            accent_fill_hover: rgb(0xFFC876),
            accent_ink: rgb(0x1C1508),
            accent_text: rgb(0xF0B458),
            accent_subtle: rgba(0xF0B45824),
            text_selection: rgba(0xF0B45859),
            text_selection_unfocused: rgba(0xF0B4582E),
            status_success: rgb(0x8CCB93),
            status_warning: rgb(0xF29A6B),
            status_error: rgb(0xF58A80),
            shadow: rgba(0x00000080),
            font_scale: 1.0,
        }
    }

    pub fn light() -> Self {
        Self {
            canvas: rgb(0xFDFBF8),
            panel: rgb(0xF6F2EB),
            elevated: rgb(0xEDE7DD),
            selected: rgb(0xE5DCCD),
            selected_segment: rgb(0xFDFBF8),
            border_subtle: rgb(0xE9E2D6),
            border_default: rgb(0xCBC0AE),
            border_focus: rgb(0x26211A),
            text_primary: rgb(0x26211A),
            text_secondary: rgb(0x665D50),
            accent_fill: rgb(0xF2B24C),
            accent_fill_hover: rgb(0xE9A336),
            accent_ink: rgb(0x1C1508),
            accent_text: rgb(0x8A5200),
            accent_subtle: rgba(0xF2B24C33),
            text_selection: rgba(0xF2B24C73),
            text_selection_unfocused: rgba(0xF2B24C40),
            status_success: rgb(0x2F6B3C),
            status_warning: rgb(0xA33F12),
            status_error: rgb(0xB3261E),
            shadow: rgba(0x3D2E1433),
            font_scale: 1.0,
        }
    }

    pub fn small_text_size(&self) -> Pixels {
        px(12.0 * self.font_scale)
    }

    pub fn body_text_size(&self) -> Pixels {
        px(14.0 * self.font_scale)
    }

    pub fn lyric_text_size(&self) -> Pixels {
        px(17.0 * self.font_scale)
    }

    pub fn heading_text_size(&self) -> Pixels {
        px(22.0 * self.font_scale)
    }

    pub fn control_size(&self, size: f32) -> Pixels {
        px((size * self.font_scale.max(0.85)).round())
    }

    pub fn panel_size(&self, size: f32) -> Pixels {
        px((size * self.font_scale.clamp(0.85, 1.4)).round())
    }

    pub fn resolve(preference: ThemePreference, appearance: WindowAppearance) -> Self {
        match preference {
            ThemePreference::Dark => Self::dark(),
            ThemePreference::Light => Self::light(),
            ThemePreference::System => match appearance {
                WindowAppearance::Light | WindowAppearance::VibrantLight => Self::light(),
                WindowAppearance::Dark | WindowAppearance::VibrantDark => Self::dark(),
            },
        }
    }
}

pub fn with_alpha(mut color: Rgba, alpha: f32) -> Rgba {
    color.a = alpha;
    color
}
