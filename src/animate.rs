use crate::distro;
use adw::prelude::*;
use gtk::{gdk::prelude::GdkCairoContextExt, gdk_pixbuf};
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

/// Instant launch without a blocking splash screen.
pub fn show_frameless_splash(_app: &adw::Application, on_done: impl FnOnce() + 'static) {
    on_done();
}

/// Crisp static geometric H tiling mark rendered at `size x size`.
pub fn animated_header_logo(size: i32) -> gtk::DrawingArea {
    let area = gtk::DrawingArea::builder()
        .content_width(size)
        .content_height(size)
        .build();
    let pix = load_logo_pixbuf(size * 2);

    area.set_draw_func(move |_, cr, width, height| {
        let w = f64::from(width);
        let h = f64::from(height);
        if let Some(ref p) = pix {
            let scale = w / f64::from(p.width());
            let _ = cr.save();
            cr.scale(scale, h / f64::from(p.height()));
            cr.set_source_pixbuf(p, 0.0, 0.0);
            let _ = cr.paint();
            let _ = cr.restore();
        }
    });
    area
}

/// Quiet no-op kept for call-site compatibility (no looping typewriter title).
pub fn animate_brand_text(_title: &gtk::Label, _subtitle: &gtk::Label) {}

/// Pass-through wrapper (removes the spinning faded background watermark).
pub fn faded_logo_backdrop(content: &impl IsA<gtk::Widget>) -> gtk::Overlay {
    let overlay = gtk::Overlay::new();
    overlay.set_hexpand(true);
    overlay.set_vexpand(true);
    overlay.set_child(Some(content));
    overlay
}

// ============================================================================
// UI CLICK SOUND ENGINE & HEADER SETTINGS GEAR (MUTE / VOLUME / OPACITY)
// ============================================================================

fn pref_path(name: &str) -> PathBuf {
    let base = std::env::var_os("XDG_CONFIG_HOME")
        .filter(|s| !s.is_empty())
        .map(PathBuf::from)
        .unwrap_or_else(|| {
            std::env::var_os("HOME")
                .map(PathBuf::from)
                .unwrap_or_else(|| PathBuf::from("/tmp"))
                .join(".config")
        });
    base.join("hyprland-studio").join(name)
}

fn save_pref(name: &str, value: &str) {
    let path = pref_path(name);
    if let Some(parent) = path.parent() {
        let _ = std::fs::create_dir_all(parent);
    }
    let _ = std::fs::write(path, value);
}

#[derive(Clone, Copy)]
enum AudioBackend {
    PwPlay,
    Paplay,
    Aplay,
}

fn detect_audio_backend() -> Option<AudioBackend> {
    if distro::command_exists("pw-play") {
        Some(AudioBackend::PwPlay)
    } else if distro::command_exists("paplay") {
        Some(AudioBackend::Paplay)
    } else if distro::command_exists("aplay") {
        Some(AudioBackend::Aplay)
    } else {
        None
    }
}

fn write_scaled_wav(volume_pct: u8) -> Option<PathBuf> {
    let dir = std::env::temp_dir().join("hyprland-studio-audio");
    std::fs::create_dir_all(&dir).ok()?;
    let path = dir.join(format!("click-{volume_pct}.wav"));
    if path.is_file() {
        return Some(path);
    }

    let mut data = CLICK_WAV.to_vec();
    if data.len() > 44 && volume_pct < 100 {
        let gain = f32::from(volume_pct) / 100.0;
        let (chunks, _) = data[44..].as_chunks_mut::<2>();
        for pair in chunks {
            let sample = i16::from_le_bytes(*pair);
            let scaled = (f32::from(sample) * gain).round().clamp(-32768.0, 32767.0) as i16;
            *pair = scaled.to_le_bytes();
        }
    }
    std::fs::write(&path, &data).ok()?;
    Some(path)
}

struct ClickSound {
    enabled: Cell<bool>,
    volume: Cell<u8>,
    backend: Option<AudioBackend>,
    last_played: RefCell<Option<Instant>>,
}

impl ClickSound {
    fn new() -> Self {
        let enabled = std::fs::read_to_string(pref_path("sound"))
            .map(|s| s.trim() != "off")
            .unwrap_or(true);
        let volume = std::fs::read_to_string(pref_path("sound-volume"))
            .ok()
            .and_then(|s| s.trim().parse::<u8>().ok())
            .map(|v| v.min(100))
            .unwrap_or(75);
        Self {
            enabled: Cell::new(enabled),
            volume: Cell::new(volume),
            backend: detect_audio_backend(),
            last_played: RefCell::new(None),
        }
    }

    fn play(&self) {
        if !self.enabled.get() {
            return;
        }
        let vol = self.volume.get();
        if vol == 0 {
            return;
        }
        let Some(backend) = self.backend else {
            return;
        };

        let now = Instant::now();
        {
            let mut last = self.last_played.borrow_mut();
            if let Some(prev) = *last
                && now.duration_since(prev) < Duration::from_millis(45)
            {
                return;
            }
            *last = Some(now);
        }

        let Some(wav) = write_scaled_wav(vol) else {
            return;
        };
        std::thread::spawn(move || {
            let mut cmd = match backend {
                AudioBackend::PwPlay => {
                    let mut c = std::process::Command::new("pw-play");
                    c.arg(&wav);
                    c
                }
                AudioBackend::Paplay => {
                    let mut c = std::process::Command::new("paplay");
                    c.arg(&wav);
                    c
                }
                AudioBackend::Aplay => {
                    let mut c = std::process::Command::new("aplay");
                    c.arg("-q").arg(&wav);
                    c
                }
            };
            let _ = cmd
                .stdin(std::process::Stdio::null())
                .stdout(std::process::Stdio::null())
                .stderr(std::process::Stdio::null())
                .status();
        });
    }
}

fn is_clickable_control(mut widget: Option<gtk::Widget>) -> bool {
    while let Some(w) = widget {
        if w.is::<gtk::Button>()
            || w.is::<gtk::ToggleButton>()
            || w.is::<gtk::CheckButton>()
            || w.is::<gtk::MenuButton>()
            || w.is::<gtk::DropDown>()
            || w.is::<gtk::ListBoxRow>()
            || w.is::<gtk::Switch>()
        {
            return true;
        }
        widget = w.parent();
    }
    false
}

/// Attaches subtle UI click feedback and window opacity control to `window`,
/// returning a Settings `MenuButton` for the header bar.
pub fn install_settings_gear(window: &adw::ApplicationWindow) -> gtk::MenuButton {
    let sound = Rc::new(ClickSound::new());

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

    let saved_opacity = std::fs::read_to_string(pref_path("opacity"))
        .ok()
        .and_then(|s| s.trim().parse::<u8>().ok())
        .map(|v| v.clamp(55, 100))
        .unwrap_or(100);
    window.set_opacity(f64::from(saved_opacity) / 100.0);

    let gear = gtk::MenuButton::builder()
        .icon_name("emblem-system-symbolic")
        .tooltip_text("Sound and opacity settings")
        .valign(gtk::Align::Center)
        .build();
    gear.add_css_class("settings-gear-btn");

    let popover = gtk::Popover::new();
    let body = gtk::Box::new(gtk::Orientation::Vertical, 12);
    body.set_margin_top(16);
    body.set_margin_bottom(16);
    body.set_margin_start(16);
    body.set_margin_end(16);
    body.set_width_request(256);

    let title = gtk::Label::new(Some("Settings"));
    title.add_css_class("card-title");
    title.set_xalign(0.0);
    body.append(&title);
    body.append(&gtk::Separator::new(gtk::Orientation::Horizontal));

    let sound_row = gtk::Box::new(gtk::Orientation::Horizontal, 12);
    let sound_lbl = gtk::Label::new(Some("Click sound"));
    sound_lbl.set_xalign(0.0);
    sound_lbl.set_hexpand(true);

    let mute_btn = gtk::ToggleButton::with_label(if sound.enabled.get() { "On" } else { "Muted" });
    mute_btn.set_active(sound.enabled.get());
    {
        let sound_t = sound.clone();
        mute_btn.connect_toggled(move |btn| {
            let on = btn.is_active();
            sound_t.enabled.set(on);
            btn.set_label(if on { "On" } else { "Muted" });
            save_pref("sound", if on { "on" } else { "off" });
            if on {
                sound_t.play();
            }
        });
    }
    sound_row.append(&sound_lbl);
    sound_row.append(&mute_btn);
    body.append(&sound_row);

    let vol_col = gtk::Box::new(gtk::Orientation::Vertical, 4);
    let vol_hdr = gtk::Box::new(gtk::Orientation::Horizontal, 8);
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
                mute_btn.set_label("Muted");
            } else if v > 0 && sound_v.enabled.get() {
                mute_btn.set_label("On");
                sound_v.play();
            }
        });
    }
    vol_col.append(&vol_hdr);
    vol_col.append(&vol_scale);
    body.append(&vol_col);

    body.append(&gtk::Separator::new(gtk::Orientation::Horizontal));

    let op_col = gtk::Box::new(gtk::Orientation::Vertical, 4);
    let op_hdr = gtk::Box::new(gtk::Orientation::Horizontal, 8);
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

    let reset_op_btn = gtk::Button::with_label("Reset to 100%");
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
