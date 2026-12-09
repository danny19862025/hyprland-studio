use adw::prelude::*;
use gtk::{gdk::prelude::GdkCairoContextExt, gdk_pixbuf, glib};
use std::{
    cell::{Cell, RefCell},
    rc::Rc,
    time::Duration,
};

const LOGO_SVG: &[u8] = include_bytes!("../assets/hyprland-studio.svg");

fn load_logo_pixbuf(size: i32) -> Option<gdk_pixbuf::Pixbuf> {
    let loader = gdk_pixbuf::PixbufLoader::with_type("svg").ok()?;
    loader.set_size(size, size);
    loader.write(LOGO_SVG).ok()?;
    loader.close().ok()?;
    loader.pixbuf()
}

fn animations_enabled() -> bool {
    gtk::Settings::default().is_none_or(|s| s.is_gtk_enable_animations())
}

type OnceCallback = Rc<RefCell<Option<Box<dyn FnOnce()>>>>;

/// Opening frameless, fully transparent orbital splash before the main window opens.
/// Runs `on_done` once when the animation completes or is skipped via click / Esc.
pub fn show_frameless_splash(
    app: &adw::Application,
    on_done: impl FnOnce() + 'static,
) {
    let done: OnceCallback = Rc::new(RefCell::new(Some(Box::new(on_done))));
    let finish = {
        let done = done.clone();
        move || {
            if let Some(cb) = done.borrow_mut().take() {
                cb();
            }
        }
    };

    if !animations_enabled() {
        finish();
        return;
    }

    let Some(logo) = load_logo_pixbuf(512) else {
        finish();
        return;
    };

    // Borderless + maximized + transparent so Wayland compositors center the
    // floating logo cleanly over the desktop with zero window frame or box.
    let splash_win = gtk::Window::builder()
        .application(app)
        .decorated(false)
        .maximized(true)
        .title("Hyprland Studio")
        .build();
    splash_win.add_css_class("hyprland-studio-splash");

    let canvas = gtk::DrawingArea::builder()
        .hexpand(true)
        .vexpand(true)
        .build();

    let elapsed = Rc::new(Cell::new(0.0_f64));
    let progress = elapsed.clone();

    canvas.set_draw_func(move |_, cr, width, height| {
        let t = progress.get();
        let w = f64::from(width);
        let h = f64::from(height);
        let cx = w / 2.0;
        let cy = h / 2.0 - 16.0;

        let reveal = (t / 0.75).clamp(0.0, 1.0);
        let ease = 1.0 - (1.0 - reveal).powi(3);
        let leave = ((t - 1.85) / 0.45).clamp(0.0, 1.0);
        let alpha = ease * (1.0 - leave);
        if alpha <= 0.001 {
            return;
        }

        let scale = 0.72 + 0.28 * ease;
        let size = 200.0 * scale * (1.0 + 0.10 * leave);

        // Soft floating nebula glow behind the logo (no hard edges or box!)
        let glow = gtk::cairo::RadialGradient::new(cx, cy, 10.0, cx, cy, size * 1.15);
        glow.add_color_stop_rgba(0.0, 0.20, 0.80, 1.0, 0.24 * alpha);
        glow.add_color_stop_rgba(0.45, 0.65, 0.55, 0.98, 0.13 * alpha);
        glow.add_color_stop_rgba(1.0, 0.0, 0.0, 0.0, 0.0);
        if cr.set_source(&glow).is_ok() {
            cr.arc(cx, cy, size * 1.15, 0.0, std::f64::consts::TAU);
            let _ = cr.fill();
        }

        // 3 tilted 3D orbits: (radius, flatten, tilt, speed, phase, dot_r, rgb)
        let orbits = [
            (148.0, 0.34, -0.36, 2.7, 0.2, 6.2, (0.20, 0.80, 1.0)),  // Hyprland cyan
            (182.0, 0.28, 0.40, -2.0, 2.2, 5.2, (1.0, 0.48, 0.40)),  // Coral
            (212.0, 0.22, -0.10, 1.5, 4.3, 4.0, (0.65, 0.55, 0.98)), // Nebula violet
        ];

        let draw_orbits = |cr: &gtk::cairo::Context, front: bool| {
            for (radius, flatten, tilt, speed, phase, dot, (r, g, b)) in orbits {
                let rad = radius * scale;
                if cr.save().is_err() {
                    continue;
                }
                cr.translate(cx, cy);
                cr.rotate(tilt);

                if !front {
                    if cr.save().is_ok() {
                        cr.scale(1.0, flatten);
                        cr.arc(0.0, 0.0, rad, 0.0, std::f64::consts::TAU);
                        let _ = cr.restore();
                    }
                    cr.set_line_width(1.2);
                    cr.set_source_rgba(0.62, 0.84, 1.0, 0.26 * alpha);
                    let _ = cr.stroke();
                }

                let angle = phase + t * speed;
                let is_front = angle.sin() > 0.0;
                if is_front == front {
                    let (mx, my) = (rad * angle.cos(), rad * flatten * angle.sin());
                    let depth = 0.82 + 0.22 * angle.sin();
                    let halo = gtk::cairo::RadialGradient::new(mx, my, 0.0, mx, my, dot * 3.4);
                    halo.add_color_stop_rgba(0.0, r, g, b, 0.55 * alpha);
                    halo.add_color_stop_rgba(1.0, r, g, b, 0.0);
                    if cr.set_source(&halo).is_ok() {
                        cr.arc(mx, my, dot * 3.4, 0.0, std::f64::consts::TAU);
                        let _ = cr.fill();
                    }
                    cr.set_source_rgba(r, g, b, alpha);
                    cr.arc(mx, my, dot * depth, 0.0, std::f64::consts::TAU);
                    let _ = cr.fill();
                }
                let _ = cr.restore();
            }
        };

        // Back orbital arcs + moons
        draw_orbits(cr, false);

        // Floating Hyprland Studio logo with subtle hover/bob motion
        let bob = (t * 2.4).sin() * 3.5;
        if cr.save().is_ok() {
            cr.translate(
                cx - size / 2.0,
                cy - size / 2.0 + (1.0 - ease) * 20.0 + bob,
            );
            cr.scale(
                size / f64::from(logo.width()),
                size / f64::from(logo.height()),
            );
            cr.set_source_pixbuf(&logo, 0.0, 0.0);
            let _ = cr.paint_with_alpha(alpha);
            let _ = cr.restore();
        }

        // Front orbiting moons passing in front of the logo
        draw_orbits(cr, true);

        // Animated floating title beneath the logo
        let text_reveal = ((t - 0.30) / 0.55).clamp(0.0, 1.0);
        let text_alpha = text_reveal * (1.0 - leave);
        if text_alpha > 0.01 {
            let full = "Hyprland Studio";
            let chars = ((text_reveal * full.len() as f64).ceil() as usize).min(full.len());
            let shown = &full[..chars];

            cr.select_font_face(
                "Inter",
                gtk::cairo::FontSlant::Normal,
                gtk::cairo::FontWeight::Bold,
            );
            cr.set_font_size(26.0);
            if let Ok(ext) = cr.text_extents(shown) {
                let tx = cx - ext.width() / 2.0 - ext.x_bearing();
                let ty = cy + size * 0.68 + (1.0 - text_reveal) * 8.0;

                // Soft shadow for readability on any wallpaper
                cr.set_source_rgba(0.02, 0.04, 0.10, 0.72 * text_alpha);
                cr.move_to(tx, ty + 2.0);
                let _ = cr.show_text(shown);

                let grad = gtk::cairo::LinearGradient::new(tx, ty - 20.0, tx + ext.width().max(1.0), ty);
                grad.add_color_stop_rgba(0.0, 0.92, 0.96, 1.0, text_alpha);
                grad.add_color_stop_rgba(0.55, 0.45, 0.88, 1.0, text_alpha);
                grad.add_color_stop_rgba(1.0, 1.0, 0.58, 0.50, text_alpha);
                let _ = cr.set_source(&grad);
                cr.move_to(tx, ty);
                let _ = cr.show_text(shown);
            }
        }
    });

    splash_win.set_child(Some(&canvas));

    let close = {
        let weak = splash_win.downgrade();
        let finish = finish.clone();
        move || {
            finish();
            if let Some(w) = weak.upgrade() {
                w.close();
            }
        }
    };

    let start = Cell::new(None);
    let tick_close = close.clone();
    canvas.add_tick_callback(move |area, clock| {
        let now = clock.frame_time();
        let first = start.get().unwrap_or(now);
        start.set(Some(first));
        let t = (now - first) as f64 / 1_000_000.0;
        elapsed.set(t);
        if t >= 2.35 {
            tick_close();
            return glib::ControlFlow::Break;
        }
        area.queue_draw();
        glib::ControlFlow::Continue
    });

    let click = gtk::GestureClick::new();
    let click_close = close.clone();
    click.connect_pressed(move |_, _, _, _| click_close());
    splash_win.add_controller(click);

    let keys = gtk::EventControllerKey::new();
    keys.connect_key_pressed(move |_, key, _, _| {
        if key == gtk::gdk::Key::Escape || key == gtk::gdk::Key::space || key == gtk::gdk::Key::Return {
            close();
            return glib::Propagation::Stop;
        }
        glib::Propagation::Proceed
    });
    splash_win.add_controller(keys);

    splash_win.present();
}

/// Live animated logo widget for the in-app headerbar: gently breathing logo
/// orbited by luminous cyan & coral moons on 3D tilted ellipses.
pub fn animated_header_logo(size: i32) -> gtk::DrawingArea {
    let area = gtk::DrawingArea::builder()
        .content_width(size)
        .content_height(size)
        .hexpand(false)
        .vexpand(false)
        .build();
    area.set_size_request(size, size);

    let logo = load_logo_pixbuf(size * 3);
    let phase = Rc::new(Cell::new(0.0_f64));
    let phase_draw = phase.clone();

    area.set_draw_func(move |_, cr, width, height| {
        let t = phase_draw.get();
        let w = f64::from(width);
        let h = f64::from(height);
        let cx = w / 2.0;
        let cy = h / 2.0;
        let base_r = w.min(h) * 0.44;

        // Subtle breathing aurora aura
        let pulse = 0.85 + 0.15 * (t * 2.2).sin();
        let aura = gtk::cairo::RadialGradient::new(cx, cy, 2.0, cx, cy, base_r * 1.15);
        aura.add_color_stop_rgba(0.0, 0.20, 0.80, 1.0, 0.26 * pulse);
        aura.add_color_stop_rgba(1.0, 0.20, 0.80, 1.0, 0.0);
        if cr.set_source(&aura).is_ok() {
            cr.arc(cx, cy, base_r * 1.15, 0.0, std::f64::consts::TAU);
            let _ = cr.fill();
        }

        let mini_orbits = [
            (
                base_r * 0.96,
                0.40,
                -0.45,
                2.2,
                0.0,
                (base_r * 0.13).clamp(2.4, 5.5),
                (0.20, 0.80, 1.0),
            ),
            (
                base_r * 0.92,
                0.36,
                0.48,
                -1.7,
                2.4,
                (base_r * 0.11).clamp(2.1, 4.8),
                (1.0, 0.48, 0.40),
            ),
        ];

        let draw_moons = |cr: &gtk::cairo::Context, front: bool| {
            for (rad, flat, tilt, speed, start_a, dot_r, (r, g, b)) in mini_orbits {
                let angle = start_a + t * speed;
                if (angle.sin() > 0.0) != front {
                    continue;
                }
                if cr.save().is_err() {
                    continue;
                }
                cr.translate(cx, cy);
                cr.rotate(tilt);
                let mx = rad * angle.cos();
                let my = rad * flat * angle.sin();
                cr.set_source_rgba(r, g, b, 0.95);
                cr.arc(mx, my, dot_r, 0.0, std::f64::consts::TAU);
                let _ = cr.fill();
                let _ = cr.restore();
            }
        };

        draw_moons(cr, false);

        if let Some(ref pb) = logo {
            let draw_sz = w.min(h) * (0.76 + 0.035 * (t * 2.2).sin());
            if cr.save().is_ok() {
                cr.translate(cx - draw_sz / 2.0, cy - draw_sz / 2.0);
                cr.scale(
                    draw_sz / f64::from(pb.width()),
                    draw_sz / f64::from(pb.height()),
                );
                cr.set_source_pixbuf(pb, 0.0, 0.0);
                let _ = cr.paint();
                let _ = cr.restore();
            }
        }

        draw_moons(cr, true);
    });

    if animations_enabled() {
        let start = Cell::new(None);
        area.add_tick_callback(move |widget, clock| {
            let now = clock.frame_time();
            let first = start.get().unwrap_or(now);
            start.set(Some(first));
            phase.set((now - first) as f64 / 1_000_000.0);
            widget.queue_draw();
            glib::ControlFlow::Continue
        });
    }

    area
}

/// Animate the brand wordmark typing in with a glowing cyan caret, then smoothly
/// reveal the subtitle underneath.
pub fn animate_brand_text(title: &gtk::Label, subtitle: &gtk::Label) {
    let full_title = "Hyprland Studio";
    let full_sub = "Universal One-Click Multi-Distro Ricing";

    if !animations_enabled() {
        title.set_text(full_title);
        subtitle.set_text(full_sub);
        subtitle.set_opacity(1.0);
        return;
    }

    title.set_markup("<span foreground='#33ccff'>▏</span>");
    subtitle.set_text(full_sub);
    subtitle.set_opacity(0.0);

    let title_w = title.downgrade();
    let sub_w = subtitle.downgrade();
    let chars: Vec<char> = full_title.chars().collect();
    let mut count = 0usize;

    glib::timeout_add_local(Duration::from_millis(55), move || {
        let Some(t_lbl) = title_w.upgrade() else {
            return glib::ControlFlow::Break;
        };
        count += 1;
        if count >= chars.len() {
            t_lbl.set_text(full_title);
            // Smoothly fade in the subtitle after the wordmark finishes typing
            if let Some(s_lbl) = sub_w.upgrade() {
                let s_w = s_lbl.downgrade();
                let mut step = 0u32;
                glib::timeout_add_local(Duration::from_millis(24), move || {
                    let Some(s) = s_w.upgrade() else {
                        return glib::ControlFlow::Break;
                    };
                    step += 1;
                    let op = (f64::from(step) / 14.0).clamp(0.0, 1.0);
                    s.set_opacity(op);
                    if step >= 14 {
                        glib::ControlFlow::Break
                    } else {
                        glib::ControlFlow::Continue
                    }
                });
            }
            return glib::ControlFlow::Break;
        }
        let partial: String = chars[..count].iter().collect();
        t_lbl.set_markup(&format!(
            "{}<span foreground='#33ccff'>▏</span>",
            glib::markup_escape_text(&partial)
        ));
        glib::ControlFlow::Continue
    });
}
