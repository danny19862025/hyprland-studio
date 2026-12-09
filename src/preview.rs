use gtk::{gdk::prelude::GdkCairoContextExt, gdk_pixbuf, prelude::*};
use std::{cell::RefCell, path::Path, rc::Rc};

fn parse_hex(hex: &str) -> (f64, f64, f64) {
    let h = hex.trim_start_matches('#');
    if h.len() != 6 {
        return (0.1, 0.14, 0.25);
    }
    let r = u8::from_str_radix(&h[0..2], 16).unwrap_or(20) as f64 / 255.0;
    let g = u8::from_str_radix(&h[2..4], 16).unwrap_or(28) as f64 / 255.0;
    let b = u8::from_str_radix(&h[4..6], 16).unwrap_or(48) as f64 / 255.0;
    (r, g, b)
}

fn rounded_rect(cr: &gtk::cairo::Context, x: f64, y: f64, w: f64, h: f64, r: f64) {
    let r = r.min(w / 2.0).min(h / 2.0).max(0.0);
    let pi = std::f64::consts::PI;
    cr.new_sub_path();
    cr.arc(x + w - r, y + r, r, -pi / 2.0, 0.0);
    cr.arc(x + w - r, y + h - r, r, 0.0, pi / 2.0);
    cr.arc(x + r, y + h - r, r, pi / 2.0, pi);
    cr.arc(x + r, y + r, r, pi, 3.0 * pi / 2.0);
    cr.close_path();
}

fn draw_desktop_mockup(
    cr: &gtk::cairo::Context,
    w: f64,
    h: f64,
    colors: &[(f64, f64, f64); 4],
    bar_style: &str,
    rounding: f64,
) {
    let (bg_r, bg_g, bg_b) = colors[0];
    let (sf_r, sf_g, sf_b) = colors[1];
    let (a1_r, a1_g, a1_b) = colors[2];
    let (a2_r, a2_g, a2_b) = colors[3];

    // Wallpaper gradient base
    let bg_grad = gtk::cairo::LinearGradient::new(0.0, 0.0, w, h);
    bg_grad.add_color_stop_rgb(0.0, bg_r, bg_g, bg_b);
    bg_grad.add_color_stop_rgb(1.0, sf_r * 0.9, sf_g * 0.9, sf_b * 1.05);
    let _ = cr.set_source(&bg_grad);
    cr.paint().ok();

    // Aurora wallpaper glow orbs
    let orb1 =
        gtk::cairo::RadialGradient::new(w * 0.25, h * 0.28, 2.0, w * 0.25, h * 0.28, w * 0.45);
    orb1.add_color_stop_rgba(0.0, a1_r, a1_g, a1_b, 0.26);
    orb1.add_color_stop_rgba(1.0, a1_r, a1_g, a1_b, 0.0);
    let _ = cr.set_source(&orb1);
    cr.paint().ok();

    let orb2 =
        gtk::cairo::RadialGradient::new(w * 0.80, h * 0.78, 2.0, w * 0.80, h * 0.78, w * 0.42);
    orb2.add_color_stop_rgba(0.0, a2_r, a2_g, a2_b, 0.24);
    orb2.add_color_stop_rgba(1.0, a2_r, a2_g, a2_b, 0.0);
    let _ = cr.set_source(&orb2);
    cr.paint().ok();

    // Bar layout
    let mut content_x = 10.0;
    let mut content_y = 26.0;
    let mut content_w = w - 20.0;
    let mut content_h = h - 36.0;

    match bar_style {
        "sidebar" => {
            rounded_rect(cr, 8.0, 8.0, 18.0, h - 16.0, 7.0);
            cr.set_source_rgba(sf_r, sf_g, sf_b, 0.88);
            cr.fill().ok();
            rounded_rect(cr, 11.0, 16.0, 12.0, 18.0, 5.0);
            cr.set_source_rgba(a1_r, a1_g, a1_b, 0.95);
            cr.fill().ok();
            for i in 1..4 {
                cr.arc(
                    17.0,
                    38.0 + f64::from(i) * 11.0,
                    2.3,
                    0.0,
                    2.0 * std::f64::consts::PI,
                );
                cr.set_source_rgba(0.85, 0.9, 1.0, 0.35);
                cr.fill().ok();
            }
            content_x = 34.0;
            content_y = 10.0;
            content_w = w - 44.0;
            content_h = h - 20.0;
        }
        "island" => {
            let iw = (w * 0.44).clamp(70.0, 150.0);
            let ix = (w - iw) / 2.0;
            rounded_rect(cr, ix, 6.0, iw, 14.0, 7.0);
            cr.set_source_rgba(sf_r, sf_g, sf_b, 0.94);
            cr.fill_preserve().ok();
            cr.set_source_rgba(a1_r, a1_g, a1_b, 0.55);
            cr.set_line_width(1.0);
            cr.stroke().ok();
            cr.arc(ix + 12.0, 13.0, 2.5, 0.0, 2.0 * std::f64::consts::PI);
            cr.set_source_rgba(a1_r, a1_g, a1_b, 1.0);
            cr.fill().ok();
            cr.arc(ix + iw - 12.0, 13.0, 2.5, 0.0, 2.0 * std::f64::consts::PI);
            cr.set_source_rgba(a2_r, a2_g, a2_b, 1.0);
            cr.fill().ok();
        }
        "top" => {
            cr.rectangle(0.0, 0.0, w, 17.0);
            cr.set_source_rgba(sf_r, sf_g, sf_b, 0.92);
            cr.fill().ok();
            for i in 0..4 {
                rounded_rect(
                    cr,
                    8.0 + f64::from(i) * 13.0,
                    5.0,
                    if i == 0 { 14.0 } else { 8.0 },
                    7.0,
                    3.0,
                );
                if i == 0 {
                    cr.set_source_rgba(a1_r, a1_g, a1_b, 0.95);
                } else {
                    cr.set_source_rgba(0.85, 0.9, 1.0, 0.28);
                }
                cr.fill().ok();
            }
            rounded_rect(cr, w / 2.0 - 18.0, 5.0, 36.0, 7.0, 3.0);
            cr.set_source_rgba(0.92, 0.95, 1.0, 0.45);
            cr.fill().ok();
        }
        _ => {
            rounded_rect(cr, 10.0, 7.0, w - 20.0, 14.0, 7.0);
            cr.set_source_rgba(sf_r, sf_g, sf_b, 0.88);
            cr.fill_preserve().ok();
            cr.set_source_rgba(a1_r, a1_g, a1_b, 0.32);
            cr.set_line_width(0.9);
            cr.stroke().ok();
            for i in 0..4 {
                let bx = 17.0 + f64::from(i) * 12.0;
                rounded_rect(
                    cr,
                    bx,
                    10.5,
                    if i == 0 { 12.0 } else { 7.0 },
                    7.0,
                    3.5,
                );
                if i == 0 {
                    cr.set_source_rgba(a1_r, a1_g, a1_b, 0.95);
                } else {
                    cr.set_source_rgba(0.85, 0.9, 1.0, 0.25);
                }
                cr.fill().ok();
            }
            rounded_rect(cr, w - 42.0, 10.5, 24.0, 7.0, 3.5);
            cr.set_source_rgba(a2_r, a2_g, a2_b, 0.72);
            cr.fill().ok();
        }
    }

    // Tiled Hyprland windows
    let gap = 7.0;
    let r = (rounding * 0.55).clamp(4.0, 11.0);
    let left_w = (content_w - gap) * 0.56;
    let right_w = content_w - gap - left_w;
    let top_h = (content_h - gap) * 0.54;
    let bot_h = content_h - gap - top_h;

    rounded_rect(cr, content_x, content_y, left_w, content_h, r);
    cr.set_source_rgba(bg_r, bg_g, bg_b, 0.88);
    cr.fill_preserve().ok();
    let border_grad = gtk::cairo::LinearGradient::new(
        content_x,
        content_y,
        content_x + left_w,
        content_y + content_h,
    );
    border_grad.add_color_stop_rgba(0.0, a1_r, a1_g, a1_b, 0.95);
    border_grad.add_color_stop_rgba(1.0, a2_r, a2_g, a2_b, 0.95);
    let _ = cr.set_source(&border_grad);
    cr.set_line_width(1.8);
    cr.stroke().ok();

    for row in 0..5 {
        let ly = content_y + 12.0 + f64::from(row) * 10.0;
        if ly + 4.0 > content_y + content_h - 6.0 {
            break;
        }
        let lw = left_w
            * match row {
                0 => 0.42,
                1 => 0.68,
                2 => 0.54,
                3 => 0.72,
                _ => 0.36,
            };
        rounded_rect(cr, content_x + 10.0, ly, lw, 4.0, 2.0);
        if row == 0 {
            cr.set_source_rgba(a1_r, a1_g, a1_b, 0.85);
        } else if row == 2 {
            cr.set_source_rgba(a2_r, a2_g, a2_b, 0.70);
        } else {
            cr.set_source_rgba(0.88, 0.93, 1.0, 0.28);
        }
        cr.fill().ok();
    }

    let rx = content_x + left_w + gap;
    rounded_rect(cr, rx, content_y, right_w, top_h, r);
    cr.set_source_rgba(sf_r, sf_g, sf_b, 0.84);
    cr.fill_preserve().ok();
    cr.set_source_rgba(0.7, 0.78, 0.92, 0.22);
    cr.set_line_width(1.0);
    cr.stroke().ok();

    for (i, frac) in [0.55, 0.85, 0.65, 0.95].iter().enumerate() {
        let bh = (top_h * 0.45) * frac;
        rounded_rect(
            cr,
            rx + 10.0 + (i as f64) * 13.0,
            content_y + top_h - bh - 8.0,
            7.0,
            bh,
            3.0,
        );
        if i % 2 == 0 {
            cr.set_source_rgba(a1_r, a1_g, a1_b, 0.75);
        } else {
            cr.set_source_rgba(a2_r, a2_g, a2_b, 0.75);
        }
        cr.fill().ok();
    }

    let by = content_y + top_h + gap;
    rounded_rect(cr, rx, by, right_w, bot_h, r);
    cr.set_source_rgba(sf_r, sf_g, sf_b, 0.84);
    cr.fill_preserve().ok();
    cr.set_source_rgba(0.7, 0.78, 0.92, 0.22);
    cr.set_line_width(1.0);
    cr.stroke().ok();
    rounded_rect(
        cr,
        rx + 10.0,
        by + 10.0,
        (right_w - 20.0).max(10.0) * 0.65,
        4.5,
        2.0,
    );
    cr.set_source_rgba(a2_r, a2_g, a2_b, 0.65);
    cr.fill().ok();
    rounded_rect(
        cr,
        rx + 10.0,
        by + 20.0,
        (right_w - 20.0).max(10.0) * 0.45,
        4.0,
        2.0,
    );
    cr.set_source_rgba(0.88, 0.93, 1.0, 0.24);
    cr.fill().ok();
}

/// Renders a live miniature Hyprland desktop preview matching a rice's palette,
/// bar style (`floating`, `top`, `island`, `sidebar`), gaps, and window rounding.
pub fn desktop_mockup(
    palette: [String; 4],
    bar_style: String,
    rounding: f64,
    width: i32,
    height: i32,
) -> gtk::DrawingArea {
    let area = gtk::DrawingArea::builder()
        .content_width(width)
        .content_height(height)
        .hexpand(true)
        .build();

    let colors = [
        parse_hex(&palette[0]),
        parse_hex(&palette[1]),
        parse_hex(&palette[2]),
        parse_hex(&palette[3]),
    ];

    area.set_draw_func(move |_, cr, w, h| {
        let w = f64::from(w);
        let h = f64::from(h);
        if w < 10.0 || h < 10.0 {
            return;
        }
        rounded_rect(cr, 0.5, 0.5, w - 1.0, h - 1.0, 14.0);
        cr.save().ok();
        cr.clip();
        draw_desktop_mockup(cr, w, h, &colors, &bar_style, rounding);
        cr.restore().ok();

        rounded_rect(cr, 0.5, 0.5, w - 1.0, h - 1.0, 14.0);
        cr.set_source_rgba(0.72, 0.86, 1.0, 0.18);
        cr.set_line_width(1.0);
        cr.stroke().ok();
    });

    area
}

/// Fixed-size preview canvas that shows a Cairo desktop mockup until a real
/// screenshot is loaded, then renders the scaled Pixbuf strictly inside
/// `(width × height)` without EVER inflating GTK4 natural widget size.
#[derive(Clone)]
pub struct PreviewCanvas {
    pub widget: gtk::DrawingArea,
    image: Rc<RefCell<Option<(gdk_pixbuf::Pixbuf, bool)>>>,
}

impl PreviewCanvas {
    pub fn new(
        palette: [String; 4],
        bar_style: String,
        rounding: f64,
        width: i32,
        height: i32,
        hexpand: bool,
    ) -> Self {
        let widget = gtk::DrawingArea::builder()
            .content_width(width)
            .content_height(height)
            .hexpand(hexpand)
            .vexpand(false)
            .build();
        widget.set_size_request(width, height);

        let image: Rc<RefCell<Option<(gdk_pixbuf::Pixbuf, bool)>>> = Rc::new(RefCell::new(None));
        let colors = [
            parse_hex(&palette[0]),
            parse_hex(&palette[1]),
            parse_hex(&palette[2]),
            parse_hex(&palette[3]),
        ];

        let img_ref = image.clone();
        widget.set_draw_func(move |_, cr, w, h| {
            let w = f64::from(w);
            let h = f64::from(h);
            if w < 10.0 || h < 10.0 {
                return;
            }

            rounded_rect(cr, 0.5, 0.5, w - 1.0, h - 1.0, 14.0);
            cr.save().ok();
            cr.clip();

            let borrowed = img_ref.borrow();
            if let Some((pb, contain)) = borrowed.as_ref() {
                // Dark letterbox backdrop for contain mode
                cr.set_source_rgb(0.03, 0.05, 0.10);
                cr.paint().ok();

                let iw = f64::from(pb.width().max(1));
                let ih = f64::from(pb.height().max(1));
                let scale = if *contain {
                    (w / iw).min(h / ih)
                } else {
                    (w / iw).max(h / ih)
                };
                let draw_w = iw * scale;
                let draw_h = ih * scale;
                let dx = (w - draw_w) / 2.0;
                let dy = (h - draw_h) / 2.0;

                cr.save().ok();
                cr.translate(dx, dy);
                cr.scale(scale, scale);
                cr.set_source_pixbuf(pb, 0.0, 0.0);
                cr.paint().ok();
                cr.restore().ok();
            } else {
                draw_desktop_mockup(cr, w, h, &colors, &bar_style, rounding);
            }

            cr.restore().ok();

            rounded_rect(cr, 0.5, 0.5, w - 1.0, h - 1.0, 14.0);
            cr.set_source_rgba(0.62, 0.84, 1.0, 0.24);
            cr.set_line_width(1.0);
            cr.stroke().ok();
        });

        Self { widget, image }
    }

    pub fn set_image_file(&self, path: &Path, contain: bool, max_w: i32, max_h: i32) -> bool {
        match gdk_pixbuf::Pixbuf::from_file_at_scale(path, max_w, max_h, true) {
            Ok(pb) => {
                *self.image.borrow_mut() = Some((pb, contain));
                self.widget.queue_draw();
                true
            }
            Err(_) => {
                *self.image.borrow_mut() = None;
                self.widget.queue_draw();
                false
            }
        }
    }

    pub fn clear_image(&self) {
        *self.image.borrow_mut() = None;
        self.widget.queue_draw();
    }
}
