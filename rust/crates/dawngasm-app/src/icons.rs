//! Exact Material Design icons rendered verbatim from the Kotlin `ImageVector`
//! definitions in `composeApp/src/commonMain/kotlin/androidx/compose/material/icons/`.
//! Packed as a zero-dependency RLE alpha atlas (`768x384`, 30 icons @ `96x96` each)
//! and drawn as a single GPU-tinted textured quad per icon.

use egui::{pos2, vec2, Color32, ColorImage, Context, Painter, Pos2, Rect, TextureHandle, TextureOptions, Ui};
use std::sync::OnceLock;

const ATLAS_W: usize = 768;
const ATLAS_H: usize = 384;
const CELL: usize = 96;
const COLS: usize = 8;
const ATLAS_RLE: &[u8] = include_bytes!("../assets/icons_atlas.rle");

static ATLAS_TEX: OnceLock<TextureHandle> = OnceLock::new();

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(usize)]
pub enum Icon {
    Home = 0,
    HomeFilled = 1,
    Library = 2,
    LibraryFilled = 3,
    Settings = 4,
    SettingsFilled = 5,
    Search = 6,
    Close = 7,
    Heart = 8,
    HeartFilled = 9,
    Download = 10,
    DownloadDone = 11,
    History = 12,
    Hub = 13,
    Play = 14,
    Pause = 15,
    SkipNext = 16,
    Palette = 17,
    Lock = 18,
    Sync = 19,
    FolderOpen = 20,
    Info = 21,
    Add = 22,
    Delete = 23,
    Tag = 24,
    Sort = 25,
    Schedule = 26,
    Waveform = 27,
    ExpandMore = 28,
    ExpandLess = 29,
    #[allow(dead_code)]
    ArrowBack = 30,
}

fn decode_atlas() -> ColorImage {
    let mut pixels = Vec::with_capacity(ATLAS_W * ATLAS_H);
    let mut iter = ATLAS_RLE.chunks_exact(2);
    for chunk in iter.by_ref() {
        let count = chunk[0] as usize;
        let alpha = chunk[1];
        // Premultiplied white alpha (r=a, g=a, b=a, a=a) for crisp GPU tinting.
        let c = Color32::from_rgba_premultiplied(alpha, alpha, alpha, alpha);
        pixels.resize(pixels.len() + count, c);
    }
    pixels.resize(ATLAS_W * ATLAS_H, Color32::TRANSPARENT);
    ColorImage {
        size: [ATLAS_W, ATLAS_H],
        pixels,
    }
}

/// Ensures the GPU icon atlas texture is uploaded once per process.
pub fn ensure_icon_atlas(ctx: &Context) {
    let _ = ATLAS_TEX.get_or_init(|| {
        ctx.load_texture(
            "dawngasm_material_icons",
            decode_atlas(),
            TextureOptions::LINEAR,
        )
    });
}

pub fn draw_icon(painter: &Painter, icon: Icon, center: Pos2, size: f32, color: Color32) {
    let tex = ATLAS_TEX.get_or_init(|| {
        painter.ctx().load_texture(
            "dawngasm_material_icons",
            decode_atlas(),
            TextureOptions::LINEAR,
        )
    });

    if icon == Icon::ArrowBack {
        // Fallback crisp vector arrow-back (not in Kotlin mobile icons set).
        let s = size / 24.0;
        let sw = (2.0 * s).max(1.2);
        let stroke = egui::Stroke::new(sw, color);
        let p = |x: f32, y: f32| pos2(center.x + (x - 12.0) * s, center.y + (y - 12.0) * s);
        painter.line_segment([p(20.0, 12.0), p(5.0, 12.0)], stroke);
        painter.add(egui::Shape::line(vec![p(11.0, 6.0), p(5.0, 12.0), p(11.0, 18.0)], stroke));
        return;
    }

    let idx = icon as usize;
    let col = idx % COLS;
    let row = idx / COLS;
    let u0 = (col * CELL) as f32 / ATLAS_W as f32;
    let v0 = (row * CELL) as f32 / ATLAS_H as f32;
    let u1 = ((col + 1) * CELL) as f32 / ATLAS_W as f32;
    let v1 = ((row + 1) * CELL) as f32 / ATLAS_H as f32;
    let uv = Rect::from_min_max(pos2(u0, v0), pos2(u1, v1));
    let rect = Rect::from_center_size(center, vec2(size, size));
    painter.image(tex.id(), rect, uv, color);
}

#[allow(dead_code)]
pub fn draw_icon_ui(ui: &mut Ui, icon: Icon, size: f32, color: Color32) -> egui::Response {
    let (rect, resp) = ui.allocate_exact_size(vec2(size, size), egui::Sense::hover());
    draw_icon(ui.painter(), icon, rect.center(), size, color);
    resp
}
