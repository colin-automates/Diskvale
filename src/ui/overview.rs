//! Drive selection at launch and from the results toolbar. Picking a drive never starts a scan.
use super::*;
use egui::{Align, Layout, StrokeKind, UiBuilder};

impl Canopy {
    pub(super) fn overview(&mut self, ui: &mut egui::Ui) {
        let compact = ui.available_height() < 660.;
        let width = (ui.available_width() - 48.).min(1024.);
        let top = if compact {
            18.
        } else {
            (ui.available_height() * 0.085).min(72.)
        };
        let mut bounds = ui.available_rect_before_wrap();
        bounds.min.x = bounds.center().x - width * 0.5;
        bounds.max.x = bounds.min.x + width;
        bounds.min.y += top;
        let mut body = ui.new_child(UiBuilder::new().max_rect(bounds));
        let ui = &mut body;
        let busy = self.receiver.is_some();
        let height = if compact { 194. } else { 238. };
        let (panel, _) = ui.allocate_exact_size(vec2(width, height), Sense::hover());
        illustration(ui.painter(), panel);
        let content = Rect::from_min_size(
            panel.left_center() + vec2(38., -68.),
            vec2(width * 0.55, 145.),
        );
        let mut intro = ui.new_child(UiBuilder::new().max_rect(content));
        let loading = self.progress.phase.load(Ordering::Relaxed) == 3;
        let title = if !busy {
            "Explore your storage".to_owned()
        } else if loading {
            "Opening saved scan…".into()
        } else {
            format!("Scanning {}", self.path)
        };
        intro.add(egui::Label::new(RichText::new(title).font(emphasis(35.))).truncate());
        intro.label(
            RichText::new(if !busy {
                "See which files and folders take up the most space."
            } else if loading {
                "Checking the snapshot before displaying its contents."
            } else {
                "Building your disk map. You can stop the scan at any time."
            })
            .size(16.)
            .color(Color32::from_rgb(185, 201, 218)),
        );
        intro.add_space(16.);
        intro.horizontal(|ui| {
            ui.spacing_mut().button_padding = vec2(17., 10.);
            ui.spacing_mut().item_spacing.x = 10.;
            if busy {
                self.cancel_button(ui);
                if let Some(fraction) = self.scan_fraction() {
                    ui.add(
                        egui::ProgressBar::new(fraction)
                            .desired_width(250.)
                            .desired_height(8.)
                            .fill(ACCENT),
                    );
                    ui.label(format!("{:.0}%", fraction * 100.));
                } else {
                    ui.spinner();
                }
            } else {
                // A snapshot may have come from a disconnected drive. Never
                // substitute a different live drive for its captured root.
                #[cfg(windows)]
                let connected = self.mft_file.is_some()
                    || self.drives.iter().any(|d| {
                        self.path
                            .eq_ignore_ascii_case(&d.root.display().to_string())
                            && scanner::DriveScanMethod::for_filesystem(&d.filesystem).is_some()
                    });
                #[cfg(not(windows))]
                let connected = false;
                let scan_label = if connected && self.path.len() <= 5 {
                    format!("Scan {}", self.path)
                } else {
                    "Scan drive".to_owned()
                };
                let scan_button = ui
                    .add_enabled_ui(connected, |ui| action(ui, Icon::Scan, &scan_label, Primary))
                    .inner;
                if scan_button
                    .on_disabled_hover_text("Select a connected NTFS, exFAT or FAT32 drive.")
                    .on_hover_text(format!("Scan the selected drive ({})", self.path))
                    .clicked()
                {
                    self.start_scan(ui.ctx().clone());
                }
                if action(ui, Icon::Folder, "Open saved scan…", Standard).clicked() {
                    self.open_snapshot(ui.ctx());
                }
            }
        });
        ui.add_space(if compact { 16. } else { 28. });
        #[cfg(windows)]
        self.connected_drives(ui);
        if !self.elevated && !busy {
            ui.horizontal(|ui| {
                ui.label(
                    RichText::new("Live scans require administrator access.")
                        .size(13.)
                        .color(MUTED),
                );
                if ui.button("Relaunch as admin").clicked() {
                    self.relaunch_as_admin();
                }
            });
        }
    }

    #[cfg(windows)]
    fn connected_drives(&mut self, ui: &mut egui::Ui) {
        let ctx = ui.ctx().clone();
        let busy = self.receiver.is_some();
        let finding = self.drive_receiver.is_some();
        ui.horizontal(|ui| {
            let slot = egui::Id::new("choose-drive-arrow");
            let heading = egui::Button::new((
                RichText::new("Choose drive").font(emphasis(20.)),
                egui::Atom::custom(slot, vec2(16., 16.)),
            ))
            .frame(false)
            .atom_ui(ui);
            if let Some(rect) = heading.rect(slot) {
                Icon::Down.draw(ui.painter(), rect, MUTED);
            }
            let response = heading
                .response
                .on_hover_cursor(egui::CursorIcon::PointingHand);
            egui::Popup::menu(&response).show(|ui| self.drive_choices(ui, &ctx));
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                ui.add_enabled_ui(!finding, |ui| {
                    if action(ui, Icon::Refresh, "Refresh drives", Quiet).clicked() {
                        self.refresh_drives(ctx);
                    }
                });
                if finding {
                    ui.spinner();
                }
            });
        });
        ui.add_space(10.);
        if self.drives.is_empty() {
            ui.label(
                RichText::new(if finding {
                    "Finding connected drives…"
                } else {
                    "No drives found. Connect or unlock a drive, then refresh."
                })
                .color(MUTED),
            );
            return;
        }
        let available = ui.available_height() - if self.elevated { 0. } else { 42. };
        egui::ScrollArea::vertical()
            .id_salt("connected-drives")
            .max_height(available.max(64.))
            .show(ui, |ui| {
                ui.spacing_mut().item_spacing.y = 8.;
                for drive in &self.drives {
                    let path = drive.root.display().to_string();
                    let supported =
                        scanner::DriveScanMethod::for_filesystem(&drive.filesystem).is_some();
                    let selected = self.path.eq_ignore_ascii_case(&path);
                    let (rect, response) = ui.allocate_exact_size(
                        vec2(
                            ui.available_width(),
                            if available < 312. { 62. } else { 68. },
                        ),
                        if supported && !busy {
                            Sense::click()
                        } else {
                            Sense::hover()
                        },
                    );
                    let p = ui.painter();
                    let (bg, edge, ink) = if selected {
                        (Color32::from_rgb(22, 46, 52), ACCENT, ACCENT)
                    } else if (response.hovered() || response.has_focus()) && supported && !busy {
                        (RAISED, MUTED, TEXT)
                    } else {
                        (PANEL, BORDER, MUTED)
                    };
                    p.rect(rect, 10, bg, Stroke::new(1.0_f32, edge), StrokeKind::Inside);
                    let at = |x, y| rect.left_center() + vec2(x, y);
                    p.rect_filled(
                        Rect::from_center_size(at(37., 0.), vec2(38., 38.)),
                        9,
                        if selected { SELECTED } else { RAISED },
                    );
                    Icon::Drive.draw(p, Rect::from_center_size(at(37., 0.), vec2(22., 22.)), ink);
                    let name = if drive.label.is_empty() {
                        "Local Disk"
                    } else {
                        &drive.label
                    };
                    let title = format!("{} ({})", name, path.trim_end_matches('\\'));
                    let mut job = egui::text::LayoutJob::simple(
                        title.clone(),
                        emphasis(16.),
                        if supported { TEXT } else { MUTED },
                        rect.width() * 0.31 - 90.,
                    );
                    job.wrap.max_rows = 1;
                    let mut title_galley = p.layout_job(job);
                    if title_galley.elided {
                        // Keep the drive letter visible for long or identical labels.
                        let mut job = egui::text::LayoutJob::simple(
                            format!("{}  {name}", path.trim_end_matches('\\')),
                            emphasis(16.),
                            if supported { TEXT } else { MUTED },
                            rect.width() * 0.31 - 90.,
                        );
                        job.wrap.max_rows = 1;
                        title_galley = p.layout_job(job);
                    }
                    p.galley(at(72., -22.), title_galley, TEXT);
                    p.text(
                        at(72., 11.),
                        Align2::LEFT_CENTER,
                        &drive.filesystem,
                        FontId::proportional(13.),
                        MUTED,
                    );
                    let used =
                        drive.total.saturating_sub(drive.free) as f32 / drive.total.max(1) as f32;
                    let tint = if used > 0.9 {
                        AMBER
                    } else if selected {
                        ACCENT
                    } else {
                        Color32::from_rgb(103, 161, 219)
                    };
                    let start = rect.width() * 0.31;
                    let bar =
                        Rect::from_min_size(at(start, -4.), vec2(rect.width() - start - 370., 8.));
                    widgets::meter(p, bar, used, tint);
                    p.text(
                        bar.right_center() + vec2(14., 0.),
                        Align2::LEFT_CENTER,
                        format!("{:.1}% used", used * 100.),
                        FontId::proportional(14.),
                        if used > 0.9 { tint } else { TEXT },
                    );
                    let detail = if supported {
                        format!(
                            "{} free of {}",
                            self.size(drive.free),
                            self.size(drive.total)
                        )
                    } else {
                        "Unsupported filesystem".into()
                    };
                    p.text(
                        rect.right_center() - vec2(64., 0.),
                        Align2::RIGHT_CENTER,
                        &detail,
                        FontId::proportional(14.),
                        MUTED,
                    );
                    let c = rect.right_center() - vec2(31., 0.);
                    if selected {
                        p.circle_filled(c, 10., ACCENT);
                        Icon::Check.draw(p, Rect::from_center_size(c, vec2(14., 14.)), BG);
                    } else if supported {
                        p.circle_stroke(
                            c,
                            9.,
                            Stroke::new(1.5_f32, if response.hovered() { ACCENT } else { BORDER }),
                        );
                    }
                    response.widget_info(|| {
                        egui::WidgetInfo::selected(
                            egui::WidgetType::RadioButton,
                            supported && !busy,
                            selected,
                            format!("{title} {} {detail}", drive.filesystem),
                        )
                    });
                    if supported && !busy {
                        if response
                            .on_hover_cursor(egui::CursorIcon::PointingHand)
                            .on_hover_text(title)
                            .clicked()
                        {
                            self.path = path;
                            self.scan_error = None;
                        }
                    } else if !supported {
                        response.on_hover_text("Choose an NTFS, exFAT or FAT32 drive.");
                    }
                }
            });
    }
}

/// The top plane echoes the map palette. The drawing is entirely in egui
/// points so Windows scaling also scales the illustration and its line work.
fn illustration(p: &egui::Painter, rect: Rect) {
    let backdrop = Color32::from_rgb(22, 34, 48);
    p.rect_filled(rect, 16, backdrop);
    p.rect_stroke(rect, 16, Stroke::new(1.0_f32, BORDER), StrokeKind::Inside);
    let painter = p.with_clip_rect(p.clip_rect().intersect(rect.shrink(5.)));
    let p = &painter;
    let unit = rect.height() / 240.;
    let origin = rect.right_center() - vec2(rect.width() * 0.218, 14. * unit);
    let iso = |x: f32, y: f32, z: f32| origin + vec2((x - y) * 1.33, (x + y) * 0.65 - z) * unit;
    let mut mesh = egui::Mesh::default();
    // Smooth falloff on the grid, including the ends behind the heading.
    for i in -9..=9 {
        let a = i as f32 * 23.;
        for axis in [false, true] {
            let start = mesh.vertices.len() as u32;
            for j in -9..=9 {
                let b = j as f32 * 23.;
                let c = if axis { iso(a, b, 0.) } else { iso(b, a, 0.) };
                let t = (1. - (a * a + b * b) / 36000.).max(0.);
                for sign in [-0.5, 0.5] {
                    mesh.colored_vertex(
                        c + vec2(0., sign),
                        Color32::from_rgba_unmultiplied(117, 207, 225, (42. * t) as u8),
                    );
                }
                if j > -9 {
                    let k = start + ((j + 8) * 2) as u32;
                    mesh.add_triangle(k, k + 1, k + 2);
                    mesh.add_triangle(k + 1, k + 2, k + 3);
                }
            }
        }
    }
    p.add(egui::Shape::mesh(mesh));
    for (i, j) in [
        (-4., 1.),
        (-2., 4.),
        (2., 5.),
        (6., 1.),
        (3., -2.),
        (1., -5.),
        (-1., -6.),
    ] {
        let c = iso(i * 23., j * 23., 0.);
        p.circle_filled(
            c,
            4. * unit,
            Color32::from_rgba_unmultiplied(97, 223, 210, 30),
        );
        p.circle_filled(c, 1.8 * unit, Color32::from_rgb(97, 184, 193));
    }
    let quad = |points: [_; 4], color, edge| {
        p.add(egui::Shape::convex_polygon(points.into(), color, edge));
    };
    let slab = |x: f32, y: f32, w: f32, h: f32, z: f32, depth: f32, fill: Color32| {
        let a = iso(x, y, z);
        let b = iso(x + w, y, z);
        let c = iso(x + w, y + h, z);
        let d = iso(x, y + h, z);
        let down = vec2(0., depth * unit);
        let bevel = Stroke::new(0.8_f32, Color32::from_white_alpha(38));
        quad([d, c, c + down, d + down], tone(fill, 0.75), bevel);
        quad([c, b, b + down, c + down], tone(fill, 0.51), bevel);
        quad([a, b, c, d], fill, bevel);
    };
    slab(
        -56.,
        -56.,
        112.,
        112.,
        -24.,
        12.,
        Color32::from_rgb(45, 68, 92),
    );
    slab(
        -54.,
        -54.,
        108.,
        108.,
        -18.,
        6.,
        Color32::from_rgb(31, 134, 157),
    );
    slab(
        -56.,
        -56.,
        112.,
        112.,
        -6.,
        13.,
        Color32::from_rgb(67, 98, 124),
    );
    slab(
        -52.,
        -52.,
        104.,
        104.,
        -4.,
        2.,
        Color32::from_rgb(19, 38, 62),
    );
    for i in 0..3 {
        p.circle_filled(iso(-45. + i as f32 * 5., 56., -12.), 1.8 * unit, ACCENT);
    }
    for i in 0..9 {
        let y = -40. + i as f32 * 4.;
        p.line_segment(
            [iso(56., y, -10.), iso(56., y, -15.)],
            Stroke::new(1.8 * unit, BG),
        );
    }
    use Category::*;
    for (x, y, w, h, z, category) in [
        (-49., -49., 55., 42., 22., Media),
        (9., -49., 40., 25., 13., Data),
        (9., -21., 40., 14., 13., Applications),
        (-49., -4., 30., 53., 11., Documents),
        (-16., -4., 22., 26., 16., Archives),
        (-16., 25., 22., 24., 9., Code),
        (9., -4., 40., 31., 21., Data),
        (9., 30., 23., 19., 12., Media),
        (35., 30., 14., 19., 9., System),
    ] {
        slab(x, y, w, h, z, z + 3., category_color(category));
    }
}
