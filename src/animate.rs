use crate::distro;
use adw::prelude::*;
use gtk::{gdk::prelude::GdkCairoContextExt, gdk_pixbuf, glib};
use std::{
    cell::{Cell, RefCell},
    path::PathBuf,
    rc::Rc,
    time::{Duration, Instant},
};

const LOGO_SVG: &[u8] = include_bytes!("../assets/hyprland-studio.svg");
const CLICK_WAV: &[u8] = include_bytes!("../assets/click.wav");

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

// ============================================================================
// Big Faded Animated Logo Backdrop (ONLY for the Instructions & Guide tab)
// ============================================================================

/// Wraps `content` in a `gtk::Overlay` with a large, softly faded breathing
/// Hyprland Studio emblem and 3 giant tilted 3D orbital rings floating behind
/// the translucent cards. Pauses automatically when the tab is not visible.
pub fn faded_logo_backdrop(content: &impl IsA<gtk::Widget>) -> gtk::Overlay {
    let overlay = gtk::Overlay::new();
    overlay.set_hexpand(true);
    overlay.set_vexpand(true);

    let bg = gtk::DrawingArea::builder()
        .hexpand(true)
        .vexpand(true)
        .can_target(false)
        .build();

    let logo = load_logo_pixbuf(512);
    let elapsed = Rc::new(Cell::new(0.0_f64));
    let elapsed_draw = elapsed.clone();

    bg.set_draw_func(move |_, cr, width, height| {
        let t = elapsed_draw.get();
        let w = f64::from(width);
        let h = f64::from(height);
        if w < 100.0 || h < 100.0 {
            return;
        }

        // Large ambient emblem positioned gracefully toward center-right behind cards
        let cx = w * 0.62;
        let cy = h * 0.46;
        let breathe = (t * 1.15).sin();
        let logo_size = (w.min(h) * 0.56).clamp(260.0, 400.0) * (1.0 + 0.025 * breathe);
        let base_alpha = 0.125 + 0.025 * breathe;

        // Soft ambient nebula halo behind the giant faded logo
        let halo = gtk::cairo::RadialGradient::new(cx, cy, 12.0, cx, cy, logo_size * 0.95);
        halo.add_color_stop_rgba(0.0, 0.20, 0.80, 1.0, 0.085 + 0.015 * breathe);
        halo.add_color_stop_rgba(0.55, 0.65, 0.55, 0.98, 0.045);
        halo.add_color_stop_rgba(1.0, 0.0, 0.0, 0.0, 0.0);
        if cr.set_source(&halo).is_ok() {
            cr.arc(cx, cy, logo_size * 0.95, 0.0, std::f64::consts::TAU);
            let _ = cr.fill();
        }

        let orbits = [
            (logo_size * 0.66, 0.34, -0.34, 0.55, 0.4, 5.5, (0.20, 0.80, 1.0)),
            (logo_size * 0.80, 0.28, 0.38, -0.42, 2.3, 4.8, (1.0, 0.48, 0.40)),
            (logo_size * 0.94, 0.22, -0.10, 0.31, 4.4, 3.8, (0.65, 0.55, 0.98)),
        ];

        let draw_orbits = |cr: &gtk::cairo::Context, front: bool| {
            for (rad, flat, tilt, speed, phase, dot, (r, g, b)) in orbits {
                if cr.save().is_err() {
                    continue;
                }
                cr.translate(cx, cy);
                cr.rotate(tilt);

                if !front {
                    if cr.save().is_ok() {
                        cr.scale(1.0, flat);
                        cr.arc(0.0, 0.0, rad, 0.0, std::f64::consts::TAU);
                        let _ = cr.restore();
                    }
                    cr.set_line_width(1.2);
                    cr.set_source_rgba(0.62, 0.84, 1.0, 0.14);
                    let _ = cr.stroke();
                }

                let angle = phase + t * speed;
                if (angle.sin() > 0.0) == front {
                    let (mx, my) = (rad * angle.cos(), rad * flat * angle.sin());
                    let depth = 0.82 + 0.20 * angle.sin();
                    let glow = gtk::cairo::RadialGradient::new(mx, my, 0.0, mx, my, dot * 3.8);
                    glow.add_color_stop_rgba(0.0, r, g, b, 0.32);
                    glow.add_color_stop_rgba(1.0, r, g, b, 0.0);
                    if cr.set_source(&glow).is_ok() {
                        cr.arc(mx, my, dot * 3.8, 0.0, std::f64::consts::TAU);
                        let _ = cr.fill();
                    }
                    cr.set_source_rgba(r, g, b, 0.58);
                    cr.arc(mx, my, dot * depth, 0.0, std::f64::consts::TAU);
                    let _ = cr.fill();
                }
                let _ = cr.restore();
            }
        };

        draw_orbits(cr, false);

        if let Some(ref pb) = logo {
            let bob = (t * 0.9).sin() * 6.0;
            if cr.save().is_ok() {
                cr.translate(cx - logo_size / 2.0, cy - logo_size / 2.0 + bob);
                cr.scale(
                    logo_size / f64::from(pb.width()),
                    logo_size / f64::from(pb.height()),
                );
                cr.set_source_pixbuf(pb, 0.0, 0.0);
                let _ = cr.paint_with_alpha(base_alpha);
                let _ = cr.restore();
            }
        }

        draw_orbits(cr, true);
    });

    if animations_enabled() {
        let start = Cell::new(None);
        bg.add_tick_callback(move |area, clock| {
            if !area.is_mapped() {
                return glib::ControlFlow::Continue;
            }
            let now = clock.frame_time();
            let first = start.get().unwrap_or(now);
            start.set(Some(first));
            elapsed.set((now - first) as f64 / 1_000_000.0);
            area.queue_draw();
            glib::ControlFlow::Continue
        });
    }

    overlay.set_child(Some(&bg));
    content.set_hexpand(true);
    content.set_vexpand(true);
    overlay.add_overlay(content);
    overlay.set_measure_overlay(content, true);
    overlay
}

// ============================================================================
// Click Sound Engine & Header Settings Gear (Volume, Mute, Window Opacity)
// ============================================================================

fn pref_path(name: &str) -> PathBuf {
    glib::user_config_dir().join("hyprland-studio").join(name)
}

fn save_pref(name: &str, value: &str) {
    let path = pref_path(name);
    if let Some(parent) = path.parent() {
        let _ = std::fs::create_dir_all(parent);
    }
    let _ = std::fs::write(path, value);
}

fn click_wav_at_volume(volume: u8) -> Vec<u8> {
    let mut wav = CLICK_WAV.to_vec();
    let mut chunk = 12;
    while chunk + 8 <= wav.len() {
        let length = u32::from_le_bytes([
            wav[chunk + 4],
            wav[chunk + 5],
            wav[chunk + 6],
            wav[chunk + 7],
        ]) as usize;
        let start = chunk + 8;
        let end = (start + length).min(wav.len());
        if &wav[chunk..chunk + 4] == b"data" {
            let factor = f64::from(volume.min(100)) / 100.0;
            for sample in wav[start..end].as_chunks_mut::<2>().0 {
                let value = i16::from_le_bytes([sample[0], sample[1]]);
                let scaled = (f64::from(value) * factor).round().clamp(-32768.0, 32767.0) as i16;
                sample.copy_from_slice(&scaled.to_le_bytes());
            }
            break;
        }
        chunk = end + (length % 2);
    }
    wav
}

struct ClickSound {
    enabled: Cell<bool>,
    volume: Cell<u8>,
    last_played: Cell<Option<Instant>>,
    player: Option<&'static str>,
    cache_dir: Option<PathBuf>,
}

impl ClickSound {
    fn new() -> Self {
        let enabled = std::fs::read_to_string(pref_path("sound"))
            .map(|s| s.trim() != "off")
            .unwrap_or(true);
        let volume = std::fs::read_to_string(pref_path("sound-volume"))
            .ok()
            .and_then(|s| s.trim().parse::<u8>().ok())
            .filter(|n| *n <= 100)
            .unwrap_or(40);
        let player = ["pw-play", "paplay", "aplay"]
            .into_iter()
            .find(|p| distro::command_exists(p));
        let dir = glib::user_cache_dir().join("hyprland-studio/audio");
        let ok = std::fs::create_dir_all(&dir).is_ok();
        Self {
            enabled: Cell::new(enabled),
            volume: Cell::new(volume),
            last_played: Cell::new(None),
            player,
            cache_dir: ok.then_some(dir),
        }
    }

    fn play(&self) {
        if !self.enabled.get()
            || self.volume.get() == 0
            || self
                .last_played
                .get()
                .is_some_and(|t| t.elapsed() < Duration::from_millis(80))
        {
            return;
        }
        let (Some(player), Some(dir)) = (self.player, self.cache_dir.as_ref()) else {
            return;
        };
        self.last_played.set(Some(Instant::now()));
        let volume = self.volume.get();
        let wav_path = dir.join(format!("click-v1-{volume}.wav"));
        std::thread::spawn(move || {
            if !wav_path.is_file() {
                let tmp = wav_path.with_extension("tmp");
                if std::fs::write(&tmp, click_wav_at_volume(volume)).is_err()
                    || std::fs::rename(&tmp, &wav_path).is_err()
                {
                    let _ = std::fs::remove_file(&tmp);
                    return;
                }
            }
            let mut cmd = std::process::Command::new(player);
            if player == "pw-play" {
                cmd.args(["--media-role", "Notification"]);
            }
            let _ = cmd
                .arg(&wav_path)
                .stdin(std::process::Stdio::null())
                .stdout(std::process::Stdio::null())
                .stderr(std::process::Stdio::null())
                .status();
        });
    }
}

fn is_clickable_control(mut widget: Option<gtk::Widget>) -> bool {
    while let Some(cur) = widget {
        if (cur.is::<gtk::Button>()
            || cur.is::<gtk::DropDown>()
            || cur.is::<gtk::CheckButton>()
            || cur.is::<gtk::Switch>()
            || cur.is::<gtk::ListBoxRow>())
            && cur.is_sensitive()
        {
            return true;
        }
        widget = cur.parent();
    }
    false
}

/// Installs global click sound capture + saved window opacity on `window`,
/// returning a Settings Gear (`⚙`) `MenuButton` for the headerbar with:
/// - Click Sound Mute/Unmute switch
/// - Click Volume slider (0–100%)
/// - Window Opacity slider (55–100%) + Reset
pub fn install_settings_gear(window: &adw::ApplicationWindow) -> gtk::MenuButton {
    let sound = Rc::new(ClickSound::new());

    // Capture mouse clicks across all controls without claiming the event
    let gesture = gtk::GestureClick::new();
    gesture.set_button(1);
    gesture.set_propagation_phase(gtk::PropagationPhase::Capture);
    {
        let clicks = sound.clone();
        gesture.connect_pressed(move |g, _, x, y| {
            if let Some(w) = g.widget()
                && is_clickable_control(w.pick(x, y, gtk::PickFlags::DEFAULT))
            {
                clicks.play();
            }
        });
    }
    window.add_controller(gesture);

    // Capture keyboard activation (Enter / Space) on focused controls
    let keys = gtk::EventControllerKey::new();
    keys.set_propagation_phase(gtk::PropagationPhase::Capture);
    {
        let clicks = sound.clone();
        let weak = window.downgrade();
        keys.connect_key_released(move |_, key, _, _| {
            if matches!(
                key,
                gtk::gdk::Key::space | gtk::gdk::Key::Return | gtk::gdk::Key::KP_Enter
            ) && let Some(win) = weak.upgrade()
                && is_clickable_control(gtk::prelude::GtkWindowExt::focus(&win))
            {
                clicks.play();
            }
        });
    }
    window.add_controller(keys);

    // Restore saved window opacity (55%..=100%)
    let saved_opacity = std::fs::read_to_string(pref_path("opacity"))
        .ok()
        .and_then(|s| s.trim().parse::<u8>().ok())
        .map(|v| v.clamp(55, 100))
        .unwrap_or(100);
    window.set_opacity(f64::from(saved_opacity) / 100.0);

    // Settings Gear Button + Glass Popover
    let gear = gtk::MenuButton::builder()
        .icon_name("emblem-system-symbolic")
        .tooltip_text("Sound & Window Opacity Settings")
        .valign(gtk::Align::Center)
        .build();
    gear.add_css_class("settings-gear-btn");

    let popover = gtk::Popover::new();
    let body = gtk::Box::new(gtk::Orientation::Vertical, 12);
    body.set_margin_top(14);
    body.set_margin_bottom(14);
    body.set_margin_start(16);
    body.set_margin_end(16);
    body.set_width_request(255);

    let title = gtk::Label::new(Some("Studio Settings"));
    title.add_css_class("card-title");
    title.set_xalign(0.0);
    body.append(&title);
    body.append(&gtk::Separator::new(gtk::Orientation::Horizontal));

    // Row 1: Click Sound Mute / Unmute
    let sound_row = gtk::Box::new(gtk::Orientation::Horizontal, 10);
    let sound_lbl = gtk::Label::new(Some("Click sound"));
    sound_lbl.set_xalign(0.0);
    sound_lbl.set_hexpand(true);

    let mute_btn = gtk::ToggleButton::with_label(if sound.enabled.get() {
        "🔊 On"
    } else {
        "🔇 Muted"
    });
    mute_btn.set_active(sound.enabled.get());
    {
        let sound_t = sound.clone();
        mute_btn.connect_toggled(move |btn| {
            let on = btn.is_active();
            sound_t.enabled.set(on);
            btn.set_label(if on { "🔊 On" } else { "🔇 Muted" });
            save_pref("sound", if on { "on" } else { "off" });
            if on {
                sound_t.play();
            }
        });
    }
    sound_row.append(&sound_lbl);
    sound_row.append(&mute_btn);
    body.append(&sound_row);

    // Row 2: Click Volume Slider (0–100%)
    let vol_col = gtk::Box::new(gtk::Orientation::Vertical, 4);
    let vol_hdr = gtk::Box::new(gtk::Orientation::Horizontal, 6);
    let vol_lbl = gtk::Label::new(Some("Click volume"));
    vol_lbl.add_css_class("caption");
    vol_lbl.set_xalign(0.0);
    vol_lbl.set_hexpand(true);
    let vol_val = gtk::Label::new(Some(&format!("{}%", sound.volume.get())));
    vol_val.add_css_class("mono-code");
    vol_val.add_css_class("caption");
    vol_hdr.append(&vol_lbl);
    vol_hdr.append(&vol_val);

    let vol_scale = gtk::Scale::with_range(gtk::Orientation::Horizontal, 0.0, 100.0, 1.0);
    vol_scale.set_draw_value(false);
    vol_scale.set_value(f64::from(sound.volume.get()));
    {
        let sound_v = sound.clone();
        let vol_val = vol_val.clone();
        let mute_btn = mute_btn.clone();
        vol_scale.connect_value_changed(move |scale| {
            let v = scale.value().round().clamp(0.0, 100.0) as u8;
            sound_v.volume.set(v);
            vol_val.set_text(&format!("{v}%"));
            save_pref("sound-volume", &v.to_string());
            if v == 0 && mute_btn.is_active() {
                mute_btn.set_label("🔇 Muted");
            } else if v > 0 && sound_v.enabled.get() {
                mute_btn.set_label("🔊 On");
                sound_v.play();
            }
        });
    }
    vol_col.append(&vol_hdr);
    vol_col.append(&vol_scale);
    body.append(&vol_col);

    body.append(&gtk::Separator::new(gtk::Orientation::Horizontal));

    // Row 3: Window Opacity Slider (55%–100%)
    let op_col = gtk::Box::new(gtk::Orientation::Vertical, 4);
    let op_hdr = gtk::Box::new(gtk::Orientation::Horizontal, 6);
    let op_lbl = gtk::Label::new(Some("Window opacity"));
    op_lbl.add_css_class("caption");
    op_lbl.set_xalign(0.0);
    op_lbl.set_hexpand(true);
    let op_val = gtk::Label::new(Some(&format!("{saved_opacity}%")));
    op_val.add_css_class("mono-code");
    op_val.add_css_class("caption");
    op_hdr.append(&op_lbl);
    op_hdr.append(&op_val);

    let op_scale = gtk::Scale::with_range(gtk::Orientation::Horizontal, 55.0, 100.0, 1.0);
    op_scale.set_draw_value(false);
    op_scale.set_value(f64::from(saved_opacity));
    {
        let win_w = window.downgrade();
        let op_val = op_val.clone();
        op_scale.connect_value_changed(move |scale| {
            let pct = scale.value().round().clamp(55.0, 100.0) as u8;
            op_val.set_text(&format!("{pct}%"));
            save_pref("opacity", &pct.to_string());
            if let Some(w) = win_w.upgrade() {
                w.set_opacity(f64::from(pct) / 100.0);
            }
        });
    }

    let reset_op_btn = gtk::Button::with_label("Reset Opacity (100%)");
    {
        let op_scale = op_scale.clone();
        reset_op_btn.connect_clicked(move |_| op_scale.set_value(100.0));
    }

    op_col.append(&op_hdr);
    op_col.append(&op_scale);
    op_col.append(&reset_op_btn);
    body.append(&op_col);

    popover.set_child(Some(&body));
    gear.set_popover(Some(&popover));
    gear
}
