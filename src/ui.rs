#![allow(deprecated)] // GTK 4.10-compatible modal dialogs & FileChooser/MessageDialog patterns.
use crate::{
    animate,
    builtin_rices::{self, BuiltinRice},
    catalog::{self, GithubRice},
    distro::{self, DEPENDENCIES, Distro, SystemProfile},
    engine, preview,
};
use adw::prelude::*;
use gtk::{gdk, gio, glib};
use std::{
    cell::{Cell, RefCell},
    collections::{BTreeSet, HashMap},
    path::Path,
    rc::Rc,
    sync::mpsc,
};

const CSS: &str = include_str!("style.css");
const INSTALL_SCRIPT: &str = include_str!("../scripts/install.sh");
const COFFEE_SVG: &[u8] = include_bytes!("../assets/coffee.svg");
const GITHUB_SVG: &[u8] = include_bytes!("../assets/github.svg");

struct AppState {
    profile: SystemProfile,
    selected_distro: Cell<Distro>,
    github_rices: RefCell<Vec<GithubRice>>,
    selected_deps: RefCell<BTreeSet<String>>,
    include_nvidia: Cell<bool>,
    install_deps_with_builtin: Cell<bool>,
    toast_overlay: adw::ToastOverlay,
    window: adw::ApplicationWindow,
    // Refresh hooks for each page when distro or stars change
    refresh_overview: RefCell<Option<Rc<dyn Fn()>>>,
    refresh_github: RefCell<Option<Rc<dyn Fn()>>>,
    refresh_deps: RefCell<Option<Rc<dyn Fn()>>>,
    refresh_backups: RefCell<Option<Rc<dyn Fn()>>>,
}

impl AppState {
    fn toast(&self, msg: &str) {
        show_toast(&self.toast_overlay, msg);
    }

    fn refresh_all(&self) {
        let f1 = self.refresh_overview.borrow().clone();
        if let Some(f) = f1 {
            f();
        }
        let f2 = self.refresh_github.borrow().clone();
        if let Some(f) = f2 {
            f();
        }
        let f3 = self.refresh_deps.borrow().clone();
        if let Some(f) = f3 {
            f();
        }
        let f4 = self.refresh_backups.borrow().clone();
        if let Some(f) = f4 {
            f();
        }
    }
}

fn apply_app_theme() {
    let provider = gtk::CssProvider::new();
    provider.load_from_data(CSS);
    if let Some(display) = gdk::Display::default() {
        gtk::style_context_add_provider_for_display(
            &display,
            &provider,
            gtk::STYLE_PROVIDER_PRIORITY_USER + 1,
        );
    }
    adw::StyleManager::default().set_color_scheme(adw::ColorScheme::ForceDark);
}

pub fn run_gui() -> glib::ExitCode {
    let app = adw::Application::builder()
        .application_id("io.github.hyprlandstudio.App")
        .build();

    app.connect_startup(|_| apply_app_theme());
    app.connect_activate(build_ui);
    app.run_with_args::<&str>(&[])
}

struct MainWindowHandles {
    window: adw::ApplicationWindow,
    #[cfg(test)]
    stack: gtk::Stack,
    brand_title: gtk::Label,
    brand_sub: gtk::Label,
    #[cfg(test)]
    state: Rc<AppState>,
    #[cfg(test)]
    distro_dropdown: gtk::DropDown,
    #[cfg(test)]
    theme_btn: gtk::ToggleButton,
}

fn build_ui(app: &adw::Application) {
    if let Some(existing) = app.active_window() {
        existing.present();
        return;
    }

    let handles = build_main_window(app);
    let window = handles.window;
    let brand_title = handles.brand_title;
    let brand_sub = handles.brand_sub;

    // Play the frameless, transparent animated orbital logo BEFORE presenting
    // the main window, then animate the in-app brand wordmark & subtitle.
    animate::show_frameless_splash(app, move || {
        window.present();
        animate::animate_brand_text(&brand_title, &brand_sub);
    });
}

fn build_main_window(app: &adw::Application) -> MainWindowHandles {

    let profile = distro::detect_system();
    let initial_distro = profile.distro;
    let initial_nvidia = profile.has_nvidia;

    // Pre-select missing core dependencies
    let mut initial_deps = BTreeSet::new();
    for dep in distro::core_dep_ids() {
        if !distro::is_dep_installed(dep) {
            initial_deps.insert(dep.to_string());
        }
    }
    if initial_deps.is_empty() {
        for dep in distro::core_dep_ids() {
            initial_deps.insert(dep.to_string());
        }
    }

    let toast_overlay = adw::ToastOverlay::new();
    let window = adw::ApplicationWindow::builder()
        .application(app)
        .title("Hyprland Studio — Universal Multi-Distro Ricing")
        .default_width(1140)
        .default_height(760)
        .build();
    window.add_css_class("hyprland-studio");
    window.add_css_class("cosmic");

    let state = Rc::new(AppState {
        profile,
        selected_distro: Cell::new(initial_distro),
        github_rices: RefCell::new(catalog::load_github_rices()),
        selected_deps: RefCell::new(initial_deps),
        include_nvidia: Cell::new(initial_nvidia),
        install_deps_with_builtin: Cell::new(true),
        toast_overlay: toast_overlay.clone(),
        window: window.clone(),
        refresh_overview: RefCell::new(None),
        refresh_github: RefCell::new(None),
        refresh_deps: RefCell::new(None),
        refresh_backups: RefCell::new(None),
    });

    let root = gtk::Box::new(gtk::Orientation::Vertical, 0);

    // Header Bar (empty center title widget so the left brand mark owns the title cleanly)
    let header = adw::HeaderBar::new();
    header.set_title_widget(Some(&gtk::Box::new(gtk::Orientation::Horizontal, 0)));
    let brand_box = gtk::Box::new(gtk::Orientation::Horizontal, 12);
    let anim_logo = animate::animated_header_logo(36);
    brand_box.append(&anim_logo);
    let brand_col = gtk::Box::new(gtk::Orientation::Vertical, 0);
    brand_col.set_valign(gtk::Align::Center);
    let brand_title = gtk::Label::new(Some("Hyprland Studio"));
    brand_title.add_css_class("brand-title");
    brand_title.set_xalign(0.0);
    let brand_sub = gtk::Label::new(Some("Multi-distro Hyprland setup and rices"));
    brand_sub.add_css_class("caption");
    brand_sub.set_xalign(0.0);
    brand_col.append(&brand_title);
    brand_col.append(&brand_sub);
    brand_box.append(&brand_col);
    // Clicking the live logo replays the brand typing animation
    {
        let click = gtk::GestureClick::new();
        let t = brand_title.clone();
        let s = brand_sub.clone();
        click.connect_pressed(move |_, _, _, _| animate::animate_brand_text(&t, &s));
        anim_logo.add_controller(click);
    }
    header.pack_start(&brand_box);

    // Distro Selector in Header
    let distro_labels: Vec<&str> = Distro::ALL.iter().map(|d| d.display_name()).collect();
    let distro_dropdown = gtk::DropDown::from_strings(&distro_labels);
    if let Some(pos) = Distro::ALL.iter().position(|&d| d == initial_distro) {
        distro_dropdown.set_selected(pos as u32);
    }
    distro_dropdown.set_tooltip_text(Some("Select target Linux distribution (auto-detected by default)"));
    {
        let state = state.clone();
        distro_dropdown.connect_selected_notify(move |dd| {
            let idx = dd.selected() as usize;
            if let Some(&d) = Distro::ALL.get(idx) {
                state.selected_distro.set(d);
                state.refresh_all();
                state.toast(&format!("Target distro switched to {}", d.display_name()));
            }
        });
    }

    let distro_wrap = gtk::Box::new(gtk::Orientation::Horizontal, 6);
    distro_wrap.set_valign(gtk::Align::Center);
    distro_dropdown.set_valign(gtk::Align::Center);
    let distro_lbl = gtk::Label::new(Some("Distro:"));
    distro_lbl.add_css_class("caption");
    distro_wrap.append(&distro_lbl);
    distro_wrap.append(&distro_dropdown);
    header.pack_end(&distro_wrap);

    // Theme Switcher
    let theme_btn = gtk::ToggleButton::with_label("Light");
    theme_btn.set_valign(gtk::Align::Center);
    theme_btn.set_tooltip_text(Some("Toggle dark and light theme"));
    {
        let window = window.clone();
        theme_btn.connect_toggled(move |btn| {
            if btn.is_active() {
                window.remove_css_class("cosmic");
                window.add_css_class("daylight");
                adw::StyleManager::default().set_color_scheme(adw::ColorScheme::ForceLight);
                btn.set_label("Dark");
            } else {
                window.remove_css_class("daylight");
                window.add_css_class("cosmic");
                adw::StyleManager::default().set_color_scheme(adw::ColorScheme::ForceDark);
                btn.set_label("Light");
            }
        });
    }
    header.pack_end(&theme_btn);

    // Settings Gear Icon (Click sound Mute/Volume + Window Opacity slider)
    let settings_gear = animate::install_settings_gear(&window);
    header.pack_end(&settings_gear);

    root.append(&header);

    // Main Split: Sidebar + Stack
    let body = gtk::Box::new(gtk::Orientation::Horizontal, 16);
    body.set_margin_start(16);
    body.set_margin_end(16);
    body.set_margin_top(10);
    body.set_margin_bottom(16);
    body.set_vexpand(true);

    let stack = gtk::Stack::new();
    stack.set_transition_type(gtk::StackTransitionType::Crossfade);
    stack.set_transition_duration(180);
    stack.set_hexpand(true);
    stack.set_vexpand(true);

    let sidebar_col = gtk::Box::new(gtk::Orientation::Vertical, 10);
    sidebar_col.set_width_request(248);

    let sidebar = gtk::StackSidebar::new();
    sidebar.set_stack(&stack);
    sidebar.set_widget_name("hyprland-studio-sidebar");
    sidebar.set_vexpand(true);
    sidebar_col.append(&sidebar);

    // Sidebar Quick Status Card
    let status_card = gtk::Box::new(gtk::Orientation::Vertical, 6);
    status_card.add_css_class("glass-card");
    status_card.add_css_class("compact-card");
    status_card.set_margin_top(2);
    status_card.set_margin_bottom(2);
    let status_inner = gtk::Box::new(gtk::Orientation::Vertical, 5);
    let detected_lbl = gtk::Label::new(Some(&format!("Detected: {}", state.profile.pretty_name)));
    detected_lbl.add_css_class("caption");
    detected_lbl.set_wrap(true);
    detected_lbl.set_xalign(0.0);
    let hypr_lbl = gtk::Label::new(Some(
        state
            .profile
            .hyprland_version
            .as_deref()
            .unwrap_or("Hyprland: not installed yet"),
    ));
    hypr_lbl.add_css_class("caption");
    hypr_lbl.set_wrap(true);
    hypr_lbl.set_xalign(0.0);
    let session_lbl = gtk::Label::new(Some(if state.profile.in_hyprland_session {
        "Live Hyprland session"
    } else {
        "Outside Hyprland session"
    }));
    session_lbl.add_css_class(if state.profile.in_hyprland_session {
        "ok-pill"
    } else {
        "tag-chip"
    });
    session_lbl.set_halign(gtk::Align::Start);
    status_inner.append(&detected_lbl);
    status_inner.append(&hypr_lbl);
    status_inner.append(&session_lbl);
    status_card.append(&status_inner);
    sidebar_col.append(&status_card);

    body.append(&sidebar_col);
    body.append(&stack);

    // Build all 7 pages
    let overview_page = build_overview_page(state.clone(), stack.clone(), distro_dropdown.clone());
    let github_page = build_github_page(state.clone());
    let builtin_page = build_builtin_page(state.clone());
    let deps_page = build_deps_page(state.clone());
    let backups_page = build_backups_page(state.clone());
    let instructions_page = build_instructions_page(state.clone(), stack.clone());
    let instructions_with_backdrop = animate::faded_logo_backdrop(&instructions_page);
    let about_page = build_about_page(state.clone());

    stack.add_titled(
        &instructions_with_backdrop,
        Some("instructions"),
        "Instructions & guide",
    );
    stack.add_titled(&overview_page, Some("overview"), "Overview");
    let github_count = state.github_rices.borrow().len();
    stack.add_titled(
        &github_page,
        Some("github"),
        &format!("GitHub rices ({github_count})"),
    );
    stack.add_titled(
        &builtin_page,
        Some("builtin"),
        &format!("Instant rices ({})", builtin_rices::BUILTIN_RICES.len()),
    );
    stack.add_titled(&deps_page, Some("deps"), "Universal deps");
    stack.add_titled(&backups_page, Some("backups"), "Backups & rollback");
    stack.add_titled(&about_page, Some("about"), "About");

    root.append(&body);
    toast_overlay.set_child(Some(&root));
    window.set_content(Some(&toast_overlay));
    MainWindowHandles {
        window,
        #[cfg(test)]
        stack,
        brand_title,
        brand_sub,
        #[cfg(test)]
        state,
        #[cfg(test)]
        distro_dropdown,
        #[cfg(test)]
        theme_btn,
    }
}

fn build_overview_page(
    state: Rc<AppState>,
    stack: gtk::Stack,
    distro_dropdown: gtk::DropDown,
) -> gtk::ScrolledWindow {
    let scroller = scrolled_page();
    let container = padded_vbox(8, 16);

    let dynamic_box = gtk::Box::new(gtk::Orientation::Vertical, 16);
    container.append(&dynamic_box);

    let rebuild: Rc<dyn Fn()> = {
        let state = state.clone();
        let dynamic_box = dynamic_box.clone();
        let stack = stack.clone();
        let distro_dropdown = distro_dropdown.clone();
        Rc::new(move || {
            clear_box(&dynamic_box);
            let target = state.selected_distro.get();
            let core_ids = distro::core_dep_ids();
            let installed_count = core_ids.iter().filter(|d| distro::is_dep_installed(d)).count();
            let total_core = core_ids.len();
            let missing_core: Vec<String> = core_ids
                .iter()
                .filter(|d| !distro::is_dep_installed(d))
                .map(|s| (*s).to_string())
                .collect();

            // HERO CARD
            let hero = gtk::Box::new(gtk::Orientation::Vertical, 12);
            hero.add_css_class("hero-card");

            let top_row = gtk::Box::new(gtk::Orientation::Horizontal, 10);
            let title = gtk::Label::new(Some("Hyprland setup across 11 Linux distros"));
            title.add_css_class("hero-title");
            title.set_xalign(0.0);
            title.set_hexpand(true);
            title.set_wrap(true);

            let tier_pill = gtk::Label::new(Some(target.support_tier().label()));
            tier_pill.add_css_class(match target.support_tier() {
                distro::SupportTier::Primary => "ok-pill",
                distro::SupportTier::Experimental => "warn-pill",
            });
            tier_pill.set_valign(gtk::Align::Center);
            top_row.append(&title);
            top_row.append(&tier_pill);
            hero.append(&top_row);

            let sub = gtk::Label::new(Some(&format!(
                "Active Target: {} ({})  ·  {}",
                target.display_name(),
                target.package_manager(),
                target.wiki_note()
            )));
            sub.add_css_class("dim-label");
            sub.set_wrap(true);
            sub.set_xalign(0.0);
            hero.append(&sub);

            if target.is_experimental() {
                let exp = gtk::Label::new(Some(&format!(
                    "Experimental: {} support is best-effort. Hyprland Studio is developed and tested on Arch Linux; commands for other distros may need manual adjustment.",
                    target.short_name()
                )));
                exp.add_css_class("warn-pill");
                exp.set_wrap(true);
                exp.set_xalign(0.0);
                hero.append(&exp);
            }

            // Readiness bar
            let prog_row = gtk::Box::new(gtk::Orientation::Horizontal, 12);
            let prog = gtk::ProgressBar::new();
            prog.set_fraction(installed_count as f64 / total_core.max(1) as f64);
            prog.set_hexpand(true);
            prog.set_valign(gtk::Align::Center);
            let prog_lbl = gtk::Label::new(Some(&format!(
                "{installed_count}/{total_core} core Hyprland tools ready"
            )));
            prog_lbl.add_css_class(if missing_core.is_empty() {
                "ok-pill"
            } else {
                "warn-pill"
            });
            prog_row.append(&prog);
            prog_row.append(&prog_lbl);
            hero.append(&prog_row);

            // NVIDIA Banner if detected
            if state.profile.has_nvidia {
                let nv_box = gtk::Box::new(gtk::Orientation::Horizontal, 10);
                nv_box.add_css_class("warn-banner");
                let nv_lbl = gtk::Label::new(Some(
                    "NVIDIA GPU detected — Hyprland Studio automatically appends official Hyprland NVIDIA Wayland env vars to built-in rices and NixOS modules.",
                ));
                nv_lbl.set_wrap(true);
                nv_lbl.set_xalign(0.0);
                nv_lbl.set_hexpand(true);
                nv_box.append(&nv_lbl);
                hero.append(&nv_box);
            }

            // Hero CTA Buttons
            let cta_row = gtk::Box::new(gtk::Orientation::Horizontal, 10);
            let install_core_btn = gtk::Button::with_label(&if missing_core.is_empty() {
                format!("Reinstall / Verify Core Stack ({})", target.short_name())
            } else {
                format!(
                    "Install {} missing core packages ({})",
                    missing_core.len(),
                    target.short_name()
                )
            });
            install_core_btn.add_css_class("suggested-action");
            {
                let state = state.clone();
                let deps_to_install = if missing_core.is_empty() {
                    core_ids.iter().map(|s| (*s).to_string()).collect::<Vec<_>>()
                } else {
                    missing_core.clone()
                };
                install_core_btn.connect_clicked(move |_| {
                    let d = state.selected_distro.get();
                    let plan = distro::build_install_plan(
                        d,
                        &deps_to_install,
                        state.profile.aur_helper.as_deref(),
                    );
                    let script = format!(
                        "#!/usr/bin/env bash\nset -euo pipefail\n# Hyprland Studio Core Hyprland Stack ({})\n{}\n",
                        d.display_name(),
                        plan.combined_shell()
                    );
                    show_script_review_dialog(
                        state.clone(),
                        &format!("Install Core Hyprland Stack ({})", d.display_name()),
                        "Hyprland Studio will run the reviewed package manager commands below in your terminal.",
                        &script,
                        false,
                        d,
                        &[],
                    );
                });
            }

            let explore_gh_btn = gtk::Button::with_label(&format!(
                "Browse {} GitHub rices",
                state.github_rices.borrow().len()
            ));
            explore_gh_btn.add_css_class("cyan-btn");
            {
                let stack = stack.clone();
                explore_gh_btn.connect_clicked(move |_| stack.set_visible_child_name("github"));
            }

            let instant_btn = gtk::Button::with_label("Instant offline rices");
            {
                let stack = stack.clone();
                instant_btn.connect_clicked(move |_| stack.set_visible_child_name("builtin"));
            }

            cta_row.append(&install_core_btn);
            cta_row.append(&explore_gh_btn);
            cta_row.append(&instant_btn);
            hero.append(&cta_row);
            dynamic_box.append(&hero);

            // UNIVERSAL DISTRO MATRIX STRIP
            let distro_card = gtk::Box::new(gtk::Orientation::Vertical, 10);
            distro_card.add_css_class("glass-card");
            let d_title = gtk::Label::new(Some("Target distribution — preview any package manager"));
            d_title.add_css_class("section-title");
            d_title.set_xalign(0.0);
            distro_card.append(&d_title);

            let flow = gtk::FlowBox::new();
            flow.set_selection_mode(gtk::SelectionMode::None);
            flow.set_row_spacing(8);
            flow.set_column_spacing(8);
            flow.set_max_children_per_line(6);

            for (idx, &d) in Distro::ALL.iter().enumerate() {
                let chip = gtk::Button::with_label(&format!(
                    "{} · {}",
                    d.short_name(),
                    d.package_manager().split('/').next().unwrap_or("").trim()
                ));
                chip.add_css_class("filter-chip");
                if d == target {
                    chip.add_css_class("cyan-btn");
                }
                let dd = distro_dropdown.clone();
                chip.connect_clicked(move |_| {
                    let dd = dd.clone();
                    glib::idle_add_local_once(move || {
                        dd.set_selected(idx as u32);
                    });
                });
                flow.insert(&chip, -1);
            }
            distro_card.append(&flow);
            dynamic_box.append(&distro_card);

            // SPOTLIGHT TOP RICES (compact horizontal cards matching GitHub Top Rices)
            let rices = state.github_rices.borrow().clone();
            let spot_head = gtk::Box::new(gtk::Orientation::Horizontal, 10);
            let spot_lbl = gtk::Label::new(Some("Featured GitHub rices"));
            spot_lbl.add_css_class("section-title");
            spot_lbl.set_xalign(0.0);
            spot_lbl.set_hexpand(true);

            let see_all_btn = gtk::Button::with_label(&format!("View all {} →", rices.len()));
            {
                let stack = stack.clone();
                see_all_btn.connect_clicked(move |_| stack.set_visible_child_name("github"));
            }
            spot_head.append(&spot_lbl);
            spot_head.append(&see_all_btn);
            dynamic_box.append(&spot_head);

            let spot_list = gtk::Box::new(gtk::Orientation::Vertical, 12);
            for rice in rices.iter().take(3) {
                spot_list.append(&build_compact_spotlight_card(state.clone(), rice, target));
            }
            dynamic_box.append(&spot_list);
        })
    };

    *state.refresh_overview.borrow_mut() = Some(rebuild.clone());
    rebuild();

    scroller.set_child(Some(&container));
    scroller
}

fn build_compact_spotlight_card(
    state: Rc<AppState>,
    rice: &GithubRice,
    distro: Distro,
) -> gtk::Box {
    let card = gtk::Box::new(gtk::Orientation::Horizontal, 0);
    card.add_css_class("glass-card");

    let inner = gtk::Box::new(gtk::Orientation::Horizontal, 16);
    inner.set_hexpand(true);

    // Compact left preview thumbnail (matching GitHub Top Rices)
    let left_col = gtk::Box::new(gtk::Orientation::Vertical, 6);
    left_col.set_valign(gtk::Align::Center);
    let thumb = build_live_repo_thumbnail(state.clone(), rice, 224, 130);
    left_col.append(&thumb);
    let repo_lbl = gtk::Label::new(Some(&rice.repo));
    repo_lbl.add_css_class("caption");
    repo_lbl.add_css_class("mono-code");
    repo_lbl.set_xalign(0.0);
    left_col.append(&repo_lbl);
    inner.append(&left_col);

    // Right info & sleek compact actions
    let right_col = gtk::Box::new(gtk::Orientation::Vertical, 8);
    right_col.set_hexpand(true);
    right_col.set_valign(gtk::Align::Center);

    let head = gtk::Box::new(gtk::Orientation::Horizontal, 8);
    let name = gtk::Label::new(Some(&rice.name));
    name.add_css_class("card-title");
    name.set_xalign(0.0);
    name.set_hexpand(true);
    name.set_ellipsize(gtk::pango::EllipsizeMode::End);

    let stars = gtk::Label::new(Some(&format!("{} stars", rice.formatted_stars())));
    stars.add_css_class("star-pill");

    let engine_pill = gtk::Label::new(Some(&rice.shell_engine));
    engine_pill.add_css_class("cyan-pill");

    let compat_pill = gtk::Label::new(Some(&rice.compat_label(distro)));
    compat_pill.add_css_class(if rice.supports_distro_natively(distro) {
        "ok-pill"
    } else {
        "violet-pill"
    });

    head.append(&name);
    if rice.archived {
        let arch_pill = gtk::Label::new(Some("Archived"));
        arch_pill.add_css_class("warn-pill");
        head.append(&arch_pill);
    }
    if rice.legacy_conf {
        let old = gtk::Label::new(Some("Old .conf only"));
        old.add_css_class("warn-pill");
        old.set_tooltip_text(Some("Hyprland 0.57 and newer ignore hyprland.conf, so this rice will not show there."));
        head.append(&old);
    }
    head.append(&stars);
    head.append(&engine_pill);
    head.append(&compat_pill);
    right_col.append(&head);

    let tag = gtk::Label::new(Some(&rice.tagline));
    tag.add_css_class("dim-label");
    tag.set_wrap(true);
    tag.set_xalign(0.0);
    right_col.append(&tag);

    let btns = gtk::Box::new(gtk::Orientation::Horizontal, 8);
    btns.set_margin_top(4);

    let btn = gtk::Button::with_label(rice.install_kind(distro).action());
    btn.add_css_class("suggested-action");
    {
        let state = state.clone();
        let rice = rice.clone();
        btn.connect_clicked(move |_| {
            let script = rice.build_install_script(
                distro,
                state.profile.aur_helper.as_deref(),
                true,
            );
            show_script_review_dialog(
                state.clone(),
                &format!("{} — {}", rice.install_kind(distro).action(), rice.name),
                "Click Start. A terminal opens and takes you through these steps:",
                &script,
                true,
                distro,
                &rice.install_steps(distro),
            );
        });
    }

    let preview_btn = gtk::Button::with_label("Preview Repo");
    preview_btn.add_css_class("cyan-btn");
    {
        let state = state.clone();
        let rice = rice.clone();
        preview_btn.connect_clicked(move |_| show_repo_preview_dialog(state.clone(), rice.clone()));
    }

    let gh_btn = gtk::Button::with_label("GitHub ↗");
    {
        let url = rice.github_url();
        let toast_overlay = state.toast_overlay.clone();
        gh_btn.connect_clicked(move |_| {
            open_external_url(&url, &toast_overlay);
        });
    }

    btns.append(&btn);
    btns.append(&preview_btn);
    btns.append(&gh_btn);
    right_col.append(&btns);

    inner.append(&right_col);
    card.append(&inner);
    card
}

fn build_github_page(state: Rc<AppState>) -> gtk::ScrolledWindow {
    let scroller = scrolled_page();
    let container = padded_vbox(8, 14);

    // Header + Controls
    let top = gtk::Box::new(gtk::Orientation::Horizontal, 10);
    let heading = gtk::Label::new(Some("Most Starred & Popular Hyprland Configs on GitHub"));
    heading.add_css_class("section-title");
    heading.set_xalign(0.0);
    heading.set_hexpand(true);

    let refresh_stars_btn = gtk::Button::with_label("Refresh stars");
    refresh_stars_btn.set_tooltip_text(Some("Fetch live star counts from GitHub API"));
    top.append(&heading);
    top.append(&refresh_stars_btn);
    container.append(&top);

    let controls = gtk::Box::new(gtk::Orientation::Horizontal, 10);
    let search = gtk::SearchEntry::new();
    search.set_placeholder_text(Some("Search rices"));
    search.set_hexpand(true);

    let sort_dd = gtk::DropDown::from_strings(&[
        "Sort: Most Stars",
        "Sort: Compatible First",
        "Sort: Name A–Z",
    ]);
    controls.append(&search);
    controls.append(&sort_dd);
    container.append(&controls);

    // Filter Chips
    let categories = [
        "All",
        "Most Starred",
        "Quickshell",
        "Waybar",
        "AGS / Fabric",
        "Multi-Distro",
        "NixOS Flake",
        "Material You",
        "Minimal",
    ];
    let active_tag = Rc::new(RefCell::new("All".to_string()));
    let chip_flow = gtk::FlowBox::new();
    chip_flow.set_selection_mode(gtk::SelectionMode::None);
    chip_flow.set_row_spacing(6);
    chip_flow.set_column_spacing(6);
    chip_flow.set_max_children_per_line(9);

    let cards_box = gtk::Box::new(gtk::Orientation::Vertical, 12);
    let count_lbl = gtk::Label::new(None);
    count_lbl.add_css_class("caption");
    count_lbl.set_xalign(0.0);

    let render_list: Rc<dyn Fn()> = {
        let state = state.clone();
        let search = search.clone();
        let sort_dd = sort_dd.clone();
        let active_tag = active_tag.clone();
        let cards_box = cards_box.clone();
        let count_lbl = count_lbl.clone();

        Rc::new(move || {
            clear_box(&cards_box);
            let target = state.selected_distro.get();
            let q = search.text().to_string().to_ascii_lowercase();
            let tag = active_tag.borrow().clone();
            let mut rices = state.github_rices.borrow().clone();

            rices.retain(|r| {
                let tag_ok = tag == "All" || r.tags.iter().any(|t| t == &tag);
                let q_ok = q.is_empty()
                    || r.name.to_ascii_lowercase().contains(&q)
                    || r.author.to_ascii_lowercase().contains(&q)
                    || r.repo.to_ascii_lowercase().contains(&q)
                    || r.tagline.to_ascii_lowercase().contains(&q)
                    || r.shell_engine.to_ascii_lowercase().contains(&q)
                    || r.tags.iter().any(|t| t.to_ascii_lowercase().contains(&q));
                tag_ok && q_ok
            });

            match sort_dd.selected() {
                1 => rices.sort_by(|a, b| {
                    b.supports_distro_natively(target)
                        .cmp(&a.supports_distro_natively(target))
                        .then_with(|| b.stars.cmp(&a.stars))
                }),
                2 => rices.sort_by_key(|r| r.name.to_lowercase()),
                _ => rices.sort_by_key(|r| std::cmp::Reverse(r.stars)),
            }

            count_lbl.set_text(&format!(
                "Showing {} of {} curated GitHub Hyprland projects · Target: {}",
                rices.len(),
                state.github_rices.borrow().len(),
                target.display_name()
            ));

            for rice in &rices {
                cards_box.append(&build_github_rice_card(state.clone(), rice, target));
            }
        })
    };

    let mut first_chip: Option<gtk::ToggleButton> = None;
    for cat in categories {
        let btn = gtk::ToggleButton::with_label(cat);
        btn.add_css_class("filter-chip");
        if let Some(ref group_btn) = first_chip {
            btn.set_group(Some(group_btn));
        } else {
            btn.set_active(true);
            first_chip = Some(btn.clone());
        }
        let active_tag = active_tag.clone();
        let render_list = render_list.clone();
        btn.connect_toggled(move |b| {
            if b.is_active() {
                *active_tag.borrow_mut() = cat.to_string();
                render_list();
            }
        });
        chip_flow.insert(&btn, -1);
    }

    {
        let render_list = render_list.clone();
        search.connect_search_changed(move |_| render_list());
    }
    {
        let render_list = render_list.clone();
        sort_dd.connect_selected_notify(move |_| render_list());
    }
    {
        let state = state.clone();
        let render_list = render_list.clone();
        let btn_clone = refresh_stars_btn.clone();
        refresh_stars_btn.connect_clicked(move |_| {
            btn_clone.set_sensitive(false);
            btn_clone.set_label("Fetching GitHub API…");
            let rices_snapshot = state.github_rices.borrow().clone();
            let (tx, rx) = mpsc::channel::<HashMap<String, u64>>();
            std::thread::spawn(move || {
                let map = catalog::fetch_live_stars(&rices_snapshot);
                let _ = tx.send(map);
            });
            let state = state.clone();
            let render_list = render_list.clone();
            let btn_done = btn_clone.clone();
            glib::timeout_add_local(std::time::Duration::from_millis(120), move || {
                match rx.try_recv() {
                    Ok(map) => {
                        btn_done.set_sensitive(true);
                        btn_done.set_label("Refresh stars");
                        if map.is_empty() {
                            state.toast("Could not reach GitHub API (offline or rate-limited) — using bundled star counts.");
                        } else {
                            let count = map.len();
                            for r in state.github_rices.borrow_mut().iter_mut() {
                                if let Some(&s) = map.get(&r.id) {
                                    r.stars = s;
                                }
                            }
                            render_list();
                            state.toast(&format!("Updated GitHub stars for {count} projects"));
                        }
                        glib::ControlFlow::Break
                    }
                    Err(mpsc::TryRecvError::Empty) => glib::ControlFlow::Continue,
                    Err(mpsc::TryRecvError::Disconnected) => {
                        btn_done.set_sensitive(true);
                        btn_done.set_label("Refresh stars");
                        glib::ControlFlow::Break
                    }
                }
            });
        });
    }

    container.append(&chip_flow);
    container.append(&count_lbl);
    container.append(&cards_box);

    *state.refresh_github.borrow_mut() = Some(render_list.clone());
    render_list();

    scroller.set_child(Some(&container));
    scroller
}

fn build_github_rice_card(state: Rc<AppState>, rice: &GithubRice, distro: Distro) -> gtk::Box {
    let card = gtk::Box::new(gtk::Orientation::Horizontal, 16);
    card.add_css_class("glass-card");
    card.set_margin_start(2);
    card.set_margin_end(2);

    let inner = gtk::Box::new(gtk::Orientation::Horizontal, 16);
    inner.set_hexpand(true);

    // Left live screenshot thumbnail (Cairo mockup placeholder -> crossfades to real GitHub screenshot)
    let left_col = gtk::Box::new(gtk::Orientation::Vertical, 8);
    let thumb = build_live_repo_thumbnail(state.clone(), rice, 244, 146);
    thumb.set_hexpand(false);
    left_col.append(&thumb);

    let repo_lbl = gtk::Label::new(Some(&rice.repo));
    repo_lbl.add_css_class("caption");
    repo_lbl.add_css_class("mono-code");
    repo_lbl.set_xalign(0.0);
    left_col.append(&repo_lbl);
    inner.append(&left_col);

    // Right info & actions
    let right_col = gtk::Box::new(gtk::Orientation::Vertical, 8);
    right_col.set_hexpand(true);

    let header_row = gtk::Box::new(gtk::Orientation::Horizontal, 8);
    let title = gtk::Label::new(Some(&rice.name));
    title.add_css_class("card-title");
    title.set_xalign(0.0);
    title.set_hexpand(true);

    let stars_pill = gtk::Label::new(Some(&format!("{} stars", rice.formatted_stars())));
    stars_pill.add_css_class("star-pill");

    let engine_pill = gtk::Label::new(Some(&rice.shell_engine));
    engine_pill.add_css_class("cyan-pill");

    let compat_pill = gtk::Label::new(Some(&rice.compat_label(distro)));
    compat_pill.add_css_class(if rice.supports_distro_natively(distro) {
        "ok-pill"
    } else {
        "violet-pill"
    });

    header_row.append(&title);
    if rice.archived {
        let archived_pill = gtk::Label::new(Some("Archived"));
        archived_pill.add_css_class("warn-pill");
        archived_pill.set_tooltip_text(Some(
            "The upstream repository is archived and no longer maintained.",
        ));
        header_row.append(&archived_pill);
    }
    if rice.legacy_conf {
        let old = gtk::Label::new(Some("Old .conf only"));
        old.add_css_class("warn-pill");
        old.set_tooltip_text(Some("Hyprland 0.57 and newer ignore hyprland.conf, so this rice will not show there."));
        header_row.append(&old);
    }
    header_row.append(&stars_pill);
    header_row.append(&engine_pill);
    header_row.append(&compat_pill);
    right_col.append(&header_row);

    let desc = gtk::Label::new(Some(&rice.description));
    desc.add_css_class("dim-label");
    desc.set_wrap(true);
    desc.set_xalign(0.0);
    right_col.append(&desc);

    // Highlights
    let hi_box = gtk::Box::new(gtk::Orientation::Vertical, 2);
    for h in &rice.highlights {
        let l = gtk::Label::new(Some(&format!("  • {h}")));
        l.add_css_class("caption");
        l.set_xalign(0.0);
        l.set_wrap(true);
        hi_box.append(&l);
    }
    right_col.append(&hi_box);

    // Tags + Native distros (wrapping FlowBox so cards never overflow horizontally)
    let tags_flow = gtk::FlowBox::new();
    tags_flow.set_selection_mode(gtk::SelectionMode::None);
    tags_flow.set_row_spacing(4);
    tags_flow.set_column_spacing(6);
    tags_flow.set_max_children_per_line(8);
    for t in &rice.tags {
        let chip = gtk::Label::new(Some(t));
        chip.add_css_class("tag-chip");
        tags_flow.insert(&chip, -1);
    }
    let dist_str = format!("Native: {}", rice.native_distros.join(", "));
    let dist_lbl = gtk::Label::new(Some(&dist_str));
    dist_lbl.add_css_class("caption");
    tags_flow.insert(&dist_lbl, -1);
    right_col.append(&tags_flow);

    // Action Buttons
    let actions = gtk::Box::new(gtk::Orientation::Horizontal, 8);
    actions.set_margin_top(4);

    let one_click_btn = gtk::Button::with_label(rice.install_kind(distro).action());
    one_click_btn.add_css_class("suggested-action");
    {
        let state = state.clone();
        let rice = rice.clone();
        one_click_btn.connect_clicked(move |_| {
            let d = state.selected_distro.get();
            let script = rice.build_install_script(d, state.profile.aur_helper.as_deref(), true);
            show_script_review_dialog(
                state.clone(),
                &format!("{} — {}", rice.install_kind(d).action(), rice.name),
                "Click Start. A terminal opens and takes you through these steps:",
                &script,
                true,
                d,
                &rice.install_steps(d),
            );
        });
    }

    let preview_repo_btn = gtk::Button::with_label("Preview Repo");
    preview_repo_btn.add_css_class("cyan-btn");
    {
        let state = state.clone();
        let rice = rice.clone();
        preview_repo_btn.connect_clicked(move |_| {
            show_repo_preview_dialog(state.clone(), rice.clone());
        });
    }

    let copy_btn = gtk::Button::with_label("Copy Install Plan");
    {
        let state = state.clone();
        let rice = rice.clone();
        copy_btn.connect_clicked(move |_| {
            let d = state.selected_distro.get();
            let script = rice.build_install_script(d, state.profile.aur_helper.as_deref(), true);
            copy_to_clipboard(&script);
            state.toast(&format!("Copied {} install script for {}", rice.name, d.short_name()));
        });
    }

    let open_btn = gtk::Button::with_label("GitHub ↗");
    {
        let url = rice.github_url();
        let toast_overlay = state.toast_overlay.clone();
        open_btn.connect_clicked(move |_| {
            open_external_url(&url, &toast_overlay);
        });
    }

    actions.append(&one_click_btn);
    actions.append(&preview_repo_btn);
    actions.append(&copy_btn);
    actions.append(&open_btn);
    right_col.append(&actions);

    inner.append(&right_col);
    card.append(&inner);
    card
}

fn build_builtin_page(state: Rc<AppState>) -> gtk::ScrolledWindow {
    let scroller = scrolled_page();
    let container = padded_vbox(8, 14);

    let header_card = gtk::Box::new(gtk::Orientation::Vertical, 10);
    header_card.add_css_class("glass-card");

    let title = gtk::Label::new(Some("Instant rices: the easiest way to start"));
    title.add_css_class("section-title");
    title.set_xalign(0.0);
    let sub = gtk::Label::new(Some(
        "Pick a look and click Install. Your current look is backed up first, so you can always go back.",
    ));
    sub.add_css_class("dim-label");
    sub.set_wrap(true);
    sub.set_xalign(0.0);
    header_card.append(&title);
    header_card.append(&sub);

    let toggles = gtk::Box::new(gtk::Orientation::Vertical, 6);
    let install_deps_chk = gtk::CheckButton::with_label("Install missing programs first (recommended)");
    install_deps_chk.set_active(state.install_deps_with_builtin.get());
    {
        let state = state.clone();
        install_deps_chk.connect_toggled(move |c| state.install_deps_with_builtin.set(c.is_active()));
    }

    let nv_chk = gtk::CheckButton::with_label("I have an NVIDIA graphics card");
    nv_chk.set_active(state.include_nvidia.get());
    {
        let state = state.clone();
        nv_chk.connect_toggled(move |c| state.include_nvidia.set(c.is_active()));
    }

    toggles.append(&install_deps_chk);
    toggles.append(&nv_chk);
    header_card.append(&toggles);
    container.append(&header_card);

    let grid = gtk::FlowBox::new();
    grid.set_selection_mode(gtk::SelectionMode::None);
    grid.set_row_spacing(14);
    grid.set_column_spacing(14);
    grid.set_min_children_per_line(1);
    grid.set_max_children_per_line(2);
    grid.set_homogeneous(true);

    for rice in builtin_rices::BUILTIN_RICES {
        grid.insert(&build_builtin_card(state.clone(), rice), -1);
    }

    container.append(&grid);
    scroller.set_child(Some(&container));
    scroller
}

fn build_builtin_card(state: Rc<AppState>, rice: &'static BuiltinRice) -> gtk::Box {
    let card = gtk::Box::new(gtk::Orientation::Vertical, 10);
    card.add_css_class("glass-card");

    let palette_vec = [
        rice.palette[0].to_string(),
        rice.palette[1].to_string(),
        rice.palette[2].to_string(),
        rice.palette[3].to_string(),
    ];
    let mock = preview::desktop_mockup(
        palette_vec,
        rice.bar_style.to_string(),
        f64::from(rice.rounding),
        340,
        165,
    );
    card.append(&mock);

    let top = gtk::Box::new(gtk::Orientation::Horizontal, 8);
    let title = gtk::Label::new(Some(rice.name));
    title.add_css_class("card-title");
    title.set_xalign(0.0);
    title.set_hexpand(true);

    let badge = gtk::Label::new(Some(rice.badge));
    badge.add_css_class("cyan-pill");
    top.append(&title);
    top.append(&badge);
    card.append(&top);

    let desc = gtk::Label::new(Some(rice.description));
    desc.add_css_class("dim-label");
    desc.set_wrap(true);
    desc.set_xalign(0.0);
    desc.set_vexpand(true);
    card.append(&desc);

    let specs = gtk::Label::new(Some(&format!(
        "Gaps {}/{}px · Rounding {}px · Border {}px · Palette: {} {} {} {}",
        rice.gaps_in,
        rice.gaps_out,
        rice.rounding,
        rice.border_size,
        rice.palette[0],
        rice.palette[1],
        rice.palette[2],
        rice.palette[3]
    )));
    specs.add_css_class("caption");
    specs.add_css_class("mono-code");
    specs.set_xalign(0.0);
    specs.set_wrap(true);
    card.append(&specs);

    let btn_row = gtk::Box::new(gtk::Orientation::Horizontal, 8);
    let apply_btn = gtk::Button::with_label("Install");
    apply_btn.add_css_class("suggested-action");
    {
        let state = state.clone();
        apply_btn.connect_clicked(move |_| {
            show_builtin_diff_dialog(state.clone(), rice);
        });
    }

    let instant_cfg_btn = gtk::Button::with_label("Change look only");
    {
        let state = state.clone();
        instant_cfg_btn.connect_clicked(move |_| {
            let files = builtin_rices::render_builtin_files(
                rice,
                state.include_nvidia.get(),
            );
            match engine::apply_files_with_backup(
                &engine::config_root(),
                &engine::backup_root(),
                rice.name,
                &files,
            ) {
                Ok(_) => {
                    let reloaded = engine::try_reload_hyprland();
                    state.refresh_all();
                    show_applied_dialog(&state, rice.name, reloaded);
                }
                Err(e) => state.toast(&format!("Apply failed: {e}")),
            }
        });
    }

    btn_row.append(&apply_btn);
    btn_row.append(&instant_cfg_btn);
    card.append(&btn_row);
    card
}

fn build_deps_page(state: Rc<AppState>) -> gtk::ScrolledWindow {
    let scroller = scrolled_page();
    let container = padded_vbox(8, 14);

    let dynamic = gtk::Box::new(gtk::Orientation::Vertical, 14);
    container.append(&dynamic);

    let rebuild: Rc<dyn Fn()> = {
        let state = state.clone();
        let dynamic = dynamic.clone();

        Rc::new(move || {
            clear_box(&dynamic);
            let target = state.selected_distro.get();

            // Action & Command Preview Card
            let cmd_card = gtk::Box::new(gtk::Orientation::Vertical, 10);
            cmd_card.add_css_class("glass-card");

            let top_row = gtk::Box::new(gtk::Orientation::Horizontal, 10);
            let heading = gtk::Label::new(Some(&format!(
                "Universal Dependency Installer — {}",
                target.display_name()
            )));
            heading.add_css_class("section-title");
            heading.set_xalign(0.0);
            heading.set_hexpand(true);

            let pm_pill = gtk::Label::new(Some(target.package_manager()));
            pm_pill.add_css_class("cyan-pill");
            top_row.append(&heading);
            top_row.append(&pm_pill);
            cmd_card.append(&top_row);

            let note_lbl = gtk::Label::new(Some(target.wiki_note()));
            note_lbl.add_css_class("dim-label");
            note_lbl.set_wrap(true);
            note_lbl.set_xalign(0.0);
            cmd_card.append(&note_lbl);

            let selected_vec: Vec<String> = state.selected_deps.borrow().iter().cloned().collect();
            let plan = distro::build_install_plan(
                target,
                &selected_vec,
                state.profile.aur_helper.as_deref(),
            );
            let combined = plan.combined_shell();

            let cmd_tv = code_view(
                if combined.is_empty() {
                    "# Select one or more packages below to generate your distro install command."
                } else {
                    &combined
                },
                95,
            );
            cmd_card.append(&cmd_tv);

            for n in &plan.notes {
                let nl = gtk::Label::new(Some(&format!("ℹ  {n}")));
                nl.add_css_class("caption");
                nl.set_wrap(true);
                nl.set_xalign(0.0);
                cmd_card.append(&nl);
            }

            let btn_row = gtk::Box::new(gtk::Orientation::Horizontal, 8);
            let run_btn = gtk::Button::with_label(&format!(
                "Install {} selected packages ({})",
                selected_vec.len(),
                target.short_name()
            ));
            run_btn.add_css_class("suggested-action");
            run_btn.set_sensitive(!combined.trim().is_empty());
            {
                let state = state.clone();
                let combined = combined.clone();
                run_btn.connect_clicked(move |_| {
                    let script = format!(
                        "#!/usr/bin/env bash\nset -euo pipefail\n# Hyprland Studio Universal Dependency Setup ({})\n{}\n",
                        target.display_name(),
                        combined
                    );
                    show_script_review_dialog(
                        state.clone(),
                        &format!("Install Dependencies ({})", target.display_name()),
                        "Review the exact commands below before launching your terminal.",
                        &script,
                        false,
                        target,
                        &[],
                    );
                });
            }

            let copy_cmd_btn = gtk::Button::with_label("Copy Command");
            {
                let state = state.clone();
                let combined = combined.clone();
                copy_cmd_btn.connect_clicked(move |_| {
                    copy_to_clipboard(&combined);
                    state.toast("Install command copied to clipboard");
                });
            }

            let sel_missing_btn = gtk::Button::with_label("Select Missing Core");
            {
                let state = state.clone();
                sel_missing_btn.connect_clicked(move |_| {
                    {
                        let mut set = state.selected_deps.borrow_mut();
                        set.clear();
                        for id in distro::core_dep_ids() {
                            if !distro::is_dep_installed(id) {
                                set.insert(id.to_string());
                            }
                        }
                    }
                    let state = state.clone();
                    glib::idle_add_local_once(move || state.refresh_all());
                });
            }

            let sel_all_btn = gtk::Button::with_label("Select All");
            {
                let state = state.clone();
                sel_all_btn.connect_clicked(move |_| {
                    {
                        let mut set = state.selected_deps.borrow_mut();
                        for d in DEPENDENCIES {
                            set.insert(d.id.to_string());
                        }
                    }
                    let state = state.clone();
                    glib::idle_add_local_once(move || state.refresh_all());
                });
            }

            let clear_btn = gtk::Button::with_label("Clear");
            {
                let state = state.clone();
                clear_btn.connect_clicked(move |_| {
                    state.selected_deps.borrow_mut().clear();
                    let state = state.clone();
                    glib::idle_add_local_once(move || state.refresh_all());
                });
            }

            btn_row.append(&run_btn);
            btn_row.append(&copy_cmd_btn);
            btn_row.append(&sel_missing_btn);
            btn_row.append(&sel_all_btn);
            btn_row.append(&clear_btn);
            cmd_card.append(&btn_row);
            dynamic.append(&cmd_card);

            // NixOS Declarative Module Generator (always accessible, highlighted on NixOS!)
            if target == Distro::NixOS || target == Distro::NixUniversal {
                let nix_card = gtk::Box::new(gtk::Orientation::Vertical, 10);
                nix_card.add_css_class("hero-card");
                let nix_title = gtk::Label::new(Some("Declarative NixOS module (hyprland-studio.nix)"));
                nix_title.add_css_class("section-title");
                nix_title.set_xalign(0.0);
                nix_card.append(&nix_title);

                let nix_code = distro::generate_nixos_module(&selected_vec, state.include_nvidia.get());
                nix_card.append(&code_view(&nix_code, 220));

                let nix_btns = gtk::Box::new(gtk::Orientation::Horizontal, 8);
                let save_nix_btn = gtk::Button::with_label("Save ~/.config/hyprland-studio/hyprland-studio.nix");
                save_nix_btn.add_css_class("cyan-btn");
                {
                    let state = state.clone();
                    let nix_code = nix_code.clone();
                    save_nix_btn.connect_clicked(move |_| {
                        let dir = engine::config_root().join("hyprland-studio");
                        let _ = std::fs::create_dir_all(&dir);
                        let dest = dir.join("hyprland-studio.nix");
                        match std::fs::write(&dest, nix_code.as_bytes()) {
                            Ok(_) => state.toast(&format!("Saved NixOS module to {}", dest.display())),
                            Err(e) => state.toast(&format!("Failed saving NixOS module: {e}")),
                        }
                    });
                }
                let copy_nix_btn = gtk::Button::with_label("Copy NixOS Module");
                {
                    let state = state.clone();
                    let nix_code = nix_code.clone();
                    copy_nix_btn.connect_clicked(move |_| {
                        copy_to_clipboard(&nix_code);
                        state.toast("Copied hyprland-studio.nix to clipboard");
                    });
                }
                nix_btns.append(&save_nix_btn);
                nix_btns.append(&copy_nix_btn);
                nix_card.append(&nix_btns);
                dynamic.append(&nix_card);
            }

            // Gentoo USE-Flags & GURU Overlay Guide
            if target == Distro::Gentoo {
                let gentoo_card = gtk::Box::new(gtk::Orientation::Vertical, 10);
                gentoo_card.add_css_class("hero-card");
                let g_title = gtk::Label::new(Some("Gentoo Portage USE-Flags & GURU Overlay Guide"));
                g_title.add_css_class("section-title");
                g_title.set_xalign(0.0);
                gentoo_card.append(&g_title);
                let g_code = distro::generate_gentoo_guide(&selected_vec);
                gentoo_card.append(&code_view(&g_code, 175));
                let copy_g = gtk::Button::with_label("Copy Gentoo Guide");
                {
                    let state = state.clone();
                    copy_g.connect_clicked(move |_| {
                        copy_to_clipboard(&g_code);
                        state.toast("Copied Gentoo Portage guide");
                    });
                }
                copy_g.set_halign(gtk::Align::Start);
                gentoo_card.append(&copy_g);
                dynamic.append(&gentoo_card);
            }

            // Package Matrix List
            let matrix_card = gtk::Box::new(gtk::Orientation::Vertical, 8);
            matrix_card.add_css_class("glass-card");
            let m_title = gtk::Label::new(Some(&format!(
                "Hyprland Ecosystem Package Matrix ({} packages mapped for {})",
                DEPENDENCIES.len(),
                target.short_name()
            )));
            m_title.add_css_class("section-title");
            m_title.set_xalign(0.0);
            matrix_card.append(&m_title);

            for spec in DEPENDENCIES {
                let installed = distro::is_dep_installed(spec.id);
                let mapping = distro::resolve_package(target, spec.id);

                let row = gtk::Box::new(gtk::Orientation::Horizontal, 10);
                row.set_margin_top(4);
                row.set_margin_bottom(4);

                let chk = gtk::CheckButton::new();
                chk.set_active(state.selected_deps.borrow().contains(spec.id));
                {
                    let state = state.clone();
                    let dep_id = spec.id.to_string();
                    chk.connect_toggled(move |c| {
                        {
                            let mut set = state.selected_deps.borrow_mut();
                            if c.is_active() {
                                set.insert(dep_id.clone());
                            } else {
                                set.remove(&dep_id);
                            }
                        }
                        let state = state.clone();
                        glib::idle_add_local_once(move || {
                            let cb = state.refresh_deps.borrow().clone();
                            if let Some(f) = cb {
                                f();
                            }
                        });
                    });
                }

                let info = gtk::Box::new(gtk::Orientation::Vertical, 1);
                info.set_hexpand(true);
                let l1 = gtk::Label::new(Some(&format!("{}  ·  {}", spec.label, spec.category)));
                l1.set_xalign(0.0);
                l1.add_css_class("heading");
                let l2 = gtk::Label::new(Some(spec.description));
                l2.set_xalign(0.0);
                l2.add_css_class("caption");
                info.append(&l1);
                info.append(&l2);

                let pkg_lbl = gtk::Label::new(Some(&mapping.package));
                pkg_lbl.add_css_class("mono-code");
                pkg_lbl.add_css_class("tag-chip");

                let repo_lbl = gtk::Label::new(Some(mapping.repo));
                repo_lbl.add_css_class(if mapping.extra_repo {
                    "violet-pill"
                } else {
                    "cyan-pill"
                });

                let status_lbl = gtk::Label::new(Some(if installed {
                    "Installed"
                } else {
                    "Missing"
                }));
                status_lbl.add_css_class(if installed { "ok-pill" } else { "warn-pill" });

                row.append(&chk);
                row.append(&info);
                row.append(&pkg_lbl);
                row.append(&repo_lbl);
                row.append(&status_lbl);
                matrix_card.append(&row);
                matrix_card.append(&gtk::Separator::new(gtk::Orientation::Horizontal));
            }

            dynamic.append(&matrix_card);
        })
    };

    *state.refresh_deps.borrow_mut() = Some(rebuild.clone());
    rebuild();

    scroller.set_child(Some(&container));
    scroller
}

fn build_backups_page(state: Rc<AppState>) -> gtk::ScrolledWindow {
    let scroller = scrolled_page();
    let container = padded_vbox(8, 14);

    let top_card = gtk::Box::new(gtk::Orientation::Vertical, 10);
    top_card.add_css_class("glass-card");

    let head = gtk::Box::new(gtk::Orientation::Horizontal, 10);
    let title = gtk::Label::new(Some("Automatic Backups & Instant Rollback"));
    title.add_css_class("section-title");
    title.set_xalign(0.0);
    title.set_hexpand(true);

    let snap_btn = gtk::Button::with_label("＋ Create Snapshot Now");
    snap_btn.add_css_class("cyan-btn");
    {
        let state = state.clone();
        snap_btn.connect_clicked(move |_| {
            match engine::snapshot_config_dirs(
                &engine::config_root(),
                &engine::backup_root(),
                "Manual Snapshot",
            ) {
                Ok(meta) => {
                    state.refresh_all();
                    state.toast(&format!(
                        "Saved snapshot {} ({} files, {})",
                        meta.id,
                        meta.saved_files.len(),
                        engine::format_bytes(meta.total_bytes)
                    ));
                }
                Err(e) => state.toast(&format!("Snapshot failed: {e}")),
            }
        });
    }

    let open_dir_btn = gtk::Button::with_label("Open Backups Folder ↗");
    {
        let toast_overlay = state.toast_overlay.clone();
        open_dir_btn.connect_clicked(move |_| {
            let dir = engine::backup_root();
            let _ = std::fs::create_dir_all(&dir);
            let uri = gio::File::for_path(&dir).uri().to_string();
            open_external_url(&uri, &toast_overlay);
        });
    }

    head.append(&title);
    head.append(&snap_btn);
    head.append(&open_dir_btn);
    top_card.append(&head);

    let sub = gtk::Label::new(Some(&format!(
        "Every 1-Click Rice automatically backs up your previous Hyprland, Waybar, Wofi, Rofi, Kitty, SwayNC & Fastfetch configs to {}. Restoring reverses modified files and removes newly introduced files cleanly.",
        engine::backup_root().display()
    )));
    sub.add_css_class("dim-label");
    sub.set_wrap(true);
    sub.set_xalign(0.0);
    top_card.append(&sub);
    container.append(&top_card);

    let list_box = gtk::Box::new(gtk::Orientation::Vertical, 10);
    container.append(&list_box);

    let rebuild: Rc<dyn Fn()> = {
        let state = state.clone();
        let list_box = list_box.clone();
        Rc::new(move || {
            clear_box(&list_box);
            let backups = engine::list_backups(&engine::backup_root());
            if backups.is_empty() {
                let empty = gtk::Box::new(gtk::Orientation::Vertical, 6);
                empty.add_css_class("glass-card");
                let lbl = gtk::Label::new(Some("No backups saved yet. Apply any rice or click 'Create Snapshot Now' above."));
                lbl.add_css_class("dim-label");
                empty.append(&lbl);
                list_box.append(&empty);
                return;
            }

            for b in backups {
                let row_card = gtk::Box::new(gtk::Orientation::Horizontal, 12);
                row_card.add_css_class("glass-card");

                let inner = gtk::Box::new(gtk::Orientation::Horizontal, 12);
                inner.set_hexpand(true);

                let col = gtk::Box::new(gtk::Orientation::Vertical, 3);
                col.set_hexpand(true);
                let name = gtk::Label::new(Some(&b.rice_name));
                name.add_css_class("card-title");
                name.set_xalign(0.0);
                let meta_lbl = gtk::Label::new(Some(&format!(
                    "{}  ·  {} backed-up files · {} new files tracked · {}  ·  ID: {}",
                    engine::format_relative_age(b.created_unix),
                    b.saved_files.len(),
                    b.introduced_files.len(),
                    engine::format_bytes(b.total_bytes),
                    b.id
                )));
                meta_lbl.add_css_class("caption");
                meta_lbl.set_xalign(0.0);
                meta_lbl.set_wrap(true);
                col.append(&name);
                col.append(&meta_lbl);
                if b.incomplete {
                    let warn = gtk::Label::new(Some(&format!(
                        "Incomplete snapshot: {}",
                        b.warnings.join("; ")
                    )));
                    warn.add_css_class("warn-pill");
                    warn.set_wrap(true);
                    warn.set_xalign(0.0);
                    col.append(&warn);
                }

                let restore_btn = gtk::Button::with_label("Restore backup");
                restore_btn.add_css_class("cyan-btn");
                {
                    let state = state.clone();
                    let bid = b.id.clone();
                    let rname = b.rice_name.clone();
                    restore_btn.connect_clicked(move |_| {
                        match engine::restore_backup(
                            &engine::config_root(),
                            &engine::backup_root(),
                            &bid,
                        ) {
                            Ok(n) => {
                                state.refresh_all();
                                state.toast(&format!(
                                    "Restored {n} files from '{rname}'. Your previous state was saved as a new backup."
                                ));
                            }
                            Err(e) => state.toast(&format!("Restore failed: {e}")),
                        }
                    });
                }

                let del_btn = gtk::Button::with_label("Delete");
                del_btn.add_css_class("destructive-action");
                {
                    let state = state.clone();
                    let bid = b.id.clone();
                    let rname = b.rice_name.clone();
                    del_btn.connect_clicked(move |_| {
                        let confirm = adw::MessageDialog::new(
                            Some(&state.window),
                            Some("Delete this backup?"),
                            Some(&format!(
                                "'{rname}' ({bid}) will be permanently deleted. You will no longer be able to restore it."
                            )),
                        );
                        confirm.add_responses(&[("cancel", "Cancel"), ("delete", "Delete Backup")]);
                        confirm.set_response_appearance("delete", adw::ResponseAppearance::Destructive);
                        confirm.set_default_response(Some("cancel"));
                        confirm.set_close_response("cancel");
                        let state = state.clone();
                        let bid = bid.clone();
                        confirm.connect_response(None, move |_, response| {
                            if response != "delete" {
                                return;
                            }
                            if let Err(e) = engine::delete_backup(&engine::backup_root(), &bid) {
                                state.toast(&format!("Delete failed: {e}"));
                            } else {
                                let state = state.clone();
                                glib::idle_add_local_once(move || {
                                    state.refresh_all();
                                    state.toast("Backup deleted.");
                                });
                            }
                        });
                        confirm.present();
                    });
                }

                inner.append(&col);
                inner.append(&restore_btn);
                inner.append(&del_btn);
                row_card.append(&inner);
                list_box.append(&row_card);
            }
        })
    };

    *state.refresh_backups.borrow_mut() = Some(rebuild.clone());
    rebuild();

    scroller.set_child(Some(&container));
    scroller
}

/// Steps for changing rice without mixing two of them: (text, commands to copy).
/// docs/BEGINNER-GUIDE.md shows the same commands; a test keeps them equal.
/// `mv -nT` never overwrites and never moves a folder inside an existing one.
pub(crate) const SWITCH_RICE_STEPS: &[(&str, &str)] = &[
    (
        "1.  Log out of Hyprland and log in to another desktop, such as KDE or GNOME. Do not log back in to Hyprland before step 4, because it would create a plain default setup.",
        "",
    ),
    (
        "2.  Move your current rice aside. This keeps it safe and stops two rices from mixing. In the list it prints, you should see hypr.old and quickshell.old, but no plain hypr or quickshell. If a plain one is still there, you already have an older copy: use another name than .old. \"No such file\" for quickshell is fine.",
        "mv -nT ~/.config/hypr ~/.config/hypr.old\nmv -nT ~/.config/quickshell ~/.config/quickshell.old\ncommand ls -l ~/.config | grep -E 'hypr|quickshell'",
    ),
    (
        "3.  Install the new rice in this app and wait until it has finished.",
        "",
    ),
    (
        "4.  Check it. You should see hyprland.lua and the rice's other files, and then \"config ok\". Then log out and choose Hyprland.",
        "command ls ~/.config/hypr\nHyprland --verify-config 2>&1 | tail -n 3",
    ),
    (
        "Did the new rice also change your fish, Neovim, GTK or Qt settings? To undo that, click Restore in Backups & rollback BEFORE you put your old rice back below. Never do it afterwards: that backup was made while your old rice was moved aside, so restoring it would delete the old rice's files.",
        "",
    ),
    (
        "Want your old rice back? Log in to your other desktop again and run this, then log out and choose Hyprland. The new rice is kept as hypr.new and quickshell.new.",
        "mv -nT ~/.config/hypr ~/.config/hypr.new\nmv -nT ~/.config/quickshell ~/.config/quickshell.new\nmv -nT ~/.config/hypr.old ~/.config/hypr\nmv -nT ~/.config/quickshell.old ~/.config/quickshell",
    ),
];

fn build_instructions_page(state: Rc<AppState>, stack: gtk::Stack) -> gtk::ScrolledWindow {
    let scroller = scrolled_page();
    let container = padded_vbox(8, 16);

    // 1. HERO WELCOME CARD
    let hero = gtk::Box::new(gtk::Orientation::Vertical, 10);
    hero.add_css_class("hero-card");

    let hero_title = gtk::Label::new(Some("Hyprland Studio — Complete Step-by-Step Guide"));
    hero_title.add_css_class("hero-title");
    hero_title.set_xalign(0.0);
    hero_title.set_wrap(true);

    let hero_sub = gtk::Label::new(Some(
        "Everything you need to install Hyprland, set up dependencies on any Linux distribution, preview top GitHub rices, apply instant offline themes, and safely roll back changes in one click.",
    ));
    hero_sub.add_css_class("dim-label");
    hero_sub.set_wrap(true);
    hero_sub.set_xalign(0.0);

    let quick_row = gtk::Box::new(gtk::Orientation::Horizontal, 8);
    let jump_targets = [
        ("Go to Overview", "overview", true),
        ("Browse GitHub Rices", "github", false),
        ("Try Instant Rices", "builtin", false),
        ("Open Universal Deps", "deps", false),
        ("Manage Backups", "backups", false),
    ];
    for (label, target, primary) in jump_targets {
        let b = gtk::Button::with_label(label);
        if primary {
            b.add_css_class("cyan-btn");
        }
        let st = stack.clone();
        b.connect_clicked(move |_| st.set_visible_child_name(target));
        quick_row.append(&b);
    }

    hero.append(&hero_title);
    hero.append(&hero_sub);
    hero.append(&quick_row);
    container.append(&hero);

    // 2. STEP-BY-STEP QUICK START
    let steps_card = gtk::Box::new(gtk::Orientation::Vertical, 12);
    steps_card.add_css_class("glass-card");

    let steps_title = gtk::Label::new(Some("How to Use Hyprland Studio — Step by Step"));
    steps_title.add_css_class("section-title");
    steps_title.set_xalign(0.0);
    steps_card.append(&steps_title);

    let walkthrough: &[(&str, &str, &str, &str)] = &[
        (
            "Step 1",
            "Confirm or Switch Your Target Linux Distro",
            "Hyprland Studio automatically detects your OS from /etc/os-release (Arch, NixOS, Fedora, Gentoo, openSUSE, Debian, Ubuntu, Void, Alpine, Solus, or Universal Nix). Use the Distro dropdown in the top-right header — or click any distro chip on Overview — to preview or generate commands for any distribution.",
            "overview",
        ),
        (
            "Step 2",
            "Install Core Hyprland & Companion Packages",
            "Click 'Install missing core packages' on Overview, or open the Universal Deps tab to hand-pick packages. Hyprland Studio shows the exact command before opening your terminal so you can review every sudo/package prompt. On NixOS, save the generated ~/.config/hyprland-studio/hyprland-studio.nix module and import it in /etc/nixos/configuration.nix.",
            "deps",
        ),
        (
            "Step 3",
            "Create a Safety Snapshot (Automatic Before Every Rice)",
            "Every time you apply a built-in rice or launch a GitHub rice installer, Hyprland Studio automatically snapshots your existing ~/.config/hypr, waybar, wofi, rofi, kitty, swaync, fastfetch, quickshell, and ags folders into ~/.local/share/hyprland-studio/backups/. You can also create a manual snapshot anytime in Backups & Rollback.",
            "backups",
        ),
        (
            "Step 4a",
            "Option A — Explore & Install Top GitHub Rices",
            "Open GitHub Top Rices to browse the most-starred Hyprland setups (Omarchy, Illogical Impulse / end-4, Caelestia, Noctalia, HyDE, DankMaterialShell, ML4W, JaKooLit, and more). Filter by shell engine (Quickshell, Waybar, AGS, NixOS Flake, Material You), click any card thumbnail or 'Preview Repo' to inspect real screenshots, README, and repository files, then click 'Install' and follow the numbered steps.",
            "github",
        ),
        (
            "Step 4b",
            "Option B — Apply an Instant Universal Built-in Rice (Offline)",
            "Open Instant Rices for 7 complete, cohesive multi-app stacks (Danny's Orbital Hyprland, Catppuccin Mocha, Tokyo Night Storm, Gruvbox Material, Nordic Frost, HyprMinimal Zen, Tahoe Glass). Toggle NVIDIA env vars or Hyprland 0.55+ Lua format if needed, click 'Review & apply' to inspect a side-by-side file diff of every config file, and confirm. No remote scripts needed.",
            "builtin",
        ),
        (
            "Step 5",
            "Start or Reload Hyprland",
            "If you are already running inside Hyprland, Instant Rices automatically run `hyprctl reload` so changes appear immediately. If you are on KDE Plasma, GNOME, or another desktop, save your work, log out, and select 'Hyprland' on your login screen (SDDM / GDM / greetd / Ly). Hyprland Studio never forces a logout.",
            "overview",
        ),
    ];

    for (badge, heading, body, tab_id) in walkthrough {
        let row = gtk::Box::new(gtk::Orientation::Horizontal, 12);
        row.set_margin_top(4);
        row.set_margin_bottom(4);

        let pill = gtk::Label::new(Some(badge));
        pill.add_css_class("step-badge");
        pill.set_valign(gtk::Align::Start);

        let text_col = gtk::Box::new(gtk::Orientation::Vertical, 4);
        text_col.set_hexpand(true);
        let h = gtk::Label::new(Some(heading));
        h.add_css_class("card-title");
        h.set_xalign(0.0);
        h.set_wrap(true);
        let b = gtk::Label::new(Some(body));
        b.add_css_class("dim-label");
        b.set_xalign(0.0);
        b.set_wrap(true);
        text_col.append(&h);
        text_col.append(&b);

        let open_tab = gtk::Button::with_label("Open →");
        open_tab.set_valign(gtk::Align::Center);
        let st = stack.clone();
        let target = (*tab_id).to_string();
        open_tab.connect_clicked(move |_| st.set_visible_child_name(&target));

        row.append(&pill);
        row.append(&text_col);
        row.append(&open_tab);
        steps_card.append(&row);
        steps_card.append(&gtk::Separator::new(gtk::Orientation::Horizontal));
    }
    container.append(&steps_card);

    // SWITCH BETWEEN RICES
    let switch_card = gtk::Box::new(gtk::Orientation::Vertical, 10);
    switch_card.add_css_class("glass-card");
    let switch_title = gtk::Label::new(Some("Switch Between Rices Safely"));
    switch_title.add_css_class("section-title");
    switch_title.set_xalign(0.0);
    switch_card.append(&switch_title);
    for (text, commands) in SWITCH_RICE_STEPS {
        let l = gtk::Label::new(Some(text));
        l.set_wrap(true);
        l.set_xalign(0.0);
        switch_card.append(&l);
        if commands.is_empty() {
            continue;
        }
        switch_card.append(&code_view(commands, 90));
        let copy = gtk::Button::with_label("Copy");
        copy.set_halign(gtk::Align::Start);
        let state = state.clone();
        copy.connect_clicked(move |_| {
            copy_to_clipboard(commands);
            state.toast("Copied. Paste it into a terminal.");
        });
        switch_card.append(&copy);
    }
    container.append(&switch_card);

    // 3. TAB-BY-TAB FEATURE OVERVIEW
    let tabs_card = gtk::Box::new(gtk::Orientation::Vertical, 10);
    tabs_card.add_css_class("glass-card");

    let tabs_title = gtk::Label::new(Some("What Every Tab & Control Does"));
    tabs_title.add_css_class("section-title");
    tabs_title.set_xalign(0.0);
    tabs_card.append(&tabs_title);

    let tab_docs: &[(&str, &str)] = &[
        (
            "Overview",
            "Shows your detected Linux distro, Hyprland support tier, readiness progress bar (installed vs missing core packages), NVIDIA detection banner, 1-click core package installer, interactive 11-distro switcher strip, and top 3 Spotlight GitHub rices.",
        ),
        (
            "GitHub Top Rices",
            "Curated catalog of 27 popular Hyprland repositories with live star counts, search bar, category filter chips, sort selector (Most Stars / Compatible First / Name A–Z), live screenshot thumbnails, interactive 'Preview Repo' modal (screenshot gallery + README + file tree + distro install plan), and a 'Refresh stars' button.",
        ),
        (
            "Instant Rices",
            "7 built-in offline stacks that configure Hyprland, Waybar, Wofi, Kitty, SwayNC, and Fastfetch together. Click 'Install' and follow the steps, or 'Change look only' if you already have the programs. Works on every Hyprland version.",
        ),
        (
            "Universal deps",
            "Maps 26 Hyprland ecosystem tools to your selected distro's exact package names and repos (Official, AUR, COPR, GURU, hyprland-void, Nixpkgs). Includes live command preview, NixOS declarative `hyprland-studio.nix` module generator, and Gentoo Portage USE-flags & GURU guide.",
        ),
        (
            "Backups & rollback",
            "Lists every automatic pre-rice backup and manual snapshot with relative age, file counts, and total size. 'Restore backup' atomically restores original files (preserving symlinks like GNU Stow / chezmoi) and cleanly removes files introduced by the applied rice.",
        ),
        (
            "Header Controls",
            "Top-right 'Light / Dark' switches between dark and light graphite themes. The 'Distro:' dropdown switches the target distro live across all tabs.",
        ),
    ];

    for (name, desc) in tab_docs {
        let box_item = gtk::Box::new(gtk::Orientation::Vertical, 2);
        let n = gtk::Label::new(Some(name));
        n.add_css_class("card-title");
        n.set_xalign(0.0);
        let d = gtk::Label::new(Some(desc));
        d.add_css_class("dim-label");
        d.set_wrap(true);
        d.set_xalign(0.0);
        box_item.append(&n);
        box_item.append(&d);
        tabs_card.append(&box_item);
    }
    container.append(&tabs_card);

    // 4. ESSENTIAL HYPRLAND KEYBOARD SHORTCUTS (BUILT-IN RICES)
    let keys_card = gtk::Box::new(gtk::Orientation::Vertical, 10);
    keys_card.add_css_class("glass-card");

    let keys_title = gtk::Label::new(Some("Hyprland Keyboard Shortcuts (Built-in Instant Rices)"));
    keys_title.add_css_class("section-title");
    keys_title.set_xalign(0.0);
    let keys_sub = gtk::Label::new(Some(
        "Once you log into Hyprland with any Instant Rice applied, use these Super (Windows/Command) shortcuts to navigate your desktop:",
    ));
    keys_sub.add_css_class("dim-label");
    keys_sub.set_wrap(true);
    keys_sub.set_xalign(0.0);
    keys_card.append(&keys_title);
    keys_card.append(&keys_sub);

    let shortcuts: &[(&str, &str)] = &[
        ("Super + Q", "Open terminal (Kitty / Ghostty)"),
        ("Super + R  /  Super + Space", "Open application launcher (Wofi)"),
        ("Super + E", "Open file manager (Thunar)"),
        ("Super + C", "Close active window"),
        ("Super + V", "Toggle floating mode on active window"),
        ("Super + Shift + V", "Open clipboard history picker (Cliphist + Wofi)"),
        ("Super + F", "Toggle fullscreen"),
        ("Super + Arrow Keys", "Move focus Left / Right / Up / Down"),
        ("Super + Shift + Arrow Keys", "Move window Left / Right / Up / Down"),
        ("Super + 1 … 0", "Switch to Workspace 1–10"),
        ("Super + Shift + 1 … 0", "Move active window to Workspace 1–10"),
        ("Super + Left / Right Drag", "Move or resize window with mouse"),
        ("Print", "Capture selected region screenshot to clipboard (Grim + Slurp)"),
        ("Media / Brightness Keys", "Adjust PipeWire volume (wpctl) & screen brightness (brightnessctl)"),
        ("Super + M", "Exit Hyprland session cleanly"),
    ];

    let keys_grid = gtk::FlowBox::new();
    keys_grid.set_selection_mode(gtk::SelectionMode::None);
    keys_grid.set_row_spacing(8);
    keys_grid.set_column_spacing(12);
    keys_grid.set_min_children_per_line(1);
    keys_grid.set_max_children_per_line(2);
    keys_grid.set_homogeneous(true);

    for (combo, action) in shortcuts {
        let item = gtk::Box::new(gtk::Orientation::Horizontal, 10);
        item.set_margin_top(2);
        item.set_margin_bottom(2);
        let k = gtk::Label::new(Some(combo));
        k.add_css_class("keycap");
        k.set_halign(gtk::Align::Start);
        let a = gtk::Label::new(Some(action));
        a.add_css_class("dim-label");
        a.set_xalign(0.0);
        a.set_wrap(true);
        a.set_hexpand(true);
        item.append(&k);
        item.append(&a);
        keys_grid.insert(&item, -1);
    }
    keys_card.append(&keys_grid);
    container.append(&keys_card);

    // 5. INSTALL HYPRLAND COMMAND LINE & DISTRO-SPECIFIC GUIDE (ALL 11 DISTROS)
    let distro_guide = gtk::Box::new(gtk::Orientation::Vertical, 12);
    distro_guide.add_css_class("glass-card");

    let dg_title = gtk::Label::new(Some(
        "Install Hyprland via Command Line (All 11 Supported Distros)",
    ));
    dg_title.add_css_class("section-title");
    dg_title.set_xalign(0.0);
    let dg_sub = gtk::Label::new(Some(
        "Copy or run the exact Hyprland installation command for your Linux distribution. Each command installs Hyprland plus essential Wayland portal/bar/launcher/terminal packages.",
    ));
    dg_sub.add_css_class("dim-label");
    dg_sub.set_wrap(true);
    dg_sub.set_xalign(0.0);
    distro_guide.append(&dg_title);
    distro_guide.append(&dg_sub);

    let starter_deps: Vec<String> = [
        "hyprland",
        "xdg-desktop-portal-hyprland",
        "hyprpolkitagent",
        "waybar",
        "wofi",
        "kitty",
    ]
    .into_iter()
    .map(String::from)
    .collect();

    for &d in Distro::ALL {
        let row = gtk::Box::new(gtk::Orientation::Vertical, 6);
        let hdr = gtk::Box::new(gtk::Orientation::Horizontal, 8);
        let name = gtk::Label::new(Some(d.display_name()));
        name.add_css_class("heading");
        name.set_xalign(0.0);
        let pm = gtk::Label::new(Some(d.package_manager()));
        pm.add_css_class("tag-chip");
        let tier = gtk::Label::new(Some(d.support_tier().label()));
        tier.add_css_class(match d.support_tier() {
            distro::SupportTier::Primary => "ok-pill",
            distro::SupportTier::Experimental => "warn-pill",
        });
        hdr.append(&name);
        hdr.append(&pm);
        hdr.append(&tier);

        let note = gtk::Label::new(Some(d.wiki_note()));
        note.add_css_class("caption");
        note.set_wrap(true);
        note.set_xalign(0.0);

        let plan =
            distro::build_install_plan(d, &starter_deps, state.profile.aur_helper.as_deref());
        let cmd_text = if d == Distro::NixOS {
            format!(
                "# In /etc/nixos/configuration.nix:\nprograms.hyprland.enable = true;\n# Then rebuild:\nsudo nixos-rebuild switch\n\n{}",
                plan.combined_shell()
            )
        } else {
            plan.combined_shell()
        };

        let cmd_row = gtk::Box::new(gtk::Orientation::Horizontal, 8);
        let cmd_lbl = gtk::Label::new(Some(&cmd_text));
        cmd_lbl.add_css_class("mono-code");
        cmd_lbl.add_css_class("code-frame");
        cmd_lbl.set_xalign(0.0);
        cmd_lbl.set_wrap(true);
        cmd_lbl.set_wrap_mode(gtk::pango::WrapMode::WordChar);
        cmd_lbl.set_selectable(true);
        cmd_lbl.set_hexpand(true);
        cmd_lbl.set_margin_top(2);
        cmd_lbl.set_margin_bottom(2);

        let copy_cmd = gtk::Button::with_label("Copy");
        copy_cmd.set_valign(gtk::Align::Center);
        {
            let state = state.clone();
            let text = cmd_text.clone();
            let short = d.short_name();
            copy_cmd.connect_clicked(move |_| {
                copy_to_clipboard(&text);
                state.toast(&format!("Copied {short} Hyprland install command"));
            });
        }

        let run_cmd = gtk::Button::with_label("Run");
        run_cmd.set_valign(gtk::Align::Center);
        if d == state.profile.distro {
            run_cmd.add_css_class("suggested-action");
        }
        {
            let state = state.clone();
            let shell = plan.combined_shell();
            let d_name = d.display_name();
            run_cmd.connect_clicked(move |_| {
                let script = format!(
                    "#!/usr/bin/env bash\nset -euo pipefail\n# Install Hyprland on {d_name}\n{shell}\n"
                );
                show_script_review_dialog(
                    state.clone(),
                    &format!("Install Hyprland ({d_name})"),
                    "Review the exact installation command below before launching your terminal.",
                    &script,
                    false,
                    d,
                    &[],
                );
            });
        }

        cmd_row.append(&cmd_lbl);
        cmd_row.append(&copy_cmd);
        cmd_row.append(&run_cmd);

        row.append(&hdr);
        row.append(&note);
        row.append(&cmd_row);
        distro_guide.append(&row);
        distro_guide.append(&gtk::Separator::new(gtk::Orientation::Horizontal));
    }
    container.append(&distro_guide);

    // 6. SAFETY, NVIDIA & CLI CHEATSHEET
    let safety_card = gtk::Box::new(gtk::Orientation::Vertical, 10);
    safety_card.add_css_class("glass-card");

    let safety_title = gtk::Label::new(Some("Troubleshooting, NVIDIA & CLI Commands"));
    safety_title.add_css_class("section-title");
    safety_title.set_xalign(0.0);
    safety_card.append(&safety_title);

    let tips = [
        "• NVIDIA GPUs: Enable 'I have an NVIDIA graphics card' on Instant Rices (auto-checked if NVIDIA is detected). This adds LIBVA_DRIVER_NAME=nvidia, __GLX_VENDOR_LIBRARY_NAME=nvidia, NVD_BACKEND=direct, and cursor { no_hardware_cursors = true }.",
        "• Missing Nerd Font icons in Waybar: Install JetBrainsMono Nerd Font via Universal Deps (or your distro's Nerd Font package) so workspace, clock, Wi-Fi, and battery icons render crisply.",
        "• Symlinked dotfiles (GNU Stow / chezmoi): Hyprland Studio preserves symlinks when backing up, applying, and restoring configs instead of breaking your link tree.",
        "• Undoing any rice: Open 'Backups & Rollback' and click 'Restore backup' on the entry taken right before applying — it restores your old configs and deletes newly added files automatically.",
    ];
    for tip in tips {
        let l = gtk::Label::new(Some(tip));
        l.add_css_class("dim-label");
        l.set_wrap(true);
        l.set_xalign(0.0);
        safety_card.append(&l);
    }

    let cli_text = "# Hyprland Studio CLI Cheatsheet\nhyprland-studio                          # Launch desktop GUI\nhyprland-studio --detect                 # Inspect OS, GPU, terminal & Hyprland status\nhyprland-studio --list-rices             # List all curated GitHub + built-in rices\nhyprland-studio --plan-deps nixos        # Print package install plan for any distro\nhyprland-studio --nixos-module --nvidia  # Generate declarative hyprland-studio.nix\nhyprland-studio --apply-builtin danny-orbital  # Apply a built-in rice with backup";
    safety_card.append(&code_view(cli_text, 130));

    let copy_cli = gtk::Button::with_label("Copy CLI Cheatsheet");
    copy_cli.set_halign(gtk::Align::Start);
    {
        let state = state.clone();
        copy_cli.connect_clicked(move |_| {
            copy_to_clipboard(cli_text);
            state.toast("Copied CLI cheatsheet to clipboard");
        });
    }
    safety_card.append(&copy_cli);
    container.append(&safety_card);

    scroller.set_child(Some(&container));
    scroller
}

fn svg_icon_widget(bytes: &[u8], size: i32, fallback: &str) -> gtk::Image {
    if let Ok(loader) = gtk::gdk_pixbuf::PixbufLoader::with_type("svg") {
        loader.set_size(size * 2, size * 2);
        if loader.write(bytes).is_ok()
            && loader.close().is_ok()
            && let Some(pixbuf) = loader.pixbuf()
        {
            let image = gtk::Image::from_pixbuf(Some(&pixbuf));
            image.set_pixel_size(size);
            return image;
        }
    }
    gtk::Image::from_icon_name(fallback)
}

fn animate_tab_entrance(body: &gtk::Box) {
    let generation = Rc::new(Cell::new(0_u64));
    let current = generation.clone();
    body.connect_unmap(move |b| {
        current.set(current.get().wrapping_add(1));
        b.set_opacity(1.0);
        b.set_margin_top(8);
    });
    body.connect_map(move |b| {
        let id = generation.get().wrapping_add(1);
        generation.set(id);
        if gtk::Settings::default().is_some_and(|s| !s.is_gtk_enable_animations()) {
            b.set_opacity(1.0);
            return;
        }
        b.set_opacity(0.0);
        let generation = generation.clone();
        let start = Cell::new(None);
        b.add_tick_callback(move |b, clock| {
            if generation.get() != id || !b.is_mapped() {
                return glib::ControlFlow::Break;
            }
            let started = start.get().unwrap_or_else(|| {
                start.set(Some(clock.frame_time()));
                clock.frame_time()
            });
            let progress = ((clock.frame_time() - started) as f64 / 320_000.0).clamp(0.0, 1.0);
            let eased = 1.0 - (1.0 - progress).powi(3);
            let offset = ((1.0 - eased) * 14.0).round() as i32;
            b.set_opacity(eased);
            b.set_margin_top(8 + offset);
            if progress >= 1.0 {
                glib::ControlFlow::Break
            } else {
                glib::ControlFlow::Continue
            }
        });
    });
}

fn build_about_page(state: Rc<AppState>) -> gtk::ScrolledWindow {
    let scroller = scrolled_page();
    let container = padded_vbox(8, 16);
    animate_tab_entrance(&container);

    // 1. HERO IDENTITY CARD (ArchEasy About style)
    let hero = gtk::Box::new(gtk::Orientation::Vertical, 16);
    hero.add_css_class("hero-card");

    let top_row = gtk::Box::new(gtk::Orientation::Horizontal, 24);
    let anim_logo = animate::animated_header_logo(64);
    anim_logo.set_valign(gtk::Align::Center);
    top_row.append(&anim_logo);

    let identity = gtk::Box::new(gtk::Orientation::Vertical, 4);
    identity.set_valign(gtk::Align::Center);
    identity.set_hexpand(true);

    let title = gtk::Label::new(Some("Hyprland Studio"));
    title.add_css_class("hero-title");
    title.set_xalign(0.0);

    let version = gtk::Label::new(Some(&format!(
        "Version {}  ·  MIT License",
        env!("CARGO_PKG_VERSION")
    )));
    version.add_css_class("cyan-pill");
    version.set_halign(gtk::Align::Start);

    let author = gtk::Label::new(Some("Created by Danny Rudd"));
    author.add_css_class("card-title");
    author.set_xalign(0.0);
    author.set_margin_top(4);

    identity.append(&title);
    identity.append(&version);
    identity.append(&author);
    top_row.append(&identity);
    hero.append(&top_row);

    // Description + Links side-by-side (just like ArchEasy's About window!)
    let overview = gtk::Box::new(gtk::Orientation::Horizontal, 24);

    let description = gtk::Label::new(Some(
        "A universal, beginner-friendly Hyprland ricing & multi-distro dependency studio built in Rust, GTK4, and Libadwaita.\n\nInspired by ArchEasy and engineered to work across Arch Linux, NixOS, Fedora, Gentoo, openSUSE, Debian, Ubuntu, Void, Alpine, Solus, and Universal Nix — with live GitHub repository previews, curated top-starred rices, instant offline themes, and atomic rollback backups.",
    ));
    description.add_css_class("dim-label");
    description.set_wrap(true);
    description.set_xalign(0.0);
    description.set_valign(gtk::Align::Start);
    description.set_hexpand(true);
    description.set_selectable(true);

    let links = gtk::Box::new(gtk::Orientation::Vertical, 10);
    links.set_valign(gtk::Align::Start);

    // Website button
    let site_btn = gtk::Button::with_label("Website ↗");
    site_btn.add_css_class("cyan-btn");
    site_btn.set_tooltip_text(Some("Open danny19862025.github.io/hyprland-studio"));
    {
        let to = state.toast_overlay.clone();
        site_btn.connect_clicked(move |_| {
            open_external_url("https://danny19862025.github.io/hyprland-studio/", &to);
        });
    }

    // Danny's GitHub Profile button
    let profile_btn = gtk::Button::new();
    profile_btn.set_tooltip_text(Some("Open Danny Rudd's GitHub profile"));
    let profile_box = gtk::Box::new(gtk::Orientation::Horizontal, 8);
    profile_box.append(&svg_icon_widget(GITHUB_SVG, 20, "web-browser-symbolic"));
    profile_box.append(&gtk::Label::new(Some("danny19862025 · GitHub")));
    profile_btn.set_child(Some(&profile_box));
    {
        let to = state.toast_overlay.clone();
        profile_btn.connect_clicked(move |_| {
            open_external_url("https://github.com/danny19862025", &to);
        });
    }

    // Hyprland Studio Repo button
    let repo_btn = gtk::Button::new();
    repo_btn.add_css_class("cyan-btn");
    repo_btn.set_tooltip_text(Some("Open Hyprland Studio repository on GitHub"));
    let repo_box = gtk::Box::new(gtk::Orientation::Horizontal, 8);
    repo_box.append(&svg_icon_widget(GITHUB_SVG, 20, "web-browser-symbolic"));
    repo_box.append(&gtk::Label::new(Some("Hyprland Studio · Source")));
    repo_btn.set_child(Some(&repo_box));
    {
        let to = state.toast_overlay.clone();
        repo_btn.connect_clicked(move |_| {
            open_external_url("https://github.com/danny19862025/hyprland-studio", &to);
        });
    }

    // ArchEasy Sister Project button
    let archeasy_btn = gtk::Button::with_label("ArchEasy · Sister Project ↗");
    archeasy_btn.set_tooltip_text(Some("Open ArchEasy on GitHub"));
    {
        let to = state.toast_overlay.clone();
        archeasy_btn.connect_clicked(move |_| {
            open_external_url("https://github.com/danny19862025/ArchEasy", &to);
        });
    }

    // Buy Me a Coffee button (matching ArchEasy!)
    let coffee_btn = gtk::Button::new();
    coffee_btn.add_css_class("suggested-action");
    coffee_btn.set_tooltip_text(Some("Support Danny on Buy Me a Coffee"));
    let coffee_box = gtk::Box::new(gtk::Orientation::Horizontal, 8);
    coffee_box.append(&svg_icon_widget(
        COFFEE_SVG,
        20,
        "emblem-favorite-symbolic",
    ));
    coffee_box.append(&gtk::Label::new(Some("Buy Me a Coffee")));
    coffee_btn.set_child(Some(&coffee_box));
    {
        let to = state.toast_overlay.clone();
        coffee_btn.connect_clicked(move |_| {
            open_external_url("https://buymeacoffee.com/danny1986", &to);
        });
    }

    links.append(&site_btn);
    links.append(&repo_btn);
    links.append(&profile_btn);
    links.append(&archeasy_btn);
    links.append(&coffee_btn);

    overview.append(&description);
    overview.append(&links);
    hero.append(&overview);
    container.append(&hero);

    // 2. UPDATES CARD (like ArchEasy's update check strip)
    let updates_card = gtk::Box::new(gtk::Orientation::Vertical, 10);
    updates_card.add_css_class("glass-card");

    let upd_head = gtk::Box::new(gtk::Orientation::Horizontal, 10);
    let upd_title = gtk::Label::new(Some("Updates"));
    upd_title.add_css_class("section-title");
    upd_title.set_xalign(0.0);
    upd_title.set_hexpand(true);

    let check_upd_btn = gtk::Button::with_label("Check for updates");
    upd_head.append(&upd_title);
    let update_btn = gtk::Button::with_label("Update now");
    update_btn.add_css_class("suggested-action");
    update_btn.set_visible(false);
    upd_head.append(&update_btn);
    upd_head.append(&check_upd_btn);
    updates_card.append(&upd_head);

    let upd_status = gtk::Label::new(Some(&format!(
        "Installed version: v{}  ·  Click 'Check for Updates' to check GitHub for newer releases.",
        env!("CARGO_PKG_VERSION")
    )));
    upd_status.add_css_class("dim-label");
    upd_status.set_wrap(true);
    upd_status.set_xalign(0.0);
    updates_card.append(&upd_status);

    // Read once: after an update, /proc/self/exe points at the replaced binary.
    let exe = std::env::current_exe().unwrap_or_default();
    let self_update = std::env::var_os("HOME").is_some_and(|home| can_self_update(&exe, home.as_ref()));

    let how_title = gtk::Label::new(Some("How to update"));
    how_title.add_css_class("card-title");
    how_title.set_xalign(0.0);
    updates_card.append(&how_title);
    let how = gtk::Label::new(Some(update_steps(&exe, self_update)));
    how.set_wrap(true);
    how.set_xalign(0.0);
    how.set_selectable(true);
    updates_card.append(&how);
    let latest_tag = Rc::new(RefCell::new(String::new()));
    {
        let check_btn = check_upd_btn.clone();
        let status_lbl = upd_status.clone();
        let latest_tag = latest_tag.clone();
        update_btn.connect_clicked(move |btn| {
            let tag = latest_tag.borrow().clone();
            btn.set_sensitive(false);
            check_btn.set_sensitive(false);
            status_lbl.set_text(&format!("Downloading and installing {tag}…"));
            let (btn, check_btn, status_lbl) = (btn.clone(), check_btn.clone(), status_lbl.clone());
            glib::spawn_future_local(async move {
                let target = tag.clone();
                let result = gio::spawn_blocking(move || install_release(&target))
                    .await
                    .unwrap_or_else(|_| Err("the installer stopped unexpectedly".into()));
                btn.set_sensitive(true);
                check_btn.set_sensitive(true);
                match result {
                    Ok(()) => {
                        btn.set_visible(false);
                        status_lbl.set_text(&format!("Installed {tag}. Close and reopen Hyprland Studio to use it."));
                    }
                    Err(e) => status_lbl.set_text(&format!("Update failed: {e}")),
                }
            });
        });
    }

    {
        let btn = check_upd_btn.clone();
        let status_lbl = upd_status.clone();
        let update_btn = update_btn.clone();
        let to = state.toast_overlay.clone();
        check_upd_btn.connect_clicked(move |_| {
            btn.set_sensitive(false);
            btn.set_label("Checking GitHub…");
            update_btn.set_visible(false);
            status_lbl.set_text("Contacting GitHub Releases for danny19862025/hyprland-studio…");

            let (tx, rx) = mpsc::channel::<Result<Option<(String, String)>, String>>();
            std::thread::spawn(move || {
                let res = (|| -> Result<Option<(String, String)>, String> {
                    let client = reqwest::blocking::Client::builder()
                        .timeout(std::time::Duration::from_secs(8))
                        .user_agent("HyprlandStudio/0.1")
                        .build()
                        .map_err(|e| e.to_string())?;
                    let resp = client
                        .get("https://api.github.com/repos/danny19862025/hyprland-studio/releases/latest")
                        .send()
                        .map_err(|e| e.to_string())?;
                    if resp.status().as_u16() == 404 {
                        return Ok(None);
                    }
                    if !resp.status().is_success() {
                        return Err(format!("GitHub API HTTP {}", resp.status()));
                    }
                    let json: serde_json::Value = resp.json().map_err(|e| e.to_string())?;
                    let tag = json["tag_name"].as_str().unwrap_or("").to_string();
                    let html = json["html_url"]
                        .as_str()
                        .unwrap_or("https://github.com/danny19862025/hyprland-studio/releases")
                        .to_string();
                    Ok(Some((tag, html)))
                })();
                let _ = tx.send(res);
            });

            let btn_w = btn.downgrade();
            let lbl_w = status_lbl.downgrade();
            let to_w = to.downgrade();
            let update_w = update_btn.downgrade();
            let latest_tag = latest_tag.clone();
            glib::timeout_add_local(std::time::Duration::from_millis(120), move || {
                match rx.try_recv() {
                    Ok(result) => {
                        if let Some(b) = btn_w.upgrade() {
                            b.set_sensitive(true);
                            b.set_label("Check for updates");
                        }
                        match result {
                            Ok(Some((tag, url))) => {
                                let current = env!("CARGO_PKG_VERSION");
                                let newer = is_newer_version(&tag, current);
                                if let Some(b) = update_w.upgrade() {
                                    b.set_visible(newer && self_update);
                                }
                                latest_tag.replace(tag.clone());
                                let msg = if newer && self_update {
                                    format!("New release available: {tag} (you have v{current}).")
                                } else if newer {
                                    format!("New release available: {tag} (you have v{current}). Follow 'How to update' below. Release notes: {url}")
                                } else {
                                    format!("Up to date (v{current}; latest release {tag}).")
                                };
                                if let Some(l) = lbl_w.upgrade() {
                                    l.set_text(&msg);
                                }
                                if let Some(t) = to_w.upgrade() {
                                    show_toast(&t, &msg);
                                }
                            }
                            Ok(None) => {
                                let msg = format!(
                                    "Running v{} (main branch build — no tagged GitHub release published yet).",
                                    env!("CARGO_PKG_VERSION")
                                );
                                if let Some(l) = lbl_w.upgrade() {
                                    l.set_text(&msg);
                                }
                                if let Some(t) = to_w.upgrade() {
                                    show_toast(&t, "You are on the latest Hyprland Studio build");
                                }
                            }
                            Err(e) => {
                                let msg = format!("Could not check updates ({e}).");
                                if let Some(l) = lbl_w.upgrade() {
                                    l.set_text(&msg);
                                }
                            }
                        }
                        glib::ControlFlow::Break
                    }
                    Err(mpsc::TryRecvError::Empty) => glib::ControlFlow::Continue,
                    Err(mpsc::TryRecvError::Disconnected) => {
                        if let Some(b) = btn_w.upgrade() {
                            b.set_sensitive(true);
                            b.set_label("Check for updates");
                        }
                        glib::ControlFlow::Break
                    }
                }
            });
        });
    }
    container.append(&updates_card);

    // 3. SYSTEM & ENVIRONMENT DETAILS CARD
    let sys_card = gtk::Box::new(gtk::Orientation::Vertical, 10);
    sys_card.add_css_class("glass-card");

    let sys_title = gtk::Label::new(Some("Application & System Info"));
    sys_title.add_css_class("section-title");
    sys_title.set_xalign(0.0);
    sys_card.append(&sys_title);

    let github_count = state.github_rices.borrow().len();
    let details: Vec<(&str, String)> = vec![
        ("Application", format!("Hyprland Studio v{}", env!("CARGO_PKG_VERSION"))),
        ("Author", "Danny Rudd (danny19862025)".to_string()),
        ("License", "MIT License".to_string()),
        ("Stack", "Rust + GTK4 + Libadwaita + Cairo".to_string()),
        (
            "Curated Catalog",
            format!(
                "{github_count} GitHub Rices · {} Instant Offline Rices · {} Supported Distros",
                builtin_rices::BUILTIN_RICES.len(),
                Distro::ALL.len()
            ),
        ),
        ("Detected OS", state.profile.pretty_name.clone()),
        (
            "Hyprland",
            state
                .profile
                .hyprland_version
                .clone()
                .unwrap_or_else(|| "Not installed yet".to_string()),
        ),
        ("Config Folder", engine::config_root().display().to_string()),
        ("Backups Folder", engine::backup_root().display().to_string()),
    ];

    for (k, v) in details {
        let row = gtk::Box::new(gtk::Orientation::Horizontal, 12);
        let kl = gtk::Label::new(Some(k));
        kl.add_css_class("caption");
        kl.set_xalign(0.0);
        kl.set_width_chars(18);
        let vl = gtk::Label::new(Some(&v));
        vl.add_css_class("mono-code");
        vl.set_xalign(0.0);
        vl.set_selectable(true);
        vl.set_wrap(true);
        vl.set_hexpand(true);
        row.append(&kl);
        row.append(&vl);
        sys_card.append(&row);
    }

    container.append(&sys_card);

    scroller.set_child(Some(&container));
    scroller
}

/// Numbered plain-language steps.
fn steps_list(steps: &[String]) -> gtk::Box {
    let list = gtk::Box::new(gtk::Orientation::Vertical, 8);
    for (i, step) in steps.iter().enumerate() {
        let l = gtk::Label::new(Some(&format!("{}.  {step}", i + 1)));
        l.set_wrap(true);
        l.set_xalign(0.0);
        list.append(&l);
    }
    list
}

/// What to do after a built-in rice was applied. A toast is too easy to miss.
fn show_applied_dialog(state: &Rc<AppState>, rice_name: &str, reloaded: bool) {
    let body = if reloaded {
        "Your new look is on.\n\n1.  Press Super+R to search for apps.\n2.  If the top bar is missing, log out and back in.\n\nDon't like it? Open Backups and click Restore."
    } else {
        "One thing left: you are not in Hyprland yet.\n\n1.  Save your work and log out.\n2.  On the login screen, choose Hyprland.\n3.  Log in and press Super+R to search for apps.\n\nDon't like it? Open Backups and click Restore."
    };
    let dialog = adw::MessageDialog::new(Some(&state.window), Some(&format!("{rice_name} is installed")), Some(body));
    dialog.add_response("ok", "OK");
    dialog.present();
}

fn show_script_review_dialog(
    state: Rc<AppState>,
    title: &str,
    description: &str,
    script_body: &str,
    snapshot_first: bool,
    // The distro the script was written for. The Instructions tab offers a
    // Run button per distro, so this can differ from the selector.
    target: Distro,
    // Plain-language steps. When given, the raw script is tucked away.
    steps: &[String],
) {
    let mut builder = gtk::Window::builder()
        .transient_for(&state.window)
        .modal(true)
        .destroy_with_parent(true)
        .title(title)
        .default_width(760)
        .default_height(540);
    if let Some(app) = state.window.application() {
        builder = builder.application(&app);
    }
    let dialog = builder.build();
    dialog.add_css_class("hyprland-studio");
    dialog.add_css_class(if state.window.has_css_class("daylight") {
        "daylight"
    } else {
        "cosmic"
    });

    let toast_overlay = adw::ToastOverlay::new();
    let outer = gtk::Box::new(gtk::Orientation::Vertical, 0);
    let hdr = adw::HeaderBar::new();
    hdr.set_title_widget(Some(&gtk::Label::new(Some(title))));
    outer.append(&hdr);

    let root = padded_vbox(18, 12);
    root.set_vexpand(true);
    let h = gtk::Label::new(Some(title));
    h.add_css_class("section-title");
    h.set_xalign(0.0);
    let d = gtk::Label::new(Some(description));
    d.add_css_class("dim-label");
    d.set_wrap(true);
    d.set_xalign(0.0);

    root.append(&h);
    root.append(&d);
    let target_now = target;
    if let Err(msg) = check_runnable_here(&state, target_now) {
        let w = gtk::Label::new(Some(&msg));
        w.add_css_class("warn-pill");
        w.set_wrap(true);
        w.set_xalign(0.0);
        root.append(&w);
    } else if target_now.is_experimental() {
        let w = gtk::Label::new(Some(&format!(
            "Experimental: {} support is best-effort — review every command before running it.",
            target_now.short_name()
        )));
        w.add_css_class("warn-pill");
        w.set_wrap(true);
        w.set_xalign(0.0);
        root.append(&w);
    }

    let cv = code_view(script_body, 280);
    cv.set_vexpand(true);
    if steps.is_empty() {
        root.append(&cv);
    } else {
        root.append(&steps_list(steps));
        let more = gtk::Expander::new(Some("Show the exact commands"));
        more.set_vexpand(true);
        more.set_child(Some(&cv));
        root.append(&more);
    }

    let btns = gtk::Box::new(gtk::Orientation::Horizontal, 10);
    btns.set_halign(gtk::Align::End);

    let cancel = gtk::Button::with_label("Cancel");
    {
        let dialog = dialog.clone();
        cancel.connect_clicked(move |_| dialog.close());
    }

    let copy_btn = gtk::Button::with_label("Copy Script");
    {
        let body = script_body.to_string();
        let to = toast_overlay.clone();
        copy_btn.connect_clicked(move |_| {
            copy_to_clipboard(&body);
            show_toast(&to, "Copied install script to clipboard");
        });
    }

    let run_btn = gtk::Button::with_label(if steps.is_empty() { "Launch in terminal" } else { "Start" });
    run_btn.add_css_class("suggested-action");
    {
        let state = state.clone();
        let body = script_body.to_string();
        let title_owned = title.to_string();
        let dialog = dialog.clone();
        let to = toast_overlay.clone();
        run_btn.connect_clicked(move |_| {
            if let Err(msg) = check_runnable_here(&state, target) {
                show_toast(&to, &msg);
                return;
            }
            if snapshot_first {
                match engine::snapshot_config_dirs(
                    &engine::config_root(),
                    &engine::backup_root(),
                    &format!("Before {title_owned}"),
                ) {
                    Ok(meta) => {
                        state.refresh_all();
                        if meta.incomplete {
                            state.toast(&format!(
                                "Saved safety backup {} — INCOMPLETE: {}",
                                meta.id,
                                meta.warnings.join("; ")
                            ));
                        } else {
                            state.toast(&format!("Saved safety backup: {}", meta.id));
                        }
                    }
                    Err(e) => {
                        // Never run a third-party installer without a backup.
                        show_toast(
                            &to,
                            &format!("Safety backup failed, installer NOT started: {e}"),
                        );
                        return;
                    }
                }
            }
            match engine::launch_script_in_terminal(target, &title_owned, &body) {
                Ok(_) => {
                    state.toast("Setup terminal opened. Follow any sudo prompts there.");
                    dialog.close();
                }
                Err(e) => show_toast(&to, &e),
            }
        });
    }

    btns.append(&cancel);
    btns.append(&copy_btn);
    btns.append(&run_btn);
    root.append(&btns);

    outer.append(&root);
    toast_overlay.set_child(Some(&outer));
    attach_escape_close(&dialog);
    dialog.set_child(Some(&toast_overlay));
    dialog.present();
}

fn show_builtin_diff_dialog(state: Rc<AppState>, rice: &'static BuiltinRice) {
    let include_nv = state.include_nvidia.get();
    let files = builtin_rices::render_builtin_files(rice, include_nv);
    let diffs = engine::build_diff_previews(&engine::config_root(), &files);
    let target = state.selected_distro.get();

    let missing_deps: Vec<String> = rice
        .dependencies
        .iter()
        .filter(|d| !distro::is_dep_installed(d))
        .map(|s| (*s).to_string())
        .collect();

    let mut builder = gtk::Window::builder()
        .transient_for(&state.window)
        .modal(true)
        .destroy_with_parent(true)
        .title(format!("Install — {}", rice.name))
        .default_width(920)
        .default_height(640);
    if let Some(app) = state.window.application() {
        builder = builder.application(&app);
    }
    let dialog = builder.build();
    dialog.add_css_class("hyprland-studio");
    dialog.add_css_class(if state.window.has_css_class("daylight") {
        "daylight"
    } else {
        "cosmic"
    });

    let root = padded_vbox(16, 10);
    let h = gtk::Label::new(Some(&format!("Install {}", rice.name)));
    h.add_css_class("section-title");
    h.set_xalign(0.0);

    let install_deps = !missing_deps.is_empty() && state.install_deps_with_builtin.get();
    let mut steps = Vec::new();
    if install_deps {
        steps.push(format!(
            "Install the missing programs in a terminal (type your password when asked): {}",
            missing_deps.join(", ")
        ));
    }
    steps.push("Save a backup of your current look".to_string());
    steps.push(format!("Put the {} look in place", rice.name));
    steps.push("If you are not in Hyprland: log out and choose Hyprland on the login screen".to_string());
    root.append(&h);
    root.append(&steps_list(&steps));
    if !install_deps && !missing_deps.is_empty() {
        let w = gtk::Label::new(Some(&format!(
            "These programs are missing and will NOT be installed: {}. Parts of the look may not work.",
            missing_deps.join(", ")
        )));
        w.add_css_class("warn-pill");
        w.set_wrap(true);
        w.set_xalign(0.0);
        root.append(&w);
    }

    // Notebook with one tab per config file showing Current vs Proposed side-by-side
    let notebook = gtk::Notebook::new();
    notebook.set_scrollable(true);
    notebook.set_vexpand(true);

    for diff in &diffs {
        let split = gtk::Box::new(gtk::Orientation::Horizontal, 10);
        split.set_homogeneous(true);
        split.set_margin_top(8);
        split.set_margin_bottom(8);
        split.set_margin_start(8);
        split.set_margin_end(8);

        let left = gtk::Box::new(gtk::Orientation::Vertical, 4);
        let l_hdr = gtk::Label::new(Some(&format!("Current ({})", diff.status)));
        l_hdr.add_css_class("caption");
        l_hdr.set_xalign(0.0);
        let l_tv = code_view(&diff.current_text, 340);
        l_tv.set_vexpand(true);
        left.append(&l_hdr);
        left.append(&l_tv);

        let right = gtk::Box::new(gtk::Orientation::Vertical, 4);
        let r_hdr = gtk::Label::new(Some("Proposed (Hyprland Studio)"));
        r_hdr.add_css_class("caption");
        r_hdr.set_xalign(0.0);
        let r_tv = code_view(&diff.proposed_text, 340);
        r_tv.set_vexpand(true);
        right.append(&r_hdr);
        right.append(&r_tv);

        split.append(&left);
        split.append(&right);

        let tab_lbl = gtk::Label::new(Some(&format!("{} [{}]", diff.rel_path, diff.status)));
        notebook.append_page(&split, Some(&tab_lbl));
    }
    let more = gtk::Expander::new(Some("Show the exact file changes"));
    more.set_vexpand(true);
    more.set_child(Some(&notebook));
    root.append(&more);

    let btns = gtk::Box::new(gtk::Orientation::Horizontal, 10);
    btns.set_halign(gtk::Align::End);

    let cancel = gtk::Button::with_label("Cancel");
    {
        let dialog = dialog.clone();
        cancel.connect_clicked(move |_| dialog.close());
    }

    let confirm = gtk::Button::with_label("Install now");
    confirm.add_css_class("suggested-action");
    {
        let state = state.clone();
        let dialog = dialog.clone();
        confirm.connect_clicked(move |_| {
            if install_deps {
                if let Err(msg) = check_runnable_here(&state, target) {
                    state.toast(&msg);
                    return;
                }
                let plan = distro::build_install_plan(
                    target,
                    &missing_deps,
                    state.profile.aur_helper.as_deref(),
                );
                let deps_script = format!(
                    "#!/usr/bin/env bash\nset -euo pipefail\n{}\n",
                    plan.combined_shell()
                );
                match engine::launch_apply_with_deps_in_terminal(
                    target,
                    rice.name,
                    Some(&deps_script),
                    &files,
                ) {
                    Ok(_) => {
                        state.toast("Opened terminal to install deps and apply rice");
                        dialog.close();
                    }
                    Err(e) => state.toast(&e),
                }
            } else {
                match engine::apply_files_with_backup(
                    &engine::config_root(),
                    &engine::backup_root(),
                    rice.name,
                    &files,
                ) {
                    Ok(_) => {
                        let reloaded = engine::try_reload_hyprland();
                        state.refresh_all();
                        show_applied_dialog(&state, rice.name, reloaded);
                        dialog.close();
                    }
                    Err(e) => state.toast(&format!("Apply failed: {e}")),
                }
            }
        });
    }

    btns.append(&cancel);
    btns.append(&confirm);
    root.append(&btns);
    dialog.set_child(Some(&root));
    dialog.present();
}

fn build_live_repo_thumbnail(
    state: Rc<AppState>,
    rice: &GithubRice,
    width: i32,
    height: i32,
) -> gtk::Button {
    let canvas = preview::PreviewCanvas::new(
        rice.palette.clone(),
        rice.bar_style.clone(),
        12.0,
        width,
        height,
        false,
    );

    // Load cached/live real GitHub preview screenshot in background
    let candidates = rice.preview_candidates();
    let (tx, rx) = mpsc::channel::<Option<(String, std::path::PathBuf)>>();
    std::thread::spawn(move || {
        let found = catalog::fetch_first_preview_image(&candidates);
        let _ = tx.send(found);
    });

    let area_weak = canvas.widget.downgrade();
    let canvas_bg = canvas.clone();
    glib::timeout_add_local(std::time::Duration::from_millis(120), move || {
        if area_weak.upgrade().is_none() {
            return glib::ControlFlow::Break;
        }
        match rx.try_recv() {
            Ok(Some((url, path))) => {
                let contain = url.contains("opengraph.githubassets.com");
                canvas_bg.set_image_file(&path, contain, width * 2, height * 2);
                glib::ControlFlow::Break
            }
            Ok(None) | Err(mpsc::TryRecvError::Disconnected) => glib::ControlFlow::Break,
            Err(mpsc::TryRecvError::Empty) => glib::ControlFlow::Continue,
        }
    });

    let btn = gtk::Button::new();
    btn.add_css_class("preview-click-btn");
    btn.set_hexpand(false);
    btn.set_vexpand(false);
    btn.set_halign(gtk::Align::Start);
    btn.set_valign(gtk::Align::Center);
    btn.set_tooltip_text(Some("Click to open full GitHub repository preview (screenshots, README & files)"));
    btn.set_child(Some(&canvas.widget));
    {
        let rice = rice.clone();
        btn.connect_clicked(move |_| show_repo_preview_dialog(state.clone(), rice.clone()));
    }
    btn
}

fn show_repo_preview_dialog(state: Rc<AppState>, rice: GithubRice) {
    let target = state.selected_distro.get();
    let mut builder = gtk::Window::builder()
        .transient_for(&state.window)
        .modal(true)
        .destroy_with_parent(true)
        .title(format!("Repo Preview — {}", rice.name))
        .default_width(920)
        .default_height(700);
    if let Some(app) = state.window.application() {
        builder = builder.application(&app);
    }
    let dialog = builder.build();
    dialog.add_css_class("hyprland-studio");
    dialog.add_css_class(if state.window.has_css_class("daylight") {
        "daylight"
    } else {
        "cosmic"
    });

    let toast_overlay = adw::ToastOverlay::new();
    let outer = gtk::Box::new(gtk::Orientation::Vertical, 0);

    let hdr = adw::HeaderBar::new();
    let hdr_title = gtk::Label::new(Some(&format!("Repo Preview — {}", rice.name)));
    hdr_title.add_css_class("heading");
    hdr.set_title_widget(Some(&hdr_title));
    outer.append(&hdr);

    let root = padded_vbox(16, 10);
    root.set_vexpand(true);

    // Header row
    let head = gtk::Box::new(gtk::Orientation::Horizontal, 10);
    let title_col = gtk::Box::new(gtk::Orientation::Vertical, 2);
    title_col.set_hexpand(true);
    let title_lbl = gtk::Label::new(Some(&rice.name));
    title_lbl.add_css_class("section-title");
    title_lbl.set_xalign(0.0);
    let repo_lbl = gtk::Label::new(Some(&format!(
        "{}  ·  {}  ·  {}",
        rice.repo,
        rice.shell_engine,
        rice.compat_label(target)
    )));
    repo_lbl.add_css_class("caption");
    repo_lbl.add_css_class("mono-code");
    repo_lbl.set_xalign(0.0);
    title_col.append(&title_lbl);
    title_col.append(&repo_lbl);

    let refresh_btn = gtk::Button::with_label("Refresh");
    head.append(&title_col);
    head.append(&refresh_btn);
    root.append(&head);

    // Live metadata pills row
    let meta_flow = gtk::FlowBox::new();
    meta_flow.set_selection_mode(gtk::SelectionMode::None);
    meta_flow.set_row_spacing(6);
    meta_flow.set_column_spacing(6);
    meta_flow.set_max_children_per_line(10);
    let loading_pill = gtk::Label::new(Some("Loading live GitHub repository metadata…"));
    loading_pill.add_css_class("cyan-pill");
    meta_flow.insert(&loading_pill, -1);
    root.append(&meta_flow);

    // Fixed-height screenshot gallery viewer (NEVER inflates past 235px tall!)
    let gallery_card = gtk::Box::new(gtk::Orientation::Vertical, 8);
    gallery_card.add_css_class("glass-card");
    gallery_card.add_css_class("compact-card");

    let hero_canvas = preview::PreviewCanvas::new(
        rice.palette.clone(),
        rice.bar_style.clone(),
        12.0,
        560,
        230,
        true,
    );
    gallery_card.append(&hero_canvas.widget);

    let nav_row = gtk::Box::new(gtk::Orientation::Horizontal, 8);
    let prev_btn = gtk::Button::with_label("◀ Prev");
    let next_btn = gtk::Button::with_label("Next ▶");
    let img_caption = gtk::Label::new(Some("Loading screenshot preview…"));
    img_caption.add_css_class("caption");
    img_caption.set_hexpand(true);
    img_caption.set_xalign(0.5);
    img_caption.set_ellipsize(gtk::pango::EllipsizeMode::Middle);
    nav_row.append(&prev_btn);
    nav_row.append(&img_caption);
    nav_row.append(&next_btn);
    gallery_card.append(&nav_row);
    root.append(&gallery_card);

    let gallery_urls = Rc::new(RefCell::new(rice.preview_candidates()));
    let gallery_idx = Rc::new(Cell::new(0usize));

    let load_gallery_index: Rc<dyn Fn(usize)> = {
        let gallery_urls = gallery_urls.clone();
        let gallery_idx = gallery_idx.clone();
        let hero_canvas = hero_canvas.clone();
        let img_caption = img_caption.clone();
        let prev_btn = prev_btn.clone();
        let next_btn = next_btn.clone();
        Rc::new(move |idx: usize| {
            let urls = gallery_urls.borrow().clone();
            let total = urls.len();
            if total == 0 {
                img_caption.set_text("No external preview images — showing vector mockup");
                prev_btn.set_sensitive(false);
                next_btn.set_sensitive(false);
                return;
            }
            let idx = idx % total;
            gallery_idx.set(idx);
            prev_btn.set_sensitive(total > 1);
            next_btn.set_sensitive(total > 1);
            let url = urls[idx].clone();
            img_caption.set_text(&format!("Preview {}/{} · Loading…", idx + 1, total));

            let (tx, rx) = mpsc::channel::<Result<std::path::PathBuf, String>>();
            let url_bg = url.clone();
            std::thread::spawn(move || {
                let _ = tx.send(catalog::fetch_cached_image(&url_bg));
            });

            let area_w = hero_canvas.widget.downgrade();
            let canvas_c = hero_canvas.clone();
            let cap_w = img_caption.downgrade();
            glib::timeout_add_local(std::time::Duration::from_millis(100), move || {
                let (Some(_), Some(cap)) = (area_w.upgrade(), cap_w.upgrade()) else {
                    return glib::ControlFlow::Break;
                };
                match rx.try_recv() {
                    Ok(Ok(path)) => {
                        if canvas_c.set_image_file(&path, true, 1280, 640) {
                            cap.set_text(&format!("Preview {}/{} · {}", idx + 1, total, url));
                        } else {
                            canvas_c.clear_image();
                            cap.set_text(&format!(
                                "Preview {}/{} unavailable (showing mockup)",
                                idx + 1,
                                total
                            ));
                        }
                        glib::ControlFlow::Break
                    }
                    Ok(Err(_)) | Err(mpsc::TryRecvError::Disconnected) => {
                        canvas_c.clear_image();
                        cap.set_text(&format!(
                            "Preview {}/{} unavailable offline (showing mockup)",
                            idx + 1,
                            total
                        ));
                        glib::ControlFlow::Break
                    }
                    Err(mpsc::TryRecvError::Empty) => glib::ControlFlow::Continue,
                }
            });
        })
    };

    {
        let load = load_gallery_index.clone();
        let idx = gallery_idx.clone();
        let urls = gallery_urls.clone();
        prev_btn.connect_clicked(move |_| {
            let len = urls.borrow().len().max(1);
            let cur = idx.get();
            load((cur + len - 1) % len);
        });
    }
    {
        let load = load_gallery_index.clone();
        let idx = gallery_idx.clone();
        next_btn.connect_clicked(move |_| {
            load(idx.get() + 1);
        });
    }
    load_gallery_index(0);

    // 3 Tabs: README, Repo Files, Distro Install Plan
    let notebook = gtk::Notebook::new();
    notebook.set_vexpand(true);

    let readme_tv = gtk::TextView::new();
    readme_tv.set_editable(false);
    readme_tv.set_monospace(true);
    readme_tv.set_wrap_mode(gtk::WrapMode::WordChar);
    readme_tv.set_left_margin(12);
    readme_tv.set_right_margin(12);
    readme_tv.set_top_margin(10);
    readme_tv.set_bottom_margin(10);
    readme_tv.add_css_class("mono-code");
    readme_tv.buffer().set_text("Fetching README.md from GitHub…");
    let readme_sc = gtk::ScrolledWindow::new();
    readme_sc.set_vexpand(true);
    readme_sc.add_css_class("code-frame");
    readme_sc.set_child(Some(&readme_tv));
    notebook.append_page(&readme_sc, Some(&gtk::Label::new(Some("README"))));

    let files_box = padded_vbox(10, 4);
    let files_loading = gtk::Label::new(Some("Fetching repository file tree…"));
    files_loading.add_css_class("dim-label");
    files_loading.set_xalign(0.0);
    files_box.append(&files_loading);
    let files_sc = scrolled_page();
    files_sc.add_css_class("code-frame");
    files_sc.set_child(Some(&files_box));
    notebook.append_page(&files_sc, Some(&gtk::Label::new(Some("Repository Files"))));

    let install_script = rice.build_install_script(target, state.profile.aur_helper.as_deref(), true);
    let plan_view = code_view(&install_script, 140);
    plan_view.set_vexpand(true);
    notebook.append_page(
        &plan_view,
        Some(&gtk::Label::new(Some(&format!(
            "Install Plan ({})",
            target.short_name()
        )))),
    );
    root.append(&notebook);

    // Loader function for live repo metadata, files & README
    let load_repo_data: Rc<dyn Fn(bool)> = {
        let rice = rice.clone();
        let meta_flow = meta_flow.clone();
        let readme_tv = readme_tv.clone();
        let files_box = files_box.clone();
        let refresh_btn = refresh_btn.clone();
        let to = toast_overlay.clone();
        let state = state.clone();
        Rc::new(move |force: bool| {
            if force {
                refresh_btn.set_sensitive(false);
                refresh_btn.set_label("Refreshing…");
            }
            let (tx, rx) = mpsc::channel::<Result<catalog::RepoPreviewData, String>>();
            let rice_bg = rice.clone();
            std::thread::spawn(move || {
                let _ = tx.send(catalog::fetch_repo_preview(&rice_bg, force));
            });

            let mf_w = meta_flow.downgrade();
            let rt_w = readme_tv.downgrade();
            let fb_w = files_box.downgrade();
            let rb_w = refresh_btn.downgrade();
            let to_w = to.downgrade();
            let rice_id = rice.id.clone();
            let rice_desc = rice.description.clone();
            let rice_highlights = rice.highlights.clone();
            let state = state.clone();
            glib::timeout_add_local(std::time::Duration::from_millis(120), move || {
                let (Some(mf), Some(rt), Some(fb)) = (mf_w.upgrade(), rt_w.upgrade(), fb_w.upgrade())
                else {
                    return glib::ControlFlow::Break;
                };
                match rx.try_recv() {
                    Ok(Ok(data)) => {
                        if let Some(rb) = rb_w.upgrade() {
                            rb.set_sensitive(true);
                            rb.set_label("Refresh");
                        }
                        if force
                            && let Some(t) = to_w.upgrade()
                        {
                            show_toast(&t, "Refreshed GitHub repository data");
                        }
                        while let Some(c) = mf.first_child() {
                            mf.remove(&c);
                        }
                        let pills = [
                            (format!("{} stars", data.stars), "star-pill"),
                            (format!("⑂ {} forks", data.forks), "cyan-pill"),
                            (data.language.clone(), "violet-pill"),
                            (format!("License: {}", data.license), "tag-chip"),
                            (format!("Branch: {}", data.default_branch), "tag-chip"),
                            (format!("Updated: {}", data.updated_at), "ok-pill"),
                        ];
                        for (txt, cls) in pills {
                            let l = gtk::Label::new(Some(&txt));
                            l.add_css_class(cls);
                            mf.insert(&l, -1);
                        }
                        for topic in data.topics.iter().take(6) {
                            let t = gtk::Label::new(Some(&format!("#{topic}")));
                            t.add_css_class("tag-chip");
                            mf.insert(&t, -1);
                        }

                        // Sync refreshed star count back into catalog state
                        for r in state.github_rices.borrow_mut().iter_mut() {
                            if r.id == rice_id {
                                r.stars = data.stars;
                            }
                        }

                        // Populate README
                        let mut readme_header = format!("{}\n", data.description);
                        if !data.homepage.is_empty() {
                            readme_header.push_str(&format!("Homepage: {}\n", data.homepage));
                        }
                        readme_header.push_str("────────────────────────────────────────────────────\n\n");
                        readme_header.push_str(&data.readme_text);
                        rt.buffer().set_text(&readme_header);

                        // Populate top-level repository files
                        clear_box(&fb);
                        if data.files.is_empty() {
                            let empty = gtk::Label::new(Some("No top-level files returned by GitHub API."));
                            empty.add_css_class("dim-label");
                            empty.set_xalign(0.0);
                            fb.append(&empty);
                        } else {
                            for entry in &data.files {
                                let row = gtk::Box::new(gtk::Orientation::Horizontal, 8);
                                let icon_img = gtk::Image::from_icon_name(if entry.kind == "dir" {
                                    "folder-symbolic"
                                } else {
                                    "text-x-generic-symbolic"
                                });
                                icon_img.set_pixel_size(14);
                                icon_img.add_css_class("dim-label");
                                let name = gtk::Label::new(Some(&entry.name));
                                name.add_css_class("mono-code");
                                name.set_xalign(0.0);
                                name.set_hexpand(true);
                                let size_txt = if entry.kind == "dir" {
                                    "directory".to_string()
                                } else {
                                    engine::format_bytes(entry.size)
                                };
                                let size_lbl = gtk::Label::new(Some(&size_txt));
                                size_lbl.add_css_class("caption");
                                row.append(&icon_img);
                                row.append(&name);
                                row.append(&size_lbl);
                                fb.append(&row);
                            }
                        }
                        glib::ControlFlow::Break
                    }
                    Ok(Err(e)) => {
                        if let Some(rb) = rb_w.upgrade() {
                            rb.set_sensitive(true);
                            rb.set_label("Refresh");
                        }
                        while let Some(c) = mf.first_child() {
                            mf.remove(&c);
                        }
                        let err_pill = gtk::Label::new(Some(&format!(
                            "Offline / API unavailable ({e}) — showing bundled info"
                        )));
                        err_pill.add_css_class("warn-pill");
                        mf.insert(&err_pill, -1);
                        rt.buffer().set_text(&format!(
                            "{}\n\nHighlights:\n{}\n\n(Connect to the internet to fetch the full live README and file tree.)",
                            rice_desc,
                            rice_highlights
                                .iter()
                                .map(|h| format!("• {h}"))
                                .collect::<Vec<_>>()
                                .join("\n")
                        ));
                        clear_box(&fb);
                        let lbl = gtk::Label::new(Some("Repository file tree requires internet access."));
                        lbl.add_css_class("dim-label");
                        lbl.set_xalign(0.0);
                        fb.append(&lbl);
                        glib::ControlFlow::Break
                    }
                    Err(mpsc::TryRecvError::Empty) => glib::ControlFlow::Continue,
                    Err(mpsc::TryRecvError::Disconnected) => {
                        if let Some(rb) = rb_w.upgrade() {
                            rb.set_sensitive(true);
                            rb.set_label("Refresh");
                        }
                        glib::ControlFlow::Break
                    }
                }
            });
        })
    };

    {
        let load = load_repo_data.clone();
        refresh_btn.connect_clicked(move |_| load(true));
    }
    load_repo_data(false);

    // Footer buttons (always pinned visibly at the bottom of the dialog)
    let footer = gtk::Box::new(gtk::Orientation::Horizontal, 8);
    let gh_btn = gtk::Button::with_label("Open on GitHub ↗");
    {
        let url = rice.github_url();
        let to = toast_overlay.clone();
        gh_btn.connect_clicked(move |_| {
            open_external_url(&url, &to);
        });
    }

    let copy_btn = gtk::Button::with_label("Copy Install Plan");
    {
        let to = toast_overlay.clone();
        let script = install_script.clone();
        copy_btn.connect_clicked(move |_| {
            copy_to_clipboard(&script);
            show_toast(&to, "Copied install plan to clipboard");
        });
    }

    let spacer = gtk::Box::new(gtk::Orientation::Horizontal, 0);
    spacer.set_hexpand(true);

    let close_btn = gtk::Button::with_label("Close");
    {
        let dialog = dialog.clone();
        close_btn.connect_clicked(move |_| dialog.close());
    }

    let rice_btn = gtk::Button::with_label(rice.install_kind(target).action());
    rice_btn.add_css_class("suggested-action");
    {
        let state = state.clone();
        let rice = rice.clone();
        let script = install_script.clone();
        let dialog = dialog.clone();
        rice_btn.connect_clicked(move |_| {
            dialog.close();
            let state = state.clone();
            let rice = rice.clone();
            let script = script.clone();
            glib::idle_add_local_once(move || {
                show_script_review_dialog(
                    state,
                    &format!("{} — {}", rice.install_kind(target).action(), rice.name),
                    "Click Start. A terminal opens and takes you through these steps:",
                    &script,
                    true,
                    target,
                    &rice.install_steps(target),
                );
            });
        });
    }

    footer.append(&gh_btn);
    footer.append(&copy_btn);
    footer.append(&spacer);
    footer.append(&close_btn);
    footer.append(&rice_btn);
    root.append(&footer);

    outer.append(&root);
    toast_overlay.set_child(Some(&outer));
    attach_escape_close(&dialog);
    dialog.set_child(Some(&toast_overlay));
    dialog.present();
}

fn padded_vbox(pad: i32, spacing: i32) -> gtk::Box {
    let b = gtk::Box::new(gtk::Orientation::Vertical, spacing);
    b.set_margin_top(pad);
    b.set_margin_bottom(pad);
    b.set_margin_start(pad);
    b.set_margin_end(pad);
    b
}

fn scrolled_page() -> gtk::ScrolledWindow {
    let sc = gtk::ScrolledWindow::new();
    sc.set_policy(gtk::PolicyType::Never, gtk::PolicyType::Automatic);
    sc.set_hexpand(true);
    sc.set_vexpand(true);
    sc
}

fn code_view(text: &str, min_height: i32) -> gtk::ScrolledWindow {
    let tv = gtk::TextView::new();
    tv.set_editable(false);
    tv.set_monospace(true);
    tv.set_wrap_mode(gtk::WrapMode::WordChar);
    tv.set_left_margin(10);
    tv.set_right_margin(10);
    tv.set_top_margin(8);
    tv.set_bottom_margin(8);
    tv.add_css_class("mono-code");
    tv.buffer().set_text(text);

    let sc = gtk::ScrolledWindow::new();
    sc.set_min_content_height(min_height);
    sc.add_css_class("code-frame");
    sc.set_child(Some(&tv));
    sc
}

fn clear_box(b: &gtk::Box) {
    while let Some(child) = b.first_child() {
        b.remove(&child);
    }
}

fn copy_to_clipboard(text: &str) {
    if let Some(display) = gdk::Display::default() {
        display.clipboard().set_text(text);
    }
}

/// The distro dropdown lets you *preview* any distro's commands, but running
/// them only makes sense on a machine that actually is that distro.
fn check_runnable_here(state: &AppState, target: Distro) -> Result<(), String> {
    let here = state.profile.distro;
    if target == here || (target == Distro::NixUniversal && state.profile.has_nix) {
        return Ok(());
    }
    Err(format!(
        "These are {} commands, but this machine runs {}. Switch the Distro selector back to {} to run them here, or use Copy Script to run them on a {} machine.",
        target.short_name(),
        here.short_name(),
        here.short_name(),
        target.short_name()
    ))
}

/// True when `latest` (a release tag like "v0.2.0") is newer than `current`.
pub(crate) fn is_newer_version(latest: &str, current: &str) -> bool {
    fn parse(v: &str) -> Vec<u64> {
        v.trim()
            .trim_start_matches(['v', 'V'])
            .split(['.', '-', '+'])
            .map_while(|p| p.parse().ok())
            .collect()
    }
    let (l, c) = (parse(latest), parse(current));
    if l.is_empty() {
        return false;
    }
    let n = l.len().max(c.len());
    let pad = |v: &[u64]| (0..n).map(|i| v.get(i).copied().unwrap_or(0)).collect::<Vec<_>>();
    pad(&l) > pad(&c)
}

/// True when `exe` is the copy `scripts/install.sh` manages, so re-running it updates this app.
/// Nix, `cargo run` and non-x86_64 builds must be updated the way they were installed.
pub(crate) fn can_self_update(exe: &Path, home: &Path) -> bool {
    // Resolve the folder only: /home may be a symlink, but a symlinked binary is not ours.
    cfg!(target_arch = "x86_64")
        && home
            .join(".local/bin")
            .canonicalize()
            .is_ok_and(|dir| dir.join("hyprland-studio") == exe)
}

/// How to update this copy, depending on how it was installed.
pub(crate) fn update_steps(exe: &Path, self_update: bool) -> &'static str {
    if self_update {
        "1.  Click 'Check for updates'.\n2.  If there is a new version, click 'Update now'.\n3.  Close Hyprland Studio and open it again."
    } else if exe.starts_with("/nix/store") {
        "You installed this app with Nix.\n\n1.  Open a terminal and run:  nix profile upgrade hyprland-studio\n2.  If it is part of your NixOS config, run  nix flake update  there and rebuild instead.\n3.  Close Hyprland Studio and open it again."
    } else {
        "You built this app from source.\n\n1.  Close Hyprland Studio and open a terminal in its source folder.\n2.  Run:  git pull\n3.  Run:  cargo build --release\n4.  Open it again:  ./target/release/hyprland-studio"
    }
}

/// Install a release with the bundled installer, which verifies its SHA-256 checksum.
fn install_release(tag: &str) -> Result<(), String> {
    let out = std::process::Command::new("bash")
        .args(["-c", INSTALL_SCRIPT, "install.sh", "--version", tag])
        .output()
        .map_err(|e| e.to_string())?;
    if out.status.success() {
        return Ok(());
    }
    let err = String::from_utf8_lossy(&out.stderr);
    Err(err.lines().last().unwrap_or("the installer failed").trim_start_matches("error: ").to_string())
}

fn show_toast(overlay: &adw::ToastOverlay, msg: &str) {
    let escaped = glib::markup_escape_text(msg);
    let t = adw::Toast::new(&escaped);
    t.set_timeout(4);
    overlay.add_toast(t);
}

fn attach_escape_close(window: &gtk::Window) {
    let key = gtk::EventControllerKey::new();
    let w = window.clone();
    key.connect_key_pressed(move |_, keyval, _, _| {
        if keyval == gdk::Key::Escape {
            w.close();
            return glib::Propagation::Stop;
        }
        glib::Propagation::Proceed
    });
    window.add_controller(key);
}

fn open_external_url(url: &str, toast_overlay: &adw::ToastOverlay) {
    // Prefer xdg-open (works reliably across KDE Plasma, Hyprland, GNOME, Sway, Xfce)
    if let Ok(mut child) = std::process::Command::new("xdg-open")
        .arg(url)
        .stdin(std::process::Stdio::null())
        .stdout(std::process::Stdio::null())
        .stderr(std::process::Stdio::null())
        .spawn()
    {
        std::thread::spawn(move || {
            let _ = child.wait();
        });
        show_toast(toast_overlay, &format!("Opening {url}"));
        return;
    }

    if gio::AppInfo::launch_default_for_uri(url, None::<&gio::AppLaunchContext>).is_ok() {
        show_toast(toast_overlay, &format!("Opening {url}"));
    } else {
        copy_to_clipboard(url);
        show_toast(toast_overlay, &format!("Copied link to clipboard: {url}"));
    }
}

#[cfg(test)]
mod screenshot_tests {
    use super::*;
    use std::time::{Duration, Instant};

    fn pump(duration: Duration) {
        let ctx = glib::MainContext::default();
        let end = Instant::now() + duration;
        while Instant::now() < end {
            while ctx.pending() {
                ctx.iteration(false);
            }
            std::thread::sleep(Duration::from_millis(16));
        }
    }

    fn save_widget_png(win: &gtk::Window, dest: &std::path::Path) {
        let paintable = gtk::WidgetPaintable::new(Some(win));
        let snapshot = gtk::Snapshot::new();
        paintable.snapshot(
            &snapshot,
            f64::from(win.width()),
            f64::from(win.height()),
        );
        let node = snapshot.to_node().expect("render node");
        let renderer = gtk::gsk::Renderer::for_surface(&win.surface().expect("surface"))
            .expect("gsk renderer");
        renderer
            .render_texture(&node, None)
            .save_to_png(dest)
            .expect("save screenshot png");
        renderer.unrealize();
    }

    #[test]
    #[ignore = "requires a graphical desktop; writes docs screenshots to assets/screenshots/"]
    fn capture_docs_screenshots() {
        let out_dir = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .join("assets/screenshots");
        std::fs::create_dir_all(&out_dir).unwrap();

        let app = adw::Application::builder()
            .application_id("io.github.hyprlandstudio.ScreenshotCapture")
            .flags(gio::ApplicationFlags::NON_UNIQUE)
            .build();
        app.register(None::<&gio::Cancellable>).unwrap();
        apply_app_theme();

        let h = build_main_window(&app);
        h.window.set_default_size(1200, 780);
        h.window.present();
        // Let layout, Cairo canvases, and cached preview images finish painting
        pump(Duration::from_millis(900));

        let shots = [
            ("instructions", "instructions.png"),
            ("overview", "overview.png"),
            ("github", "github-rices.png"),
            ("builtin", "instant-rices.png"),
            ("deps", "universal-deps.png"),
            ("backups", "backups.png"),
            ("about", "about.png"),
        ];

        for (tab, filename) in shots {
            h.stack.set_visible_child_name(tab);
            pump(Duration::from_millis(450));
            save_widget_png(h.window.upcast_ref(), &out_dir.join(filename));
        }
        h.window.close();
        pump(Duration::from_millis(100));
    }

    #[test]
    #[ignore = "requires graphical desktop + /tmp XDG sandbox; writes real app frames to video-output/work/gui/"]
    fn capture_video_demo_frames() {
        // Hard safety guard: never touch real ~/.config
        assert!(
            engine::config_root().starts_with("/tmp/"),
            "Set XDG_CONFIG_HOME=/tmp/... before running capture_video_demo_frames"
        );
        assert!(
            engine::data_root().starts_with("/tmp/"),
            "Set XDG_DATA_HOME=/tmp/... before running capture_video_demo_frames"
        );

        let out_dir = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .join("video-output/work/gui");
        std::fs::create_dir_all(&out_dir).unwrap();

        let app = adw::Application::builder()
            .application_id("io.github.hyprlandstudio.VideoDemoCapture")
            .flags(gio::ApplicationFlags::NON_UNIQUE)
            .build();
        app.register(None::<&gio::Cancellable>).unwrap();
        apply_app_theme();

        let h = build_main_window(&app);
        h.stack.set_transition_duration(0);
        h.window.set_default_size(1360, 820);
        h.window.present();
        pump(Duration::from_millis(900));

        // 1. Instructions & Guide (Cosmic Dark)
        h.stack.set_visible_child_name("instructions");
        pump(Duration::from_millis(500));
        save_widget_png(h.window.upcast_ref(), &out_dir.join("01_instructions.png"));

        // 2. Instructions & Guide (Daylight toggle)
        h.theme_btn.set_active(true);
        pump(Duration::from_millis(450));
        save_widget_png(h.window.upcast_ref(), &out_dir.join("02_instructions_daylight.png"));
        h.theme_btn.set_active(false);
        pump(Duration::from_millis(350));

        // 3. Overview & 1-Click (Arch Linux Primary)
        h.stack.set_visible_child_name("overview");
        pump(Duration::from_millis(500));
        save_widget_png(h.window.upcast_ref(), &out_dir.join("03_overview_arch.png"));

        // 4. Overview & 1-Click switched to Fedora (Experimental preview)
        if let Some(pos) = Distro::ALL.iter().position(|&d| d == Distro::Fedora) {
            h.distro_dropdown.set_selected(pos as u32);
            pump(Duration::from_millis(500));
            save_widget_png(h.window.upcast_ref(), &out_dir.join("04_overview_fedora.png"));
        }

        // 5. Universal Deps switched to NixOS (declarative module preview)
        if let Some(pos) = Distro::ALL.iter().position(|&d| d == Distro::NixOS) {
            h.distro_dropdown.set_selected(pos as u32);
            h.stack.set_visible_child_name("deps");
            pump(Duration::from_millis(550));
            save_widget_png(h.window.upcast_ref(), &out_dir.join("05_deps_nixos.png"));
        }

        // Restore Arch target
        if let Some(pos) = Distro::ALL.iter().position(|&d| d == Distro::Arch) {
            h.distro_dropdown.set_selected(pos as u32);
            pump(Duration::from_millis(300));
        }

        // 6. GitHub Top Rices (27)
        h.stack.set_visible_child_name("github");
        pump(Duration::from_millis(650));
        save_widget_png(h.window.upcast_ref(), &out_dir.join("06_github_catalog.png"));

        // 7. Real Repo Preview modal for The HyDE Project (Hyprdots)
        let hyde = h
            .state
            .github_rices
            .borrow()
            .iter()
            .find(|r| r.id == "hyde-project")
            .cloned()
            .expect("hyde-project in catalog");
        show_repo_preview_dialog(h.state.clone(), hyde);
        pump(Duration::from_millis(2800));
        for w in app.windows() {
            if w.title().as_deref().unwrap_or("").starts_with("Repo Preview") {
                save_widget_png(&w, &out_dir.join("07_repo_preview_modal.png"));
                w.close();
                break;
            }
        }
        pump(Duration::from_millis(450));

        // 8. Instant Rices (7)
        h.stack.set_visible_child_name("builtin");
        pump(Duration::from_millis(500));
        save_widget_png(h.window.upcast_ref(), &out_dir.join("08_instant_rices.png"));

        // 9. Real Two-Column Side-by-Side Diff Preview modal for Catppuccin Mocha
        let cat = builtin_rices::find_builtin("catppuccin-mocha").expect("catppuccin-mocha");
        show_builtin_diff_dialog(h.state.clone(), cat);
        pump(Duration::from_millis(650));
        for w in app.windows() {
            if w.title().as_deref().unwrap_or("").starts_with("Install — ") {
                save_widget_png(&w, &out_dir.join("09_diff_preview_modal.png"));
                w.close();
                break;
            }
        }
        pump(Duration::from_millis(350));

        // 10. Apply Catppuccin Mocha atomically into /tmp sandbox -> Backups & Rollback
        let files = builtin_rices::render_builtin_files(cat, false);
        let backup_meta = engine::apply_files_with_backup(
            &engine::config_root(),
            &engine::backup_root(),
            cat.name,
            &files,
        )
        .expect("sandbox apply");
        h.state.refresh_all();
        h.stack.set_visible_child_name("backups");
        pump(Duration::from_millis(750));
        save_widget_png(h.window.upcast_ref(), &out_dir.join("10_backups_after_apply.png"));

        // 11. Restore Backup cleanly inside /tmp sandbox -> Backups & Rollback
        engine::restore_backup(&engine::config_root(), &engine::backup_root(), &backup_meta.id)
            .expect("sandbox restore");
        h.state.refresh_all();
        pump(Duration::from_millis(650));
        save_widget_png(h.window.upcast_ref(), &out_dir.join("11_backups_after_restore.png"));

        // 12. About tab
        h.stack.set_visible_child_name("about");
        pump(Duration::from_millis(450));
        save_widget_png(h.window.upcast_ref(), &out_dir.join("12_about.png"));

        h.window.close();
        pump(Duration::from_millis(120));
    }
}
