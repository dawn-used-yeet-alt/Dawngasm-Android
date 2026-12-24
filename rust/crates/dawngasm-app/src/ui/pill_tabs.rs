//! Exact Rust port of `PillTabs.kt` with sliding spring indicator and 180 ms
//! container/content color transitions.

use crate::anim::{lerp_color, SpringSpec, SpringValue, TweenValue};
use crate::icons::{draw_icon, Icon};
use crate::theme::{Dimens, TypeScale, VisualStyle};
use dawngasm_core::LibrarySubTab;
use egui::{vec2, Align2, Color32, Id, Rect, CornerRadius, Sense, Stroke, Ui};

pub fn pill_tabs(
    ui: &mut Ui,
    style: &VisualStyle,
    selected: LibrarySubTab,
    is_scrolled: bool,
) -> Option<LibrarySubTab> {
    let avail_w = ui.available_width().max(240.0);
    let (rect, _) = ui.allocate_exact_size(vec2(avail_w, Dimens::PILL_TABS_HEIGHT), Sense::hover());
    let dt = ui.input(|i| i.stable_dt);

    let scroll_id = Id::new("pill_tabs_scroll_t");
    let mut scroll_t: TweenValue = ui
        .ctx()
        .data_mut(|d| *d.get_temp_mut_or(scroll_id, TweenValue::new(0.0)));
    if scroll_t.animate_to(if is_scrolled { 1.0 } else { 0.0 }, 0.18, dt) {
        ui.ctx().request_repaint();
    }
    ui.ctx().data_mut(|d| d.insert_temp(scroll_id, scroll_t));

    let bg = if style.is_prototype {
        lerp_color(style.pill_tabs_bg, style.pill_tabs_scrolled_bg, scroll_t.value)
    } else {
        style.colors.surface_container_high
    };

    let painter = ui.painter();
    let rounding = CornerRadius::same((Dimens::PILL_TABS_HEIGHT * 0.5) as u8);
    painter.rect_filled(rect, rounding, bg);
    if style.is_prototype {
        painter.rect_stroke(rect, rounding, Stroke::new(1.0_f32, style.pill_tabs_border), egui::StrokeKind::Inside);
    }

    let inner = rect.shrink(Dimens::PILL_TABS_INNER_PADDING);
    let tab_w = inner.width() / 3.0;
    let target_idx = match selected {
        LibrarySubTab::History => 0.0,
        LibrarySubTab::Saved => 1.0,
        LibrarySubTab::Downloads => 2.0,
    };

    let ind_id = Id::new("pill_tabs_indicator");
    let mut anim_idx: SpringValue = ui
        .ctx()
        .data_mut(|d| *d.get_temp_mut_or(ind_id, SpringValue::new(target_idx)));
    if anim_idx.animate_to(target_idx, SpringSpec::LOW_BOUNCY_MED_LOW, dt) {
        ui.ctx().request_repaint();
    }
    ui.ctx().data_mut(|d| d.insert_temp(ind_id, anim_idx));

    let indicator_rect = Rect::from_min_size(
        egui::pos2(inner.left() + tab_w * anim_idx.value, inner.top()),
        vec2(tab_w, inner.height()),
    );
    painter.rect_filled(
        indicator_rect,
        CornerRadius::same((inner.height() * 0.5) as u8),
        style.colors.primary,
    );

    let tabs = [
        (LibrarySubTab::History, "History", Icon::History),
        (
            LibrarySubTab::Saved,
            "Saved",
            if selected == LibrarySubTab::Saved {
                Icon::HeartFilled
            } else {
                Icon::Heart
            },
        ),
        (
            LibrarySubTab::Downloads,
            "Downloads",
            if selected == LibrarySubTab::Downloads {
                Icon::DownloadDone
            } else {
                Icon::Download
            },
        ),
    ];

    let mut clicked = None;
    for (i, (tab, label, icon)) in tabs.into_iter().enumerate() {
        let tab_rect = Rect::from_min_size(
            egui::pos2(inner.left() + tab_w * i as f32, inner.top()),
            vec2(tab_w, inner.height()),
        );
        let resp = ui.interact(tab_rect, Id::new(("pill_tab_item", i)), Sense::click());
        if resp.clicked() {
            clicked = Some(tab);
        }
        let is_sel = selected == tab;
        let color = if is_sel {
            style.colors.on_primary
        } else if style.is_prototype {
            Color32::WHITE
        } else {
            style.colors.on_surface_variant
        };
        let galley = ui
            .painter()
            .layout_no_wrap(label.to_string(), TypeScale::label_large(), color);
        let total_w = 18.0 + 5.0 + galley.size().x;
        let start_x = tab_rect.center().x - total_w * 0.5;
        let icon_center = egui::pos2(start_x + 9.0, tab_rect.center().y);
        draw_icon(painter, icon, icon_center, 18.0, color);
        painter.text(
            egui::pos2(start_x + 18.0 + 5.0, tab_rect.center().y),
            Align2::LEFT_CENTER,
            label,
            TypeScale::label_large(),
            color,
        );
    }

    clicked
}
