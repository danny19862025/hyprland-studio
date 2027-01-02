use crate::distro::{NVIDIA_HYPR_CONF_SNIPPET, NVIDIA_HYPR_LUA_SNIPPET};

#[derive(Clone, Debug)]
pub struct BuiltinRice {
    pub id: &'static str,
    pub name: &'static str,
    pub badge: &'static str,
    pub tagline: &'static str,
    pub description: &'static str,
    pub bar_style: &'static str,
    /// `[bg, surface, accent_primary, accent_secondary]`
    pub palette: [&'static str; 4],
    pub gaps_in: u32,
    pub gaps_out: u32,
    pub rounding: u32,
    pub border_size: u32,
    pub dependencies: &'static [&'static str],
}

#[derive(Clone, Debug)]
pub struct RiceFile {
    pub rel_path: String,
    pub content: Vec<u8>,
}

pub const BUILTIN_RICES: &[BuiltinRice] = &[
    BuiltinRice {
        id: "danny-orbital",
        name: "Danny's Orbital Hyprland",
        badge: "ArchEasy Signature",
        tagline: "Ported from ArchEasy — 15px rounded windows, 5/15 gaps, cyan-to-pink 45° glow & glass Waybar.",
        description: "Danny's personal Hyprland desktop upgraded for EVERY Linux distro. Includes rounded 15px corners, frosted blur, cyan-to-pink gradient borders, Waybar, Wofi, Kitty, SwayNC & Fastfetch — works on every Hyprland version (Lua and .conf).",
        bar_style: "floating",
        palette: ["#060a14", "#0b1222", "#33ccff", "#ff99c8"],
        gaps_in: 5,
        gaps_out: 15,
        rounding: 15,
        border_size: 2,
        dependencies: &[
            "hyprland",
            "xdg-desktop-portal-hyprland",
            "hyprpolkitagent",
            "waybar",
            "wofi",
            "kitty",
            "swaync",
            "wl-clipboard",
            "cliphist",
            "grim",
            "slurp",
            "wireplumber",
            "brightnessctl",
            "fastfetch",
        ],
    },
    BuiltinRice {
        id: "catppuccin-mocha",
        name: "Catppuccin Mocha",
        badge: "Most Loved Palette",
        tagline: "Soothing pastel mauve & lavender on rich mocha glass with pill-shaped Waybar & Wofi.",
        description: "The community's #1 pastel dark theme. Cohesive Catppuccin Mocha styling across Hyprland borders, Waybar pills, Wofi launcher, Kitty terminal, SwayNC notifications, and Fastfetch.",
        bar_style: "floating",
        palette: ["#11111b", "#1e1e2e", "#cba6f7", "#89b4fa"],
        gaps_in: 6,
        gaps_out: 14,
        rounding: 14,
        border_size: 2,
        dependencies: &[
            "hyprland",
            "xdg-desktop-portal-hyprland",
            "hyprpolkitagent",
            "waybar",
            "wofi",
            "kitty",
            "swaync",
            "wl-clipboard",
            "cliphist",
            "grim",
            "slurp",
            "wireplumber",
            "brightnessctl",
            "fastfetch",
        ],
    },
    BuiltinRice {
        id: "tokyo-night-storm",
        name: "Tokyo Night Storm",
        badge: "Developer Favorite",
        tagline: "Deep midnight indigo with neon electric blue & violet borders, translucent Kitty & crisp Waybar.",
        description: "Inspired by Tokyo's neon night skyline. High-contrast developer legibility with deep indigo glass panels, electric cyan active borders, and snappy bezier animations.",
        bar_style: "top",
        palette: ["#16161e", "#1f2335", "#7aa2f7", "#bb9af7"],
        gaps_in: 5,
        gaps_out: 12,
        rounding: 12,
        border_size: 2,
        dependencies: &[
            "hyprland",
            "xdg-desktop-portal-hyprland",
            "hyprpolkitagent",
            "waybar",
            "wofi",
            "kitty",
            "swaync",
            "wl-clipboard",
            "cliphist",
            "grim",
            "slurp",
            "wireplumber",
            "brightnessctl",
            "fastfetch",
        ],
    },
    BuiltinRice {
        id: "gruvbox-material",
        name: "Gruvbox Material",
        badge: "Warm Retro",
        tagline: "Warm espresso & terracotta amber tones with crisp 8px corners and cozy terminal harmony.",
        description: "Easy on the eyes for long coding sessions. Combines warm charcoal surfaces with golden amber and sage green accents across Hyprland, Waybar, Wofi, Kitty & SwayNC.",
        bar_style: "top",
        palette: ["#1d2021", "#282828", "#fabd2f", "#fe8019"],
        gaps_in: 5,
        gaps_out: 10,
        rounding: 8,
        border_size: 2,
        dependencies: &[
            "hyprland",
            "xdg-desktop-portal-hyprland",
            "hyprpolkitagent",
            "waybar",
            "wofi",
            "kitty",
            "swaync",
            "wl-clipboard",
            "cliphist",
            "grim",
            "slurp",
            "wireplumber",
            "brightnessctl",
            "fastfetch",
        ],
    },
    BuiltinRice {
        id: "nordic-frost",
        name: "Nordic Frost",
        badge: "Arctic Glass",
        tagline: "Serene Polar Night blues & Frost cyan with translucent blur and calm Arctic minimalism.",
        description: "Clean Scandinavian palette built on Nord's Polar Night and Frost tones. Soft blurred surfaces, restrained animations, and crisp frosted borders.",
        bar_style: "floating",
        palette: ["#242933", "#2e3440", "#88c0d0", "#81a1c1"],
        gaps_in: 6,
        gaps_out: 14,
        rounding: 12,
        border_size: 2,
        dependencies: &[
            "hyprland",
            "xdg-desktop-portal-hyprland",
            "hyprpolkitagent",
            "waybar",
            "wofi",
            "kitty",
            "swaync",
            "wl-clipboard",
            "cliphist",
            "grim",
            "slurp",
            "wireplumber",
            "brightnessctl",
            "fastfetch",
        ],
    },
    BuiltinRice {
        id: "hyprminimal-zen",
        name: "HyprMinimal Zen",
        badge: "Zero Distraction",
        tagline: "Ultra-clean monochrome obsidian & ice accent with tight gaps and blazing-fast tiling.",
        description: "Built for pure focus and speed. Minimal 4px gaps, subtle hairline borders, compact status bar, and snappy zero-lag animations that run smoothly even on older laptops.",
        bar_style: "island",
        palette: ["#09090b", "#18181b", "#e4e4e7", "#38bdf8"],
        gaps_in: 4,
        gaps_out: 8,
        rounding: 6,
        border_size: 1,
        dependencies: &[
            "hyprland",
            "xdg-desktop-portal-hyprland",
            "hyprpolkitagent",
            "waybar",
            "wofi",
            "kitty",
            "swaync",
            "wl-clipboard",
            "cliphist",
            "grim",
            "slurp",
            "wireplumber",
            "brightnessctl",
            "fastfetch",
        ],
    },
    BuiltinRice {
        id: "tahoe-glass",
        name: "Tahoe Glass",
        badge: "macOS Inspired",
        tagline: "macOS Tahoe-style graphite glass with a full-width menu bar, soft 14px corners and system blue & purple accents.",
        description: "An offline take on the macOS Tahoe look, inspired by the Lickintosh Quickshell shell. Graphite translucent panels, heavy frosted blur, a slim full-width top bar, rounded 14px windows with hairline borders and Apple-style blue/purple accents — no Quickshell or plugins needed. Want the real thing with dock, notch and Spotlight? Install Lickintosh from GitHub Rices.",
        bar_style: "top",
        palette: ["#1c1c1e", "#2c2c2e", "#0a84ff", "#bf5af2"],
        gaps_in: 6,
        gaps_out: 14,
        rounding: 14,
        border_size: 1,
        dependencies: &[
            "hyprland",
            "xdg-desktop-portal-hyprland",
            "hyprpolkitagent",
            "waybar",
            "wofi",
            "kitty",
            "swaync",
            "wl-clipboard",
            "cliphist",
            "grim",
            "slurp",
            "wireplumber",
            "brightnessctl",
            "fastfetch",
        ],
    },
];

pub fn find_builtin(id: &str) -> Option<&'static BuiltinRice> {
    BUILTIN_RICES.iter().find(|r| r.id == id)
}

fn hex_no_hash(hex: &str) -> &str {
    hex.trim_start_matches('#')
}

/// The Lua preset with this rice's gaps, border, colors and rounding filled in.
fn render_hyprland_lua(rice: &BuiltinRice, include_nvidia_env: bool) -> String {
    let mut lua = include_str!("../presets/danny-hyprland.lua")
        .replace("gaps_in = 5,", &format!("gaps_in = {},", rice.gaps_in))
        .replace("gaps_out = 15,", &format!("gaps_out = {},", rice.gaps_out))
        .replace("border_size = 2,", &format!("border_size = {},", rice.border_size))
        .replace("rounding = 15,", &format!("rounding = {},", rice.rounding))
        .replace("33ccffee", &format!("{}ee", hex_no_hash(rice.palette[2])))
        .replace("ff99c8ee", &format!("{}ee", hex_no_hash(rice.palette[3])));
    if rice.id != "danny-orbital" {
        lua = lua.replace("\"ghostty || kitty\"", "\"kitty\"");
    }
    if include_nvidia_env {
        lua.push_str(NVIDIA_HYPR_LUA_SNIPPET);
    }
    format!("-- Hyprland Studio — {}\n{lua}", rice.name)
}

/// Generate the full cohesive multi-app configuration bundle for any built-in rice.
pub fn render_builtin_files(
    rice: &BuiltinRice,
    include_nvidia_env: bool,
) -> Vec<RiceFile> {
    let bg = rice.palette[0];
    let surface = rice.palette[1];
    let acc1 = rice.palette[2];
    let acc2 = rice.palette[3];

    let mut files = Vec::new();

    // Hyprland 0.57+ reads only hyprland.lua, 0.55/0.56 prefer it, and older
    // versions know only hyprland.conf. Writing both works on all of them.
    files.push(RiceFile {
        rel_path: "hypr/hyprland.lua".to_string(),
        content: render_hyprland_lua(rice, include_nvidia_env).into_bytes(),
    });
    {
        let nvidia_block = if include_nvidia_env {
            NVIDIA_HYPR_CONF_SNIPPET
        } else {
            ""
        };
        let hypr_conf = format!(
            r#"# ==============================================================================
# Hyprland Studio — {name}
# Universal Hyprland config (Arch, NixOS, Fedora, Gentoo, openSUSE, Debian, Void)
# ==============================================================================

monitor = , preferred, auto, auto

$terminal = kitty
$fileManager = thunar
$menu = wofi --show drun --width 520 --height 420

env = XCURSOR_SIZE,24
env = HYPRCURSOR_SIZE,24
env = XDG_CURRENT_DESKTOP,Hyprland
env = XDG_SESSION_TYPE,wayland
env = XDG_SESSION_DESKTOP,Hyprland{nvidia_block}

# --- Autostart companion stack ---
exec-once = waybar
exec-once = swaync
exec-once = wl-paste --type text --watch cliphist store
exec-once = wl-paste --type image --watch cliphist store
exec-once = sh -c 'systemctl --user start hyprpolkitagent.service 2>/dev/null || /usr/libexec/hyprpolkitagent 2>/dev/null || /usr/lib/polkit-gnome/polkit-gnome-authentication-agent-1 2>/dev/null || true'

# --- Look & Feel ---
general {{
    gaps_in = {gaps_in}
    gaps_out = {gaps_out}
    border_size = {border_size}
    col.active_border = rgba({a1}ee) rgba({a2}ee) 45deg
    col.inactive_border = rgba(595959aa)
    resize_on_border = true
    layout = dwindle
}}

decoration {{
    rounding = {rounding}
    active_opacity = 1.0
    inactive_opacity = 0.94

    shadow {{
        enabled = true
        range = 18
        render_power = 3
        color = rgba(00000077)
    }}

    blur {{
        enabled = true
        size = 7
        passes = 2
        new_optimizations = true
        vibrancy = 0.18
    }}
}}

animations {{
    enabled = true
    bezier = smooth, 0.22, 1, 0.36, 1
    bezier = quick, 0.15, 0, 0.1, 1
    animation = windows, 1, 5, smooth, popin 85%
    animation = windowsOut, 1, 4, quick, popin 85%
    animation = border, 1, 8, default
    animation = fade, 1, 5, smooth
    animation = workspaces, 1, 5, smooth, slide
}}

dwindle {{
    pseudotile = true
    preserve_split = true
}}

misc {{
    force_default_wallpaper = 0
    disable_hyprland_logo = true
}}

input {{
    kb_layout = us
    follow_mouse = 1
    touchpad {{
        natural_scroll = true
        tap-to-click = true
    }}
}}

# --- Keybindings ---
$mainMod = SUPER

bind = $mainMod, Q, exec, $terminal
bind = $mainMod, C, killactive,
bind = $mainMod, E, exec, $fileManager
bind = $mainMod, R, exec, $menu
bind = $mainMod, SPACE, exec, $menu
bind = $mainMod, V, togglefloating,
bind = $mainMod, F, fullscreen,
bind = $mainMod, P, pseudo,
bind = $mainMod, J, togglesplit,
bind = $mainMod SHIFT, V, exec, cliphist list | wofi --dmenu | cliphist decode | wl-copy
bind = $mainMod, M, exit,

# Focus & move windows
bind = $mainMod, left, movefocus, l
bind = $mainMod, right, movefocus, r
bind = $mainMod, up, movefocus, u
bind = $mainMod, down, movefocus, d
bind = $mainMod SHIFT, left, movewindow, l
bind = $mainMod SHIFT, right, movewindow, r
bind = $mainMod SHIFT, up, movewindow, u
bind = $mainMod SHIFT, down, movewindow, d

# Workspaces 1..10
bind = $mainMod, 1, workspace, 1
bind = $mainMod, 2, workspace, 2
bind = $mainMod, 3, workspace, 3
bind = $mainMod, 4, workspace, 4
bind = $mainMod, 5, workspace, 5
bind = $mainMod, 6, workspace, 6
bind = $mainMod, 7, workspace, 7
bind = $mainMod, 8, workspace, 8
bind = $mainMod, 9, workspace, 9
bind = $mainMod, 0, workspace, 10

bind = $mainMod SHIFT, 1, movetoworkspace, 1
bind = $mainMod SHIFT, 2, movetoworkspace, 2
bind = $mainMod SHIFT, 3, movetoworkspace, 3
bind = $mainMod SHIFT, 4, movetoworkspace, 4
bind = $mainMod SHIFT, 5, movetoworkspace, 5
bind = $mainMod SHIFT, 6, movetoworkspace, 6
bind = $mainMod SHIFT, 7, movetoworkspace, 7
bind = $mainMod SHIFT, 8, movetoworkspace, 8
bind = $mainMod SHIFT, 9, movetoworkspace, 9
bind = $mainMod SHIFT, 0, movetoworkspace, 10

# Mouse bindings
bindm = $mainMod, mouse:272, movewindow
bindm = $mainMod, mouse:273, resizewindow

# Media, brightness & screenshots
bindel = , XF86AudioRaiseVolume, exec, wpctl set-volume -l 1 @DEFAULT_AUDIO_SINK@ 5%+
bindel = , XF86AudioLowerVolume, exec, wpctl set-volume @DEFAULT_AUDIO_SINK@ 5%-
bindl = , XF86AudioMute, exec, wpctl set-mute @DEFAULT_AUDIO_SINK@ toggle
bindel = , XF86MonBrightnessUp, exec, brightnessctl set +5%
bindel = , XF86MonBrightnessDown, exec, brightnessctl set 5%-
bind = , Print, exec, grim -g "$(slurp)" - | wl-copy
"#,
            name = rice.name,
            nvidia_block = nvidia_block,
            gaps_in = rice.gaps_in,
            gaps_out = rice.gaps_out,
            border_size = rice.border_size,
            a1 = hex_no_hash(acc1),
            a2 = hex_no_hash(acc2),
            rounding = rice.rounding,
        );
        files.push(RiceFile {
            rel_path: "hypr/hyprland.conf".to_string(),
            content: hypr_conf.into_bytes(),
        });
    }

    // Waybar config.jsonc
    let bar_margin = if rice.bar_style == "floating" {
        "  \"margin-top\": 8,\n  \"margin-left\": 12,\n  \"margin-right\": 12,"
    } else if rice.bar_style == "island" {
        "  \"margin-top\": 6,\n  \"margin-left\": 160,\n  \"margin-right\": 160,"
    } else {
        "  \"margin-top\": 0,\n  \"margin-left\": 0,\n  \"margin-right\": 0,"
    };

    let waybar_cfg = format!(
        r#"// Generated by Hyprland Studio — {name}
{{
  "layer": "top",
  "position": "top",
  "height": 34,
{bar_margin}
  "spacing": 8,
  "modules-left": ["hyprland/workspaces", "hyprland/window"],
  "modules-center": ["clock"],
  "modules-right": ["pulseaudio", "network", "cpu", "memory", "battery", "tray"],

  "hyprland/workspaces": {{
    "format": "{{id}}",
    "on-click": "activate",
    "persistent-workspaces": {{ "*": 5 }}
  }},
  "hyprland/window": {{
    "max-length": 42,
    "separate-outputs": true
  }},
  "clock": {{
    "format": "󰥔  {{:%a %d %b  %H:%M}}",
    "tooltip-format": "<tt>{{calendar}}</tt>"
  }},
  "pulseaudio": {{
    "format": "󰕾  {{volume}}%",
    "format-muted": "󰝟  Muted",
    "on-click": "wpctl set-mute @DEFAULT_AUDIO_SINK@ toggle"
  }},
  "network": {{
    "format-wifi": "󰤨  {{essid}}",
    "format-ethernet": "󰈀  Wired",
    "format-disconnected": "󰤭  Offline"
  }},
  "cpu": {{
    "format": "󰻠  {{usage}}%"
  }},
  "memory": {{
    "format": "󰍛  {{percentage}}%"
  }},
  "battery": {{
    "format": "󰁹  {{capacity}}%",
    "format-charging": "󰂄  {{capacity}}%"
  }},
  "tray": {{
    "spacing": 8
  }}
}}
"#,
        name = rice.name,
        bar_margin = bar_margin,
    );
    files.push(RiceFile {
        rel_path: "waybar/config.jsonc".to_string(),
        content: waybar_cfg.into_bytes(),
    });

    // Waybar style.css
    let bar_radius = if rice.bar_style == "top" { 0 } else { 14 };
    let waybar_css = format!(
        r#"/* Generated by Hyprland Studio — {name} */
* {{
  font-family: "JetBrainsMono Nerd Font", "Inter", sans-serif;
  font-size: 13px;
  font-weight: 600;
  min-height: 0;
}}

window#waybar {{
  background: alpha({surface}, 0.86);
  color: #e9eef7;
  border: 1px solid alpha({acc1}, 0.28);
  border-radius: {bar_radius}px;
}}

#workspaces {{
  margin: 4px 6px;
  padding: 0 4px;
  background: alpha({bg}, 0.55);
  border-radius: 10px;
}}

#workspaces button {{
  padding: 2px 9px;
  margin: 2px;
  color: #97a3ba;
  border-radius: 8px;
  transition: all 0.2s ease;
}}

#workspaces button.active {{
  background: linear-gradient(135deg, {acc1}, {acc2});
  color: {bg};
}}

#clock, #pulseaudio, #network, #cpu, #memory, #battery, #tray, #window {{
  padding: 4px 11px;
  margin: 4px 2px;
  border-radius: 10px;
  background: alpha({bg}, 0.45);
}}

#clock {{
  color: {acc1};
}}

#pulseaudio {{
  color: {acc2};
}}
"#,
        name = rice.name,
        bg = bg,
        surface = surface,
        acc1 = acc1,
        acc2 = acc2,
        bar_radius = bar_radius,
    );
    files.push(RiceFile {
        rel_path: "waybar/style.css".to_string(),
        content: waybar_css.into_bytes(),
    });

    // Wofi config + style.css
    let wofi_cfg = format!(
        "# Generated by Hyprland Studio — {}\nshow=drun\nwidth=520\nheight=420\nallow_images=true\ninsensitive=true\nprompt=Search apps…\n",
        rice.name
    );
    let wofi_css = format!(
        r#"/* Generated by Hyprland Studio — {name} */
window {{
  background-color: alpha({surface}, 0.94);
  border: 2px solid {acc1};
  border-radius: {rounding}px;
  font-family: "JetBrainsMono Nerd Font", sans-serif;
  font-size: 14px;
}}

#input {{
  margin: 12px;
  padding: 10px 14px;
  border: 1px solid alpha({acc1}, 0.4);
  border-radius: 10px;
  background-color: {bg};
  color: #e9eef7;
}}

#inner-box {{
  margin: 6px 12px 12px 12px;
}}

#entry {{
  padding: 8px 12px;
  border-radius: 10px;
  color: #cbd5e1;
}}

#entry:selected {{
  background: linear-gradient(90deg, alpha({acc1}, 0.25), alpha({acc2}, 0.22));
  border-left: 3px solid {acc1};
  color: #ffffff;
}}
"#,
        name = rice.name,
        bg = bg,
        surface = surface,
        acc1 = acc1,
        acc2 = acc2,
        rounding = rice.rounding,
    );
    files.push(RiceFile {
        rel_path: "wofi/config".to_string(),
        content: wofi_cfg.into_bytes(),
    });
    files.push(RiceFile {
        rel_path: "wofi/style.css".to_string(),
        content: wofi_css.into_bytes(),
    });

    // Kitty config
    let kitty_conf = format!(
        r#"# Generated by Hyprland Studio — {name}
font_family      JetBrainsMono Nerd Font
font_size        13.0
window_padding_width 12
background_opacity 0.88
confirm_os_window_close 0
cursor_shape     beam
cursor_trail     1

background       {bg}
foreground       #e9eef7
cursor           {acc1}
selection_background {acc1}
selection_foreground {bg}
active_border_color  {acc1}
inactive_border_color {surface}

color0  {surface}
color1  #f38ba8
color2  #a6e3a1
color3  #f9e2af
color4  {acc1}
color5  {acc2}
color6  #94e2d5
color7  #bac2de
"#,
        name = rice.name,
        bg = bg,
        surface = surface,
        acc1 = acc1,
        acc2 = acc2,
    );
    files.push(RiceFile {
        rel_path: "kitty/kitty.conf".to_string(),
        content: kitty_conf.into_bytes(),
    });

    // SwayNC style
    let swaync_css = format!(
        r#"/* Generated by Hyprland Studio — {name} */
.notification {{
  background: alpha({surface}, 0.92);
  border: 1px solid alpha({acc1}, 0.45);
  border-radius: {rounding}px;
  color: #e9eef7;
  padding: 10px;
}}

.control-center {{
  background: alpha({bg}, 0.94);
  border: 1px solid alpha({acc1}, 0.35);
  border-radius: {rounding}px;
  color: #e9eef7;
}}
"#,
        name = rice.name,
        bg = bg,
        surface = surface,
        acc1 = acc1,
        rounding = rice.rounding,
    );
    files.push(RiceFile {
        rel_path: "swaync/style.css".to_string(),
        content: swaync_css.into_bytes(),
    });

    // Fastfetch config
    let fastfetch_cfg = format!(
        r#"{{
  "$schema": "https://github.com/fastfetch-cli/fastfetch/raw/dev/doc/json_schema.json",
  "logo": {{ "padding": {{ "top": 1, "left": 2 }} }},
  "display": {{ "separator": "  ➜  " }},
  "modules": [
    "title",
    "separator",
    {{ "type": "os", "key": "OS", "keyColor": "cyan" }},
    {{ "type": "kernel", "key": "Kernel", "keyColor": "cyan" }},
    {{ "type": "wm", "key": "WM", "keyColor": "magenta" }},
    {{ "type": "shell", "key": "Shell", "keyColor": "magenta" }},
    {{ "type": "terminal", "key": "Terminal", "keyColor": "blue" }},
    {{ "type": "cpu", "key": "CPU", "keyColor": "green" }},
    {{ "type": "gpu", "key": "GPU", "keyColor": "green" }},
    {{ "type": "memory", "key": "Memory", "keyColor": "yellow" }},
    {{ "type": "custom", "format": "Hyprland Studio · {name}" }},
    "break",
    "colors"
  ]
}}
"#,
        name = rice.name
    );
    files.push(RiceFile {
        rel_path: "fastfetch/config.jsonc".to_string(),
        content: fastfetch_cfg.into_bytes(),
    });

    files
}
