//! Exact color palettes, dimensions, and visual tokens extracted verbatim from
//! `Color.kt`, `Dimens.kt`, `Type.kt`, and `Theme.kt`.

use dawngasm_core::AppTheme;
use egui::{Color32, CornerRadius, FontId};

pub const fn hex(rgb: u32) -> Color32 {
    Color32::from_rgb(
        ((rgb >> 16) & 0xFF) as u8,
        ((rgb >> 8) & 0xFF) as u8,
        (rgb & 0xFF) as u8,
    )
}

pub const fn argb(argb: u32) -> Color32 {
    let a = ((argb >> 24) & 0xFF) as u16;
    let r = (((argb >> 16) & 0xFF) as u16 * a + 127) / 255;
    let g = (((argb >> 8) & 0xFF) as u16 * a + 127) / 255;
    let b = ((argb & 0xFF) as u16 * a + 127) / 255;
    Color32::from_rgba_premultiplied(r as u8, g as u8, b as u8, a as u8)
}

#[derive(Debug, Clone, Copy)]
pub struct ColorScheme {
    pub primary: Color32,
    pub on_primary: Color32,
    pub primary_container: Color32,
    pub on_primary_container: Color32,
    pub secondary: Color32,
    pub on_secondary: Color32,
    pub secondary_container: Color32,
    pub on_secondary_container: Color32,
    pub tertiary: Color32,
    pub on_tertiary: Color32,
    pub tertiary_container: Color32,
    pub on_tertiary_container: Color32,
    pub error: Color32,
    pub on_error: Color32,
    pub error_container: Color32,
    pub on_error_container: Color32,
    pub background: Color32,
    pub on_background: Color32,
    pub surface: Color32,
    pub on_surface: Color32,
    pub surface_variant: Color32,
    pub on_surface_variant: Color32,
    pub surface_container_lowest: Color32,
    pub surface_container_low: Color32,
    pub surface_container: Color32,
    pub surface_container_high: Color32,
    pub surface_container_highest: Color32,
    pub outline: Color32,
    pub outline_variant: Color32,
}

pub const PINK_LIGHT: ColorScheme = ColorScheme {
    primary: hex(0xB01E5B),
    on_primary: hex(0xFFFFFF),
    primary_container: hex(0xFFD9E2),
    on_primary_container: hex(0x3F001F),
    secondary: hex(0x7D5260),
    on_secondary: hex(0xFFFFFF),
    secondary_container: hex(0xFFD9E2),
    on_secondary_container: hex(0x31101C),
    tertiary: hex(0x9E4425),
    on_tertiary: hex(0xFFFFFF),
    tertiary_container: hex(0xFFDBCF),
    on_tertiary_container: hex(0x3A0B00),
    error: hex(0xBA1A1A),
    on_error: hex(0xFFFFFF),
    error_container: hex(0xFFDAD6),
    on_error_container: hex(0x410002),
    background: hex(0xFFF8F7),
    on_background: hex(0x22191B),
    surface: hex(0xFFF8F7),
    on_surface: hex(0x22191B),
    surface_variant: hex(0xF2DDE3),
    on_surface_variant: hex(0x514347),
    surface_container_lowest: hex(0xFFFFFF),
    surface_container_low: hex(0xFFF0F3),
    surface_container: hex(0xFCE9ED),
    surface_container_high: hex(0xF6E3E7),
    surface_container_highest: hex(0xF0DEE2),
    outline: hex(0x857377),
    outline_variant: hex(0xD5C2C6),
};

pub const PINK_DARK: ColorScheme = ColorScheme {
    primary: hex(0xFFB1C8),
    on_primary: hex(0x5E1133),
    primary_container: hex(0x8E1B52),
    on_primary_container: hex(0xFFD9E2),
    secondary: hex(0xE3BDC6),
    on_secondary: hex(0x422931),
    secondary_container: hex(0x5A3F47),
    on_secondary_container: hex(0xFFD9E2),
    tertiary: hex(0xFFB59B),
    on_tertiary: hex(0x5E1600),
    tertiary_container: hex(0x7F2B0F),
    on_tertiary_container: hex(0xFFDBCF),
    error: hex(0xFFB4AB),
    on_error: hex(0x690005),
    error_container: hex(0x93000A),
    on_error_container: hex(0xFFDAD6),
    background: hex(0x1A1113),
    on_background: hex(0xF0DEE2),
    surface: hex(0x1A1113),
    on_surface: hex(0xF0DEE2),
    surface_variant: hex(0x514347),
    on_surface_variant: hex(0xD5C2C6),
    surface_container_lowest: hex(0x140C0E),
    surface_container_low: hex(0x22191B),
    surface_container: hex(0x271D1F),
    surface_container_high: hex(0x32272A),
    surface_container_highest: hex(0x3D3234),
    outline: hex(0x9F8C91),
    outline_variant: hex(0x514347),
};

pub const SAIKOU: ColorScheme = ColorScheme {
    primary: hex(0xF58FBA),
    on_primary: hex(0x33081C),
    primary_container: hex(0x8F2857),
    on_primary_container: hex(0xFFDBE9),
    secondary: hex(0x91A6FF),
    on_secondary: hex(0x0A1438),
    secondary_container: hex(0x262626),
    on_secondary_container: hex(0xEEEEEE),
    tertiary: hex(0x9AA7DC),
    on_tertiary: hex(0x0A1438),
    tertiary_container: hex(0x1B345E),
    on_tertiary_container: hex(0xDCEAFF),
    error: hex(0xFFB4AB),
    on_error: hex(0x690005),
    error_container: hex(0x93000A),
    on_error_container: hex(0xFFDAD6),
    background: hex(0x0E0C0C),
    on_background: hex(0xEEEEEE),
    surface: hex(0x0E0C0C),
    on_surface: hex(0xEEEEEE),
    surface_variant: hex(0x303030),
    on_surface_variant: argb(0xA8EEEEEE),
    surface_container_lowest: hex(0x090707),
    surface_container_low: hex(0x171717),
    surface_container: hex(0x1C1C1C),
    surface_container_high: hex(0x262626),
    surface_container_highest: hex(0x303030),
    outline: argb(0x7391A6FF),
    outline_variant: argb(0x24FFFFFF),
};

#[derive(Debug, Clone, Copy)]
pub struct VisualStyle {
    pub theme: AppTheme,
    pub is_prototype: bool,
    pub colors: ColorScheme,
    pub border_subtle: Color32,
    pub border_hover: Color32,
    pub border_input: Color32,
    pub hover_tint: Color32,
    pub search_bar_bg: Color32,
    pub search_bar_scrolled_bg: Color32,
    pub search_bar_border: Color32,
    pub search_shortcut_bg: Color32,
    pub pill_tabs_bg: Color32,
    pub pill_tabs_scrolled_bg: Color32,
    pub pill_tabs_border: Color32,
    pub mini_player_bg: Color32,
    pub mini_player_border: Color32,
    pub next_button_border: Color32,
    pub playing_card_bg: Color32,
    pub playing_card_border: Color32,
    pub lead_tag_color: Color32,
    pub tag_color: Color32,
    pub author_color: Color32,
    pub scrim_color: Color32,
    pub desktop_scrim_color: Color32,
    pub nav_active_indicator_border: Color32,
}

impl VisualStyle {
    pub fn for_theme(theme: AppTheme, dark: bool) -> Self {
        match theme {
            AppTheme::Pink => Self {
                theme,
                is_prototype: false,
                colors: if dark { PINK_DARK } else { PINK_LIGHT },
                border_subtle: Color32::TRANSPARENT,
                border_hover: Color32::TRANSPARENT,
                border_input: Color32::TRANSPARENT,
                hover_tint: Color32::TRANSPARENT,
                search_bar_bg: Color32::TRANSPARENT,
                search_bar_scrolled_bg: Color32::TRANSPARENT,
                search_bar_border: Color32::TRANSPARENT,
                search_shortcut_bg: Color32::TRANSPARENT,
                pill_tabs_bg: Color32::TRANSPARENT,
                pill_tabs_scrolled_bg: Color32::TRANSPARENT,
                pill_tabs_border: Color32::TRANSPARENT,
                mini_player_bg: Color32::TRANSPARENT,
                mini_player_border: Color32::TRANSPARENT,
                next_button_border: Color32::TRANSPARENT,
                playing_card_bg: Color32::TRANSPARENT,
                playing_card_border: Color32::TRANSPARENT,
                lead_tag_color: Color32::TRANSPARENT,
                tag_color: Color32::TRANSPARENT,
                author_color: Color32::TRANSPARENT,
                scrim_color: Color32::from_rgba_unmultiplied(0, 0, 0, 82),
                desktop_scrim_color: Color32::from_rgba_unmultiplied(0, 0, 0, 82),
                nav_active_indicator_border: Color32::TRANSPARENT,
            },
            AppTheme::Saikou => Self {
                theme,
                is_prototype: true,
                colors: SAIKOU,
                border_subtle: argb(0x24FFFFFF),
                border_hover: hex(0xFF007F),
                border_input: argb(0x7391A6FF),
                hover_tint: argb(0x149BC0FF),
                search_bar_bg: argb(0xE0262626),
                search_bar_scrolled_bg: argb(0xF2262626),
                search_bar_border: argb(0x24FFFFFF),
                search_shortcut_bg: argb(0x0AFFFFFF),
                pill_tabs_bg: argb(0xD11C1C1C),
                pill_tabs_scrolled_bg: argb(0xE61C1C1C),
                pill_tabs_border: argb(0x7391A6FF),
                mini_player_bg: hex(0x1C1C1C),
                mini_player_border: argb(0x7391A6FF),
                next_button_border: argb(0x475B9BFF),
                playing_card_bg: hex(0x1C1C1C),
                playing_card_border: hex(0xFF007F),
                lead_tag_color: hex(0xF58FBA),
                tag_color: hex(0x9AA7DC),
                author_color: hex(0xC7D7F5),
                scrim_color: argb(0x8F03050A),
                desktop_scrim_color: argb(0x5203050A),
                nav_active_indicator_border: argb(0x7391A6FF),
            },
        }
    }
}

/// Exact dimensions from `Dimens.kt`.
#[allow(dead_code)]
pub struct Dimens;

#[allow(dead_code)]
impl Dimens {
    pub const SCREEN_HORIZONTAL_PADDING: f32 = 16.0;

    pub const DESKTOP_MAX_CONTENT_WIDTH: f32 = 1600.0;
    pub const DESKTOP_HORIZONTAL_PADDING: f32 = 48.0;
    pub const DESKTOP_TOP_BAR_HEIGHT: f32 = 46.0;
    pub const DESKTOP_TOP_BAR_TOP_PADDING: f32 = 12.0;
    pub const DESKTOP_TOP_BAR_BOTTOM_PADDING: f32 = 8.0;
    pub const DESKTOP_NAV_ITEM_HEIGHT: f32 = 46.0;
    pub const DESKTOP_NAV_ITEM_PADDING: f32 = 16.0;
    pub const DESKTOP_NAV_GAP: f32 = 18.0;
    pub const DESKTOP_SECTION_GAP: f32 = 20.0;

    pub const DESKTOP_SEARCH_PANEL_WIDTH: f32 = 680.0;
    pub const DESKTOP_SEARCH_PANEL_TOP_PADDING: f32 = 88.0;

    // Material 3 Expressive grouped cards
    pub const CARD_CORNER_RADIUS_LARGE: f32 = 28.0;
    pub const CARD_CORNER_RADIUS_SMALL: f32 = 5.0;
    pub const CARD_CONNECTED_GAP: f32 = 3.0;
    pub const CARD_GROUP_GAP: f32 = 12.0;

    pub const CARD_INNER_START_PADDING: f32 = 20.0;
    pub const CARD_INNER_END_PADDING: f32 = 8.0;
    pub const CARD_INNER_VERTICAL_PADDING: f32 = 15.0;

    pub const SEARCH_ROW_HEIGHT: f32 = 52.0;
    pub const SEARCH_ROW_HORIZONTAL_PADDING: f32 = 20.0;
    pub const SEARCH_ICON_SIZE: f32 = 24.0;

    pub const FAB_SIZE: f32 = 68.0;
    pub const FAB_ICON_SIZE: f32 = 28.0;

    pub const MINI_PLAYER_HEIGHT: f32 = 72.0;
    pub const MINI_PLAYER_EXPANDED_HEIGHT: f32 = 148.0;
    pub const MINI_PLAYER_HORIZONTAL_MARGIN: f32 = 12.0;
    pub const MINI_PLAYER_BOTTOM_MARGIN: f32 = 8.0;
    pub const MINI_PLAYER_START_PADDING: f32 = 20.0;
    pub const MINI_PLAYER_END_PADDING: f32 = 8.0;
    pub const MINI_PLAYER_ACTIONS_GAP: f32 = 7.0;

    pub const MINI_PLAYER_HEART_SIZE: f32 = 46.0;
    pub const MINI_PLAYER_PLAY_PAUSE_SIZE: f32 = 46.0;
    pub const MINI_PLAYER_NEXT_SIZE: f32 = 52.0;

    pub const PILL_TABS_HEIGHT: f32 = 56.0;
    pub const PILL_TABS_INNER_PADDING: f32 = 4.0;
    pub const PILL_TABS_ICON_SIZE: f32 = 18.0;
}

/// Installs the embedded Roboto Regular / Medium / Bold font families so
/// every text style matches Android Material 3 (`Type.kt`) instead of egui's
/// thin default `Ubuntu-Light` font.
pub fn install_fonts(ctx: &egui::Context) {
    let mut fonts = egui::FontDefinitions::default();
    fonts.font_data.insert(
        "roboto_regular".to_owned(),
        egui::FontData::from_static(include_bytes!("../assets/fonts/Roboto-Regular.ttf")).into(),
    );
    fonts.font_data.insert(
        "roboto_medium".to_owned(),
        egui::FontData::from_static(include_bytes!("../assets/fonts/Roboto-Medium.ttf")).into(),
    );
    fonts.font_data.insert(
        "roboto_bold".to_owned(),
        egui::FontData::from_static(include_bytes!("../assets/fonts/Roboto-Bold.ttf")).into(),
    );
    fonts.font_data.insert(
        "noto_emoji".to_owned(),
        egui::FontData::from_static(include_bytes!("../assets/fonts/NotoEmoji-Regular.ttf")).into(),
    );

    // Replace default Proportional with Roboto-Regular + NotoEmoji vector fallback.
    let prop = fonts
        .families
        .entry(egui::FontFamily::Proportional)
        .or_default();
    prop.insert(0, "roboto_regular".to_owned());
    prop.insert(1, "noto_emoji".to_owned());

    // Dedicated Medium and Bold families matching Type.kt weights.
    let mut medium_family = vec![
        "roboto_medium".to_owned(),
        "roboto_regular".to_owned(),
        "noto_emoji".to_owned(),
    ];
    let mut bold_family = vec![
        "roboto_bold".to_owned(),
        "roboto_medium".to_owned(),
        "roboto_regular".to_owned(),
        "noto_emoji".to_owned(),
    ];
    for f in prop.iter().skip(2) {
        medium_family.push(f.clone());
        bold_family.push(f.clone());
    }
    fonts
        .families
        .insert(egui::FontFamily::Name("Medium".into()), medium_family);
    fonts
        .families
        .insert(egui::FontFamily::Name("Bold".into()), bold_family);

    ctx.set_fonts(fonts);
}

/// Exact typography scale and font weights from `Type.kt`.
#[allow(dead_code)]
pub struct TypeScale;

#[allow(dead_code)]
impl TypeScale {
    fn medium_family() -> egui::FontFamily {
        egui::FontFamily::Name("Medium".into())
    }
    fn bold_family() -> egui::FontFamily {
        egui::FontFamily::Name("Bold".into())
    }

    pub fn headline_large() -> FontId {
        FontId::new(32.0, Self::bold_family())
    }
    pub fn headline_medium() -> FontId {
        FontId::new(28.0, Self::bold_family())
    }
    pub fn title_large() -> FontId {
        FontId::new(22.0, Self::bold_family())
    }
    pub fn title_medium() -> FontId {
        FontId::new(16.0, Self::medium_family())
    }
    pub fn title_small() -> FontId {
        FontId::new(14.0, Self::bold_family())
    }
    pub fn body_large() -> FontId {
        FontId::proportional(16.0)
    }
    pub fn body_medium() -> FontId {
        FontId::proportional(14.0)
    }
    pub fn body_small() -> FontId {
        FontId::proportional(12.0)
    }
    pub fn body_small_medium() -> FontId {
        FontId::new(12.0, Self::medium_family())
    }
    pub fn label_large() -> FontId {
        FontId::new(14.0, Self::bold_family())
    }
    pub fn label_medium() -> FontId {
        FontId::new(12.0, Self::medium_family())
    }
}

/// Material 3 Expressive grouped card position.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CardGroupPosition {
    Standalone,
    First,
    Middle,
    Last,
}

impl CardGroupPosition {
    pub fn for_index(index: usize, count: usize) -> Self {
        if count <= 1 {
            Self::Standalone
        } else if index == 0 {
            Self::First
        } else if index + 1 == count {
            Self::Last
        } else {
            Self::Middle
        }
    }

    pub fn rounding(self) -> CornerRadius {
        let big = Dimens::CARD_CORNER_RADIUS_LARGE as u8;
        let small = Dimens::CARD_CORNER_RADIUS_SMALL as u8;
        match self {
            Self::Standalone => CornerRadius::same(big),
            Self::First => CornerRadius {
                nw: big,
                ne: big,
                sw: small,
                se: small,
            },
            Self::Middle => CornerRadius::same(small),
            Self::Last => CornerRadius {
                nw: small,
                ne: small,
                sw: big,
                se: big,
            },
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn grouped_card_positions_match_m3_expressive() {
        assert_eq!(CardGroupPosition::for_index(0, 1), CardGroupPosition::Standalone);
        assert_eq!(CardGroupPosition::for_index(0, 3), CardGroupPosition::First);
        assert_eq!(CardGroupPosition::for_index(1, 3), CardGroupPosition::Middle);
        assert_eq!(CardGroupPosition::for_index(2, 3), CardGroupPosition::Last);
        assert_eq!(CardGroupPosition::First.rounding().nw, 28);
        assert_eq!(CardGroupPosition::First.rounding().sw, 5);
        assert_eq!(CardGroupPosition::Last.rounding().nw, 5);
        assert_eq!(CardGroupPosition::Last.rounding().sw, 28);
    }

    #[test]
    fn saikou_palette_matches_exact_hex() {
        let s = VisualStyle::for_theme(AppTheme::Saikou, true);
        assert!(s.is_prototype);
        assert_eq!(s.playing_card_border, hex(0xFF007F));
        assert_eq!(s.lead_tag_color, hex(0xF58FBA));
        assert_eq!(s.tag_color, hex(0x9AA7DC));
        assert_eq!(s.author_color, hex(0xC7D7F5));
    }
}
