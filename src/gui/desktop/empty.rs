use super::*;
use egui::{Shape, Stroke};

impl ReaderApp {
    pub(in crate::gui) fn empty_state(
        &self,
        ui: &mut Ui,
        p: &Palette,
        icon: Icon,
        title: &str,
        subtitle: &str,
    ) {
        if !p.desktop {
            ui_theme::empty_state(ui, p, icon, title, subtitle);
            return;
        }
        let elapsed = (ui.input(|i| i.time)
            - self.desktop.changed_at.max(self.desktop.pane_changed_at))
            as f32;
        let t = if self.settings.reduce_motion {
            1.
        } else {
            (elapsed / 0.95).clamp(0., 1.)
        };
        if t < 1. {
            ui.ctx().request_repaint()
        }
        let height = ui.available_height().min(ui.clip_rect().height());
        let scale = ((height - 120.) / 160.).clamp(0.5, 1.);
        ui.vertical_centered(|ui| {
            ui.add_space(((height - 160. * scale - 105.) * 0.39).max(0.));
            let (rect, _) = ui.allocate_exact_size(vec2(250., 160.) * scale, Sense::hover());
            companion(ui, p, rect, icon, t);
            if self.busy() && !self.settings.reduce_motion {
                turn_page(
                    ui,
                    rect.center() + vec2(0., 26.) * scale,
                    53. * scale,
                    13. * scale,
                );
            }
            ui.add_space(15.);
            ui.label(
                RichText::new(title)
                    .font(font_bold(20.))
                    .color(p.on_surface),
            );
            if !subtitle.is_empty() {
                ui.add_space(5.);
                text(ui, subtitle, 14., p.on_surface_variant);
            }
        });
    }
}

// Draw at display resolution using the active accent. The book stays on the desk
// while the reader peeks up, blinks once, and settles.
fn companion(ui: &Ui, p: &Palette, rect: Rect, icon: Icon, t: f32) {
    let pen = ui.painter();
    let s = rect.width() / 250.;
    let pt = |x, y| rect.center() + vec2(x, y) * s;
    let ink = Color32::from_rgb(40, 36, 61);
    let paper = Color32::from_rgb(249, 246, 255);
    let accent = if p.is_dark {
        p.primary
    } else {
        Palette::mix(p.primary, paper, 0.34)
    };
    let shade = Palette::mix(accent, ink, 0.32);
    let fur = Palette::mix(paper, accent, 0.15);
    let edge = Stroke::new(2.3 * s, ink);
    let line = |x, y, u, v, c, w| {
        pen.line_segment([pt(x, y), pt(u, v)], Stroke::new(w * s, c));
    };
    let poly = |points: &[(f32, f32)], fill, stroke| {
        pen.add(Shape::convex_polygon(
            points.iter().map(|&(x, y)| pt(x, y)).collect(),
            fill,
            stroke,
        ));
    };
    let oval = |x, y, w, h, c| {
        pen.add(Shape::ellipse_filled(pt(x, y), vec2(w, h) * s, c));
    };
    let lift = 14. * (1. - (t * 2.7).min(1.)).powi(3);
    oval(0., 62., 98., 6., Palette::mix(p.surface, p.primary, 0.13));
    for (x, y, size) in [
        (-81., -36., 9.),
        (78., -52., 6.),
        (90., -25., 11.),
        (-100., -8., 4.),
    ] {
        let radius = size * (1. + 0.24 * (t * std::f32::consts::TAU).sin());
        for sign in [-1., 1.] {
            poly(
                &[
                    (x, y + sign * radius),
                    (x - 2., y + sign * 1.7),
                    (x + 2., y + sign * 1.7),
                ],
                accent,
                Stroke::NONE,
            );
            poly(
                &[
                    (x + sign * radius, y),
                    (x + sign * 1.7, y - 2.),
                    (x + sign * 1.7, y + 2.),
                ],
                accent,
                Stroke::NONE,
            );
        }
        oval(x, y, 2.7, 2.7, accent);
    }
    let y = lift - 9.;
    // Ears, cheeks, ink markings and whiskers.
    for d in [-1., 1.] {
        poly(
            &[(d * 49., y - 5.), (d * 44., y - 53.), (d * 12., y - 26.)],
            fur,
            edge,
        );
        poly(
            &[(d * 43., y - 20.), (d * 41., y - 43.), (d * 24., y - 28.)],
            accent,
            Stroke::NONE,
        );
    }
    oval(0., y, 53., 36., ink);
    oval(0., y, 50.6, 33.7, fur);
    for d in [-1., 1.] {
        poly(
            &[(d * 46., y - 13.), (d * 43., y - 29.), (d * 20., y - 23.)],
            fur,
            Stroke::NONE,
        );
        for i in [0., 1.] {
            line(
                d * 42.,
                y + 3. + i * 5.,
                d * 64.,
                y + i * 12.,
                if p.is_dark { paper } else { ink },
                1.6,
            );
        }
        oval(d * 31., y + 5., 6.5, 3.2, Color32::from_rgb(246, 162, 178));
        let blink = ((t - 0.57).abs() * 13.).min(1.);
        let eye = d * 20.;
        oval(eye, y - 3., 4.6, 1. + 6. * blink, ink);
        oval(eye + 1., y - 5., 1.5 * blink, 1.7 * blink, paper);
        line(0., y + 4., d * 3.5, y + 7., ink, 1.8);
        line(d * 3.5, y + 7., d * 7., y + 5., ink, 1.8);
        poly(
            &[(d * 1., y - 32.), (d * 12., y - 31.), (d * 7., y - 21.)],
            shade,
            Stroke::NONE,
        );
    }
    oval(0., y + 3., 2.8, 1.8, ink);
    for d in [-1., 1.] {
        poly(
            &[(0., 24.), (d * 55., 11.), (d * 56., 50.), (0., 62.)],
            paper,
            edge,
        );
        poly(
            &[(0., 28.), (d * 61., 15.), (d * 60., 54.), (0., 65.)],
            if d < 0. { shade } else { accent },
            edge,
        );
        oval(d * 58., 37., 10., 9., ink);
        oval(d * 58., 37., 8., 7., fur);
        line(d * 56., 38., d * 56., 42., shade, 1.2);
    }
    poly(
        &[
            (-17., 25.),
            (-10., 23.),
            (-10., 43.),
            (-13.5, 40.),
            (-17., 44.),
        ],
        paper,
        Stroke::NONE,
    );
    paint_icon(
        pen,
        Rect::from_center_size(pt(30., 40.), vec2(24., 24.) * s),
        icon,
        ink,
        1.9 * s,
    );
}

// The moving sheet pivots at the book spine. Keep the cover and paws stationary.
pub(super) fn turn_page(ui: &Ui, spine: egui::Pos2, width: f32, rise: f32) {
    let phase = (ui.input(|i| i.time) % 1.05) as f32 / 0.84;
    ui.ctx()
        .request_repaint_after(std::time::Duration::from_millis(33));
    if phase >= 1. {
        return;
    }
    let angle = phase * std::f32::consts::PI;
    let lift = angle.sin();
    let side = angle.cos();
    let tip = spine + vec2(width * side, -rise - width * 0.30 * lift);
    let bend = vec2(-width * 0.14 * lift, -width * 0.09);
    let edge = Stroke::new((width * 0.045).max(1.), Color32::from_rgb(35, 31, 66));
    let shade = Palette::mix(
        Color32::from_rgb(255, 248, 225),
        Color32::from_rgb(180, 183, 228),
        0.5 * (1. - side),
    );
    let mid = spine.lerp(tip, 0.5) + bend;
    let peak = tip + vec2(-width * 0.18 * lift, -width * 0.31 * lift);
    let spine_top = spine - vec2(0., width * 0.16 * lift);
    let back = spine_top.lerp(peak, 0.5) + bend;
    let pen = ui.painter();
    for corners in [[spine, mid, back, spine_top], [mid, tip, peak, back]] {
        pen.add(Shape::convex_polygon(corners.to_vec(), shade, Stroke::NONE));
    }
    pen.add(Shape::line(
        vec![spine, mid, tip, peak, back, spine_top, spine],
        edge,
    ));
}
