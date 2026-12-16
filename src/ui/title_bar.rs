//! A single row for the app identity, toolbar and native window actions.
use super::*;
use egui::{CursorIcon, PointerButton, ResizeDirection, Sense, ViewportCommand, pos2};

const HEIGHT: f32 = 62.;
const BUTTON_WIDTH: f32 = 44.;
const EDGE: f32 = 6.;

pub fn viewport(compact: bool) -> egui::ViewportBuilder {
    let minimum = [1050., 700.];
    egui::ViewportBuilder::default()
        .with_decorations(false)
        .with_inner_size(if compact { minimum } else { [1400., 900.] })
        .with_min_inner_size(minimum)
        .with_icon(brand::window_icon())
}

fn maximized(ctx: &egui::Context) -> bool {
    ctx.input(|i| i.viewport().maximized.unwrap_or(false))
}

pub(super) fn show(ctx: &egui::Context, toolbar: impl FnOnce(&mut egui::Ui)) {
    egui::TopBottomPanel::top("brand")
        .exact_height(HEIGHT)
        .frame(egui::Frame::new().fill(PANEL))
        .show(ctx, |ui| {
            let bar = ui.max_rect();
            let controls = bar.right() - 3. * BUTTON_WIDTH - 8.;
            let divider = controls - 8.;
            let row = Rect::from_min_max(
                bar.min + vec2(18., 10.),
                pos2(divider - 16., bar.bottom() - 10.),
            );
            ui.scope_builder(egui::UiBuilder::new().max_rect(row), |ui| {
                ui.horizontal_centered(|ui| {
                    brand::header_mark(ui);
                    ui.add(
                        egui::Label::new(RichText::new(brand::NAME).font(emphasis(22.)))
                            .selectable(false),
                    );
                    ui.add_space(10.);
                    drag_region(
                        ui,
                        Rect::from_min_max(
                            pos2(bar.left(), row.top()),
                            pos2(ui.cursor().left(), row.bottom()),
                        ),
                    );
                    toolbar(ui);
                });
            });
            // The margins stay draggable even when the search box fills the row.
            for (top, bottom) in [(bar.top(), row.top()), (row.bottom(), bar.bottom())] {
                drag_region(
                    ui,
                    Rect::from_min_max(pos2(bar.left(), top), pos2(controls, bottom)),
                );
            }
            ui.painter().vline(
                divider,
                bar.center().y - 13. ..=bar.center().y + 13.,
                Stroke::new(1.0_f32, BORDER),
            );
            window_buttons(ui, bar, controls);
        });
}

/// Reserve the empty part of the toolbar for dragging. Keep buttons and text
/// edits out of the drag regions so text selection can never move the window.
pub(super) fn right_actions(ui: &mut egui::Ui, add: impl FnOnce(&mut egui::Ui)) {
    let mut free = ui.available_rect_before_wrap();
    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
        add(ui);
        free.max.x = ui.cursor().right();
    });
    if free.width() > 0. {
        drag_region(ui, free);
    }
}

pub(super) fn drag_region(ui: &mut egui::Ui, rect: Rect) {
    let id = ui.next_auto_id();
    ui.skip_ahead_auto_ids(1);
    let ctx = ui.ctx();
    let maximized = maximized(ctx);
    let rect = if maximized {
        rect
    } else {
        rect.intersect(ctx.viewport_rect().shrink(EDGE))
    };
    let response = ui.interact(
        rect,
        id,
        Sense::click_and_drag() - Sense::focusable_noninteractive(),
    );
    if response.double_clicked() {
        ctx.send_viewport_cmd(ViewportCommand::Maximized(!maximized));
    } else if response.drag_started_by(PointerButton::Primary) {
        ctx.send_viewport_cmd(ViewportCommand::StartDrag);
    }
    response
        .on_hover_cursor(CursorIcon::Grab)
        .context_menu(|ui| {
            for (label, command) in actions(maximized) {
                if ui.button(label).clicked() {
                    ctx.send_viewport_cmd(command);
                    ui.close();
                }
            }
        });
}

fn actions(maximized: bool) -> [(&'static str, ViewportCommand); 3] {
    [
        ("Minimize", ViewportCommand::Minimized(true)),
        (
            if maximized { "Restore" } else { "Maximize" },
            ViewportCommand::Maximized(!maximized),
        ),
        ("Close", ViewportCommand::Close),
    ]
}

fn window_buttons(ui: &mut egui::Ui, bar: Rect, left: f32) {
    let maximized = maximized(ui.ctx());
    for (i, (label, command)) in actions(maximized).into_iter().enumerate() {
        let x = left + i as f32 * BUTTON_WIDTH;
        let close = command == ViewportCommand::Close;
        let mut hit = Rect::from_min_size(pos2(x, bar.top()), vec2(BUTTON_WIDTH, bar.height()));
        if close {
            hit.max.x = bar.right();
        }
        if !maximized {
            hit = hit.intersect(ui.ctx().viewport_rect().shrink(EDGE));
        }
        let response = ui.interact(hit, ui.id().with(("window", i)), Sense::click());
        response.widget_info(|| {
            egui::WidgetInfo::labeled(egui::WidgetType::Button, ui.is_enabled(), label)
        });
        if response.clicked() {
            ui.ctx().send_viewport_cmd(command.clone());
        }

        let p = ui.painter();
        let center = pos2(x + BUTTON_WIDTH / 2., bar.center().y);
        let active =
            response.hovered() || response.has_focus() || response.is_pointer_button_down_on();
        let ink = if active {
            let fill = match (close, response.is_pointer_button_down_on()) {
                (true, true) => Color32::from_rgb(165, 44, 62),
                (true, false) => Color32::from_rgb(209, 52, 73),
                (false, true) => SELECTED,
                (false, false) => GROUPED,
            };
            let background = Rect::from_center_size(center, vec2(40., 36.));
            p.rect_filled(background, 7, fill);
            if response.has_focus() {
                p.rect_stroke(
                    background,
                    7,
                    Stroke::new(1.0_f32, ACCENT),
                    egui::StrokeKind::Inside,
                );
            }
            if close { Color32::WHITE } else { ACCENT }
        } else {
            MUTED
        };
        let stroke = Stroke::new(1.4_f32, ink);
        let icon = Rect::from_center_size(center, vec2(12., 12.));
        match command {
            ViewportCommand::Minimized(_) => {
                p.hline(icon.x_range(), center.y, stroke);
            }
            ViewportCommand::Maximized(true) => {
                p.rect_stroke(icon, 2, stroke, egui::StrokeKind::Middle);
            }
            ViewportCommand::Maximized(false) => {
                let back = icon.shrink(1.5).translate(vec2(1.5, -1.5));
                let front = icon.shrink(1.5).translate(vec2(-1.5, 1.5));
                p.line(
                    vec![
                        pos2(back.left(), front.top()),
                        back.left_top(),
                        back.right_top(),
                        back.right_bottom(),
                        pos2(front.right(), back.bottom()),
                    ],
                    stroke,
                );
                p.rect_stroke(front, 1, stroke, egui::StrokeKind::Middle);
            }
            _ => {
                p.line_segment([icon.left_top(), icon.right_bottom()], stroke);
                p.line_segment([icon.left_bottom(), icon.right_top()], stroke);
            }
        }
        response.on_hover_text(label);
    }
}

/// Let the OS run the resize loop, including minimum sizes and monitor scaling.
pub(super) fn resize(ctx: &egui::Context) {
    if ctx.input(|i| i.viewport().maximized == Some(true) || i.viewport().fullscreen == Some(true))
    {
        return;
    }
    let rect = ctx.viewport_rect();
    let ui = egui::Ui::new(
        ctx.clone(),
        egui::Id::new("window-edges"),
        egui::UiBuilder::new().max_rect(rect),
    );
    ui.painter().rect_stroke(
        rect,
        0,
        Stroke::new(1.0_f32, BORDER),
        egui::StrokeKind::Inside,
    );

    // Claim the edges as real widgets. Otherwise egui's click tolerance can
    // deliver a resize press to a nearby button, including Close.
    let split = |range: egui::Rangef| {
        [
            egui::Rangef::new(range.min, range.min + EDGE),
            egui::Rangef::new(range.min + EDGE, range.max - EDGE),
            egui::Rangef::new(range.max - EDGE, range.max),
        ]
    };
    let [left, middle, right] = split(rect.x_range());
    let [top, center, bottom] = split(rect.y_range());
    use ResizeDirection::*;
    for (x, y, direction, cursor) in [
        (left, top, NorthWest, CursorIcon::ResizeNwSe),
        (middle, top, North, CursorIcon::ResizeVertical),
        (right, top, NorthEast, CursorIcon::ResizeNeSw),
        (left, center, West, CursorIcon::ResizeHorizontal),
        (right, center, East, CursorIcon::ResizeHorizontal),
        (left, bottom, SouthWest, CursorIcon::ResizeNeSw),
        (middle, bottom, South, CursorIcon::ResizeVertical),
        (right, bottom, SouthEast, CursorIcon::ResizeNwSe),
    ] {
        let edge = Rect::from_x_y_ranges(x, y);
        let grip = ui.interact(
            edge,
            ui.id().with(direction as u8),
            Sense::click_and_drag() - Sense::focusable_noninteractive(),
        );
        if grip.hovered() && ctx.pointer_hover_pos().is_some_and(|p| edge.contains(p)) {
            ctx.set_cursor_icon(cursor);
            if ctx.input(|i| i.pointer.primary_pressed()) {
                ctx.send_viewport_cmd(ViewportCommand::BeginResize(direction));
            }
        }
    }
}
