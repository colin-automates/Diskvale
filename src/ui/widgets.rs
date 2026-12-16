//! Small, scale-independent controls shared by the overview and results.
use super::*;
use egui::{Align2, Painter, Pos2, Sense, StrokeKind};

/// Use the installed Windows UI faces when present. Keep egui's full fallback
/// chain for missing fonts and for characters the system faces don't provide.
pub(super) fn set_fonts(ctx: &egui::Context) {
    let mut fonts = egui::FontDefinitions::default();
    let regular = egui::FontFamily::Proportional;
    let bold = emphasis(14.0).family;
    fonts
        .families
        .insert(bold.clone(), fonts.families[&regular].clone());
    #[cfg(windows)]
    if let Some(root) = std::env::var_os("SystemRoot") {
        let dir = PathBuf::from(root).join("Fonts");
        for (file, family) in [("segoeui.ttf", regular), ("seguisb.ttf", bold)] {
            if let Ok(bytes) = std::fs::read(dir.join(file)) {
                fonts
                    .font_data
                    .insert(file.into(), Arc::new(egui::FontData::from_owned(bytes)));
                fonts
                    .families
                    .get_mut(&family)
                    .unwrap()
                    .insert(0, file.into());
            }
        }
    }
    ctx.set_fonts(fonts);
}

pub(super) fn emphasis(size: f32) -> FontId {
    FontId::new(size, egui::FontFamily::Name("Semibold".into()))
}

#[derive(Clone, Copy)]
pub(super) enum Icon {
    Drive,
    Scan,
    Refresh,
    Folder,
    File,
    Search,
    Map,
    Files,
    Types,
    Sliders,
    Copy,
    Up,
    Back,
    Down,
    Shield,
    Check,
    Help,
}

impl Icon {
    // Draw on a 20-point grid. Using paths avoids relying on a particular
    // version of the Windows symbol font for toolbar and navigation glyphs.
    pub(super) fn draw(self, painter: &Painter, rect: Rect, ink: Color32) {
        let scale = rect.width().min(rect.height()) / 20.0;
        let p = |x: f32, y: f32| rect.center() + vec2(x - 10., y - 10.) * scale;
        let pen = Stroke::new((1.65 * scale).max(1.), ink);
        let line = |pts: &[(f32, f32)]| {
            painter.add(egui::Shape::line(
                pts.iter().map(|&(x, y)| p(x, y)).collect(),
                pen,
            ));
        };
        let outline = |x, y, w, h| {
            painter.rect_stroke(
                Rect::from_min_size(p(x, y), vec2(w, h) * scale),
                1.5 * scale,
                pen,
                StrokeKind::Middle,
            );
        };
        let dot = |x, y| {
            painter.circle_filled(p(x, y), 1.1 * scale, ink);
        };
        match self {
            Self::Drive => {
                line(&[(1.5, 11.), (4.5, 4.), (15.5, 4.), (18.5, 11.)]);
                outline(1.5, 10., 17., 6.5);
                dot(5., 13.2);
                dot(8.5, 13.2);
            }
            Self::Scan => {
                for (x, y, dx, dy) in [
                    (2., 2., 4., 4.),
                    (18., 2., -4., 4.),
                    (18., 18., -4., -4.),
                    (2., 18., 4., -4.),
                ] {
                    line(&[(x + dx, y), (x, y), (x, y + dy)]);
                }
                line(&[(2., 10.), (18., 10.)]);
            }
            Self::Refresh => {
                let points = (0..=24)
                    .map(|i| {
                        let a = (i as f32 * 13. - 10.).to_radians();
                        p(10. + 7.2 * a.cos(), 10. + 7.2 * a.sin())
                    })
                    .collect();
                painter.add(egui::Shape::line(points, pen));
                line(&[(10.8, 4.7), (15.5, 4.7), (15.5, 0.5)]);
            }
            Self::Folder => {
                painter.rect_filled(
                    Rect::from_min_max(p(1., 3.), p(9., 9.)),
                    2. * scale,
                    ink.gamma_multiply(0.84),
                );
                painter.rect_filled(
                    Rect::from_min_max(p(1., 5.), p(19., 17.)),
                    2. * scale,
                    ink.gamma_multiply(0.84),
                );
                painter.rect_filled(Rect::from_min_max(p(1., 7.5), p(19., 17.)), 2. * scale, ink);
            }
            Self::File => {
                line(&[
                    (4., 1.5),
                    (12., 1.5),
                    (16.5, 6.),
                    (16.5, 18.5),
                    (4., 18.5),
                    (4., 1.5),
                ]);
                line(&[(11., 2.), (11., 7.), (16., 7.)]);
                line(&[(7., 11.), (13., 11.)]);
                line(&[(7., 14.), (11., 14.)]);
            }
            Self::Search => {
                painter.circle_stroke(p(8.5, 8.5), 6. * scale, pen);
                line(&[(13., 13.), (18., 18.)]);
            }
            Self::Map => {
                outline(2., 2., 16., 16.);
                line(&[(9., 2.), (9., 18.)]);
                line(&[(9., 9.), (18., 9.)]);
            }
            Self::Files => {
                for y in [4., 10., 16.] {
                    dot(3., y);
                    line(&[(7., y), (18., y)]);
                }
            }
            Self::Types => {
                let mut points: Vec<Pos2> = (0..=24)
                    .map(|i| {
                        let a = (i as f32 * 11.25).to_radians();
                        p(9. + 7.5 * a.cos(), 11. + 7.5 * a.sin())
                    })
                    .collect();
                points.extend([p(9., 11.), p(16.5, 11.)]);
                painter.add(egui::Shape::line(points, pen));
                line(&[
                    (12., 1.5),
                    (12., 8.),
                    (18.5, 8.),
                    (18., 5.),
                    (15., 2.),
                    (12., 1.5),
                ]);
            }
            Self::Sliders => {
                for (x, y) in [(7., 5.5), (13., 14.5)] {
                    line(&[(1.5, y), (x - 2.5, y)]);
                    line(&[(x + 2.5, y), (18.5, y)]);
                    painter.circle_stroke(p(x, y), 2.5 * scale, pen);
                }
            }
            Self::Copy => {
                outline(7., 7., 11., 11.);
                line(&[(4., 13.), (2., 13.), (2., 2.), (13., 2.), (13., 4.)]);
            }
            Self::Up => {
                line(&[(4., 9.), (10., 3.), (16., 9.)]);
                line(&[(10., 3.), (10., 17.)]);
            }
            Self::Back => {
                line(&[(9., 4.), (3., 10.), (9., 16.)]);
                line(&[(3., 10.), (17., 10.)]);
            }
            Self::Down => line(&[(4., 7.), (10., 13.), (16., 7.)]),
            Self::Shield => {
                line(&[
                    (10., 1.5),
                    (17., 4.),
                    (17., 10.),
                    (15., 14.),
                    (10., 18.5),
                    (5., 14.),
                    (3., 10.),
                    (3., 4.),
                    (10., 1.5),
                ]);
                line(&[(7., 9.5), (9., 11.5), (13., 7.5)]);
            }
            Self::Check => line(&[(3., 10.), (8., 15.), (17., 5.)]),
            Self::Help => {
                painter.circle_stroke(p(10., 10.), 8.25 * scale, pen);
                line(&[
                    (7.5, 7.5),
                    (8., 6.),
                    (10., 5.),
                    (12., 5.5),
                    (12.8, 7.5),
                    (12., 9.),
                    (10., 10.),
                    (10., 11.),
                ]);
                dot(10., 14.);
            }
        }
    }

    pub(super) fn show(self, ui: &mut egui::Ui, size: f32, ink: Color32) {
        let (rect, _) = ui.allocate_exact_size(vec2(size, size), Sense::hover());
        self.draw(ui.painter(), rect, ink);
    }
}

#[derive(Clone, Copy)]
pub(super) enum ButtonStyle {
    Primary,
    Standard,
    Quiet,
    Tab(bool),
}

/// The icon occupies a real atom in the button so focus, hover, accessibility
/// and hit testing all use the same bounds as the text.
pub(super) fn action(
    ui: &mut egui::Ui,
    icon: Icon,
    label: &str,
    style: ButtonStyle,
) -> egui::Response {
    let slot = egui::Id::new("action-icon");
    let (ink, size, width, height) = match style {
        ButtonStyle::Primary => (BG, 14., 106., 36.),
        ButtonStyle::Standard => (TEXT, 13.5, 0., 32.),
        ButtonStyle::Quiet => (MUTED, 13., 0., 28.),
        ButtonStyle::Tab(active) => (
            if active { ACCENT } else { MUTED },
            13.5,
            if ui.spacing().button_padding.x < 6. {
                62.
            } else {
                79.
            },
            30.,
        ),
    };
    let glyph = egui::Atom::custom(slot, vec2(16., 16.));
    let caption = RichText::new(label).font(emphasis(size)).color(ink);
    let button = egui::Button::new((glyph, caption))
        .min_size(vec2(width, height))
        .wrap_mode(egui::TextWrapMode::Extend);
    let layout = match style {
        ButtonStyle::Tab(on) => button
            .selected(on)
            .frame_when_inactive(on)
            .stroke(Stroke::NONE)
            .atom_ui(ui),
        ButtonStyle::Quiet => button.frame_when_inactive(false).atom_ui(ui),
        ButtonStyle::Standard => button.atom_ui(ui),
        ButtonStyle::Primary => {
            ui.scope(|ui| {
                let widgets = &mut ui.visuals_mut().widgets;
                widgets.inactive.weak_bg_fill = ACCENT;
                widgets.hovered.weak_bg_fill = Color32::from_rgb(151, 244, 219);
                widgets.active.weak_bg_fill = Color32::from_rgb(82, 198, 175);
                button.stroke(Stroke::NONE).corner_radius(8).atom_ui(ui)
            })
            .inner
        }
    };
    if let Some(rect) = layout.rect(slot) {
        icon.draw(ui.painter(), rect, ink);
    }
    layout
        .response
        .on_hover_cursor(egui::CursorIcon::PointingHand)
}

pub(super) fn meter(painter: &Painter, track: Rect, fraction: f32, color: Color32) {
    painter.rect_filled(track, track.height() * 0.5, BORDER);
    if fraction > 0.0 {
        let filled = Rect::from_min_size(
            track.min,
            vec2(track.width() * fraction.min(1.0), track.height()),
        );
        painter.rect_filled(filled, track.height() * 0.5, color);
    }
}

pub(super) fn share_cell(ui: &mut egui::Ui, fraction: f32, color: Color32) {
    let (rect, _) = ui.allocate_exact_size(vec2(ui.available_width(), 20.), Sense::hover());
    let bar_width = rect.width() - 53.;
    if bar_width > 16. {
        let bar = Rect::from_min_size(rect.left_center() - vec2(0., 3.), vec2(bar_width, 6.));
        meter(ui.painter(), bar, fraction, color);
    }
    ui.painter().text(
        rect.right_center(),
        Align2::RIGHT_CENTER,
        format!("{:.1}%", fraction * 100.),
        FontId::proportional(13.),
        TEXT,
    );
}
