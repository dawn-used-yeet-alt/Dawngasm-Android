//! Exact Rust port of `MorphingProgressIconButton.kt`.
//!
//! Draws a 46 dp progress-ring button whose outer & inner corner radii morph
//! from 23 dp -> 11 dp (squircle) on press using `SpringSpec::CARD_PRESS`.
//! Progress traces the exact morphing rounded-rect perimeter with rounded
//! caps; in indeterminate mode a 1.8 s linear loop sweeps an arc of length
//! `0.08 + 0.15 * (1 - cos(2*pi*phase))`.

use crate::anim::{SpringSpec, SpringValue};
use crate::icons::{draw_icon, Icon};
use egui::{pos2, vec2, Color32, Id, Rect, Response, Sense, Stroke, Ui};
use std::f32::consts::PI;

pub fn morphing_progress_icon_button(
    ui: &mut Ui,
    id_salt: impl std::hash::Hash,
    icon: Icon,
    icon_color: Color32,
    background_color: Color32,
    progress_color: Color32,
    button_color: Color32,
    progress: f32,
    indeterminate: bool,
    enabled: bool,
) -> Response {
    let size = 46.0;
    let (rect, resp) = ui.allocate_exact_size(vec2(size, size), Sense::click());
    let id = Id::new(("morph_btn", id_salt));
    let dt = ui.input(|i| i.stable_dt);

    let mut morph_state: SpringValue = ui
        .ctx()
        .data_mut(|d| *d.get_temp_mut_or(id, SpringValue::new(0.0)));
    let target = if resp.is_pointer_button_down_on() && enabled {
        1.0
    } else {
        0.0
    };
    if morph_state.animate_to(target, SpringSpec::CARD_PRESS, dt) {
        ui.ctx().request_repaint();
    }
    ui.ctx().data_mut(|d| d.insert_temp(id, morph_state));

    let morph = morph_state.value.clamp(0.0, 1.0);
    let outer_corner = 23.0 - 12.0 * morph;
    let inner_corner = 19.0 - 12.0 * morph;
    let inner_diameter = 38.0;
    let center = rect.center();
    let inner_rect = Rect::from_center_size(center, vec2(inner_diameter, inner_diameter));

    let painter = ui.painter();
    painter.rect_filled(rect, outer_corner.max(0.0) as u8, background_color);
    painter.rect_filled(inner_rect, inner_corner.max(0.0) as u8, button_color);

    // Draw progress ring around the morphing rounded-rect perimeter.
    let stroke_w = 1.6;
    let path_half = (44.0 - stroke_w) / 2.0;
    let path_r = (path_half - 12.0 * morph).clamp(0.0, path_half);
    let pts = rounded_rect_perimeter(center, path_half, path_r, 64);

    if indeterminate {
        let t = ui.input(|i| i.time) as f32;
        let phase = (t / 1.8).fract();
        let sweep = 0.08 + 0.15 * (1.0 - (2.0 * PI * phase).cos());
        draw_perimeter_segment(painter, &pts, phase, sweep, Stroke::new(stroke_w, progress_color));
        ui.ctx().request_repaint();
    } else if progress > 0.0 {
        draw_perimeter_segment(
            painter,
            &pts,
            0.0,
            progress.clamp(0.0, 1.0),
            Stroke::new(stroke_w, progress_color),
        );
    }

    draw_icon(painter, icon, center, 21.0, icon_color);
    resp
}

fn rounded_rect_perimeter(center: egui::Pos2, half: f32, r: f32, samples: usize) -> Vec<egui::Pos2> {
    let mut pts = Vec::with_capacity(samples);
    let left = center.x - half;
    let right = center.x + half;
    let top = center.y - half;
    let bottom = center.y + half;
    let straight = (half - r).max(0.0) * 2.0;
    let arc = 0.5 * PI * r;
    let total = 4.0 * (straight + arc);
    if total <= 0.0 {
        return pts;
    }

    for i in 0..samples {
        let mut d = (i as f32 / samples as f32) * total;
        let seg = straight + arc;
        let pt = if d < straight * 0.5 {
            pos2(center.x + d, top)
        } else {
            d -= straight * 0.5;
            if d < arc {
                let a = -0.5 * PI + (d / arc) * (0.5 * PI);
                pos2(right - r + a.cos() * r, top + r + a.sin() * r)
            } else {
                d -= arc;
                if d < straight {
                    pos2(right, top + r + d)
                } else {
                    d -= straight;
                    if d < arc {
                        let a = (d / arc) * (0.5 * PI);
                        pos2(right - r + a.cos() * r, bottom - r + a.sin() * r)
                    } else {
                        d -= arc;
                        if d < straight {
                            pos2(right - r - d, bottom)
                        } else {
                            d -= straight;
                            if d < arc {
                                let a = 0.5 * PI + (d / arc) * (0.5 * PI);
                                pos2(left + r + a.cos() * r, bottom - r + a.sin() * r)
                            } else {
                                d -= arc;
                                if d < straight {
                                    pos2(left, bottom - r - d)
                                } else {
                                    d -= straight;
                                    if d < arc {
                                        let a = PI + (d / arc) * (0.5 * PI);
                                        pos2(left + r + a.cos() * r, top + r + a.sin() * r)
                                    } else {
                                        d -= arc.min(seg);
                                        pos2(left + r + d, top)
                                    }
                                }
                            }
                        }
                    }
                }
            }
        };
        pts.push(pt);
    }
    pts
}

fn draw_perimeter_segment(
    painter: &egui::Painter,
    pts: &[egui::Pos2],
    start_frac: f32,
    sweep_frac: f32,
    stroke: Stroke,
) {
    let n = pts.len();
    if n < 2 || sweep_frac <= 0.0 {
        return;
    }
    let start_idx = ((start_frac.fract() + 1.0).fract() * n as f32) as usize % n;
    let count = ((sweep_frac.clamp(0.0, 1.0) * n as f32).ceil() as usize).clamp(2, n);
    let mut seg = Vec::with_capacity(count);
    for i in 0..count {
        seg.push(pts[(start_idx + i) % n]);
    }
    painter.add(egui::Shape::line(seg, stroke));
}
