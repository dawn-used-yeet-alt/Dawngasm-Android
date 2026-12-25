//! Crisp, resolution-independent vector icon painter matching the exact Material
//! Design icons used across Dawngasm. Rendered directly onto the GPU via egui
//! Painter with zero bitmap scaling overhead.

use egui::{pos2, vec2, Color32, Painter, Pos2, Rect, Stroke};
use std::f32::consts::PI;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Icon {
    Home,
    HomeFilled,
    Library,
    LibraryFilled,
    Settings,
    SettingsFilled,
    Search,
    Close,
    Heart,
    HeartFilled,
    Download,
    DownloadDone,
    History,
    Hub,
    Play,
    Pause,
    SkipNext,
    ArrowBack,
    Palette,
    Lock,
    Sync,
    FolderOpen,
    Info,
    Add,
    Delete,
    Tag,
    Sort,
    Schedule,
    Waveform,
}

pub fn draw_icon(painter: &Painter, icon: Icon, center: Pos2, size: f32, color: Color32) {
    let s = size / 24.0;
    let p = |x: f32, y: f32| pos2(center.x + (x - 12.0) * s, center.y + (y - 12.0) * s);
    let sw = (1.9 * s).max(1.2);
    let stroke = Stroke::new(sw, color);

    match icon {
        Icon::Home | Icon::HomeFilled => {
            let roof = vec![p(3.0, 11.0), p(12.0, 3.0), p(21.0, 11.0)];
            painter.line_segment([roof[0], roof[1]], stroke);
            painter.line_segment([roof[1], roof[2]], stroke);
            let body = vec![
                p(5.5, 10.0),
                p(5.5, 20.0),
                p(10.0, 20.0),
                p(10.0, 14.5),
                p(14.0, 14.5),
                p(14.0, 20.0),
                p(18.5, 20.0),
                p(18.5, 10.0),
            ];
            if icon == Icon::HomeFilled {
                let fill_poly = vec![p(12.0, 4.0), p(20.0, 11.0), p(18.0, 11.0), p(18.0, 20.0), p(6.0, 20.0), p(6.0, 11.0), p(4.0, 11.0)];
                painter.add(egui::Shape::convex_polygon(fill_poly, color, Stroke::NONE));
            } else {
                painter.add(egui::Shape::line(body, stroke));
            }
        }
        Icon::Library | Icon::LibraryFilled => {
            let r = Rect::from_min_max(p(6.5, 3.5), p(20.5, 17.5));
            if icon == Icon::LibraryFilled {
                painter.rect_filled(r, 3.0 * s, color);
            } else {
                painter.rect_stroke(r, 3.0 * s, stroke, egui::StrokeKind::Inside);
            }
            // Back card L-frame
            painter.add(egui::Shape::line(vec![p(3.5, 7.5), p(3.5, 20.5), p(16.5, 20.5)], stroke));
            // Music note accent
            let note_color = if icon == Icon::LibraryFilled {
                Color32::from_rgba_unmultiplied(0, 0, 0, 140)
            } else {
                color
            };
            painter.circle_filled(p(11.8, 13.5), 1.9 * s, note_color);
            painter.line_segment([p(13.6, 13.5), p(13.6, 7.5)], Stroke::new(sw * 0.9, note_color));
            painter.line_segment([p(13.6, 7.5), p(16.6, 7.5)], Stroke::new(sw * 0.9, note_color));
        }
        Icon::Settings | Icon::SettingsFilled => {
            let outer_r = 6.2 * s;
            let inner_r = 2.8 * s;
            for i in 0..8 {
                let ang = (i as f32) * PI / 4.0;
                let a = center + vec2(ang.cos(), ang.sin()) * (outer_r - 0.5 * s);
                let b = center + vec2(ang.cos(), ang.sin()) * (outer_r + 2.6 * s);
                painter.line_segment([a, b], Stroke::new(2.6 * s, color));
            }
            if icon == Icon::SettingsFilled {
                painter.circle_filled(center, outer_r, color);
                painter.circle_stroke(center, inner_r, Stroke::new(2.0 * s, Color32::from_rgba_unmultiplied(0, 0, 0, 130)));
            } else {
                painter.circle_stroke(center, outer_r, stroke);
                painter.circle_stroke(center, inner_r, stroke);
            }
        }
        Icon::Search => {
            painter.circle_stroke(p(10.5, 10.5), 6.0 * s, stroke);
            painter.line_segment([p(15.0, 15.0), p(20.0, 20.0)], Stroke::new(sw * 1.15, color));
        }
        Icon::Close => {
            painter.line_segment([p(6.0, 6.0), p(18.0, 18.0)], stroke);
            painter.line_segment([p(18.0, 6.0), p(6.0, 18.0)], stroke);
        }
        Icon::Heart | Icon::HeartFilled => {
            if icon == Icon::HeartFilled {
                // Seamless Material Design filled heart: two overlapping top lobes + lower body polygon.
                let r = 4.35 * s;
                let left_lobe = p(8.15, 9.2);
                let right_lobe = p(15.85, 9.2);
                painter.circle_filled(left_lobe, r, color);
                painter.circle_filled(right_lobe, r, color);
                let poly = vec![
                    p(4.45, 11.45),
                    p(12.0, 19.6),
                    p(19.55, 11.45),
                    p(12.0, 7.6),
                ];
                painter.add(egui::Shape::convex_polygon(poly, color, Stroke::NONE));
            } else {
                let mut pts = Vec::with_capacity(32);
                for i in 0..=32 {
                    let t = (i as f32 / 32.0) * 2.0 * PI;
                    let x = 16.0 * t.sin().powi(3);
                    let y = -(13.0 * t.cos() - 5.0 * (2.0 * t).cos() - 2.0 * (3.0 * t).cos() - (4.0 * t).cos());
                    pts.push(pos2(center.x + x * 0.47 * s, center.y + y * 0.47 * s - 0.3 * s));
                }
                painter.add(egui::Shape::line(pts, stroke));
            }
        }
        Icon::Download => {
            painter.line_segment([p(12.0, 4.0), p(12.0, 15.0)], stroke);
            painter.add(egui::Shape::line(vec![p(7.5, 10.5), p(12.0, 15.0), p(16.5, 10.5)], stroke));
            painter.line_segment([p(5.0, 19.5), p(19.0, 19.5)], stroke);
        }
        Icon::DownloadDone => {
            painter.add(egui::Shape::line(vec![p(5.5, 11.5), p(10.0, 16.0), p(18.5, 6.5)], stroke));
            painter.line_segment([p(5.0, 20.0), p(19.0, 20.0)], stroke);
        }
        Icon::History => {
            let mut arc_pts = Vec::with_capacity(20);
            let r = 7.8 * s;
            for i in 0..=18 {
                let ang = -0.75 * PI + (i as f32 / 18.0) * (1.65 * PI);
                arc_pts.push(center + vec2(ang.cos(), ang.sin()) * r);
            }
            painter.add(egui::Shape::line(arc_pts, stroke));
            painter.add(egui::Shape::line(vec![p(4.0, 5.5), p(4.5, 9.8), p(8.8, 9.2)], stroke));
            painter.add(egui::Shape::line(vec![p(12.0, 7.8), p(12.0, 12.2), p(15.2, 14.0)], stroke));
        }
        Icon::Hub => {
            painter.circle_filled(p(12.0, 12.0), 2.3 * s, color);
            for (x, y) in [(5.0, 6.5), (19.0, 6.5), (5.5, 18.0), (18.5, 18.0)] {
                painter.line_segment([p(12.0, 12.0), p(x, y)], Stroke::new(1.5 * s, color));
                painter.circle_filled(p(x, y), 2.0 * s, color);
            }
        }
        Icon::Play => {
            painter.add(egui::Shape::convex_polygon(
                vec![p(8.0, 5.5), p(8.0, 18.5), p(19.0, 12.0)],
                color,
                Stroke::NONE,
            ));
        }
        Icon::Pause => {
            painter.rect_filled(Rect::from_min_max(p(6.5, 5.5), p(10.5, 18.5)), 1.5 * s, color);
            painter.rect_filled(Rect::from_min_max(p(13.5, 5.5), p(17.5, 18.5)), 1.5 * s, color);
        }
        Icon::SkipNext => {
            painter.add(egui::Shape::convex_polygon(
                vec![p(5.5, 6.0), p(5.5, 18.0), p(14.5, 12.0)],
                color,
                Stroke::NONE,
            ));
            painter.rect_filled(Rect::from_min_max(p(15.5, 6.0), p(18.2, 18.0)), 1.0 * s, color);
        }
        Icon::ArrowBack => {
            painter.line_segment([p(19.0, 12.0), p(5.5, 12.0)], stroke);
            painter.add(egui::Shape::line(vec![p(11.0, 6.0), p(5.0, 12.0), p(11.0, 18.0)], stroke));
        }
        Icon::Palette => {
            painter.circle_stroke(center, 8.0 * s, stroke);
            for (x, y) in [(9.0, 9.5), (14.5, 8.5), (15.5, 13.5), (8.5, 14.5)] {
                painter.circle_filled(p(x, y), 1.4 * s, color);
            }
        }
        Icon::Lock => {
            let body = Rect::from_min_max(p(5.5, 11.0), p(18.5, 20.0));
            painter.rect_stroke(body, 2.2 * s, stroke, egui::StrokeKind::Inside);
            let mut arch = Vec::with_capacity(12);
            for i in 0..=10 {
                let ang = PI + (i as f32 / 10.0) * PI;
                arch.push(pos2(center.x + ang.cos() * 3.8 * s, p(12.0, 11.0).y + ang.sin() * 4.5 * s));
            }
            painter.add(egui::Shape::line(arch, stroke));
        }
        Icon::Sync => {
            let r = 7.0 * s;
            let mut top_arc = Vec::new();
            let mut bot_arc = Vec::new();
            for i in 0..=10 {
                let a = -PI * 0.85 + (i as f32 / 10.0) * (PI * 0.75);
                top_arc.push(center + vec2(a.cos(), a.sin()) * r);
                bot_arc.push(center + vec2((a + PI).cos(), (a + PI).sin()) * r);
            }
            painter.add(egui::Shape::line(top_arc, stroke));
            painter.add(egui::Shape::line(bot_arc, stroke));
        }
        Icon::FolderOpen => {
            painter.add(egui::Shape::line(
                vec![p(3.5, 18.5), p(3.5, 6.5), p(9.5, 6.5), p(11.5, 9.0), p(20.5, 9.0), p(20.5, 18.5), p(3.5, 18.5)],
                stroke,
            ));
        }
        Icon::Info => {
            painter.circle_stroke(center, 8.2 * s, stroke);
            painter.circle_filled(p(12.0, 8.0), 1.15 * s, color);
            painter.line_segment([p(12.0, 11.2), p(12.0, 16.5)], stroke);
        }
        Icon::Add => {
            painter.line_segment([p(12.0, 5.0), p(12.0, 19.0)], stroke);
            painter.line_segment([p(5.0, 12.0), p(19.0, 12.0)], stroke);
        }
        Icon::Delete => {
            painter.line_segment([p(5.0, 7.0), p(19.0, 7.0)], stroke);
            painter.line_segment([p(9.0, 7.0), p(9.0, 4.5)], stroke);
            painter.line_segment([p(15.0, 7.0), p(15.0, 4.5)], stroke);
            painter.line_segment([p(9.0, 4.5), p(15.0, 4.5)], stroke);
            painter.rect_stroke(Rect::from_min_max(p(6.8, 7.0), p(17.2, 20.0)), 1.5 * s, stroke, egui::StrokeKind::Inside);
        }
        Icon::Tag => {
            painter.line_segment([p(9.5, 4.5), p(7.5, 19.5)], stroke);
            painter.line_segment([p(16.5, 4.5), p(14.5, 19.5)], stroke);
            painter.line_segment([p(4.5, 9.0), p(19.5, 9.0)], stroke);
            painter.line_segment([p(4.0, 15.0), p(19.0, 15.0)], stroke);
        }
        Icon::Sort => {
            painter.line_segment([p(4.0, 7.0), p(20.0, 7.0)], stroke);
            painter.line_segment([p(4.0, 12.0), p(14.5, 12.0)], stroke);
            painter.line_segment([p(4.0, 17.0), p(9.5, 17.0)], stroke);
        }
        Icon::Schedule => {
            painter.circle_stroke(center, 8.2 * s, stroke);
            painter.line_segment([p(12.0, 7.2), p(12.0, 12.2)], stroke);
            painter.line_segment([p(12.0, 12.2), p(15.6, 14.4)], stroke);
        }
        Icon::Waveform => {
            painter.line_segment([p(4.0, 10.5), p(4.0, 13.5)], stroke);
            painter.line_segment([p(8.0, 7.0), p(8.0, 17.0)], stroke);
            painter.line_segment([p(12.0, 4.5), p(12.0, 19.5)], stroke);
            painter.line_segment([p(16.0, 8.0), p(16.0, 16.0)], stroke);
            painter.line_segment([p(20.0, 10.5), p(20.0, 13.5)], stroke);
        }
    }
}
