mod animate;
mod builtin_rices;
mod catalog;
mod distro;
mod engine;
mod preview;
mod ui;

use distro::Distro;
use std::{path::PathBuf, process::ExitCode};

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    if args.is_empty() {
        let code = ui::run_gui();
        return if code == gtk::glib::ExitCode::SUCCESS {
            ExitCode::SUCCESS
        } else {
            ExitCode::FAILURE
        };
    }

    match args[0].as_str() {
        "-h" | "--help" => {
            print_help();
            ExitCode::SUCCESS
        }
        "--detect" => {
            let profile = distro::detect_system();
            if args.iter().any(|a| a == "--json") {
                println!(
                    "{}",
                    serde_json::to_string_pretty(&profile).unwrap_or_default()
                );
            } else {
                println!("Hyprland Studio — System Detection");
                println!("  OS:             {} ({})", profile.pretty_name, profile.os_id);
                println!("  Distro Target:  {}", profile.distro.display_name());
                println!("  Support Tier:   {}", profile.distro.support_tier().label());
                println!("  Package Mgr:    {}", profile.distro.package_manager());
                println!(
                    "  AUR Helper:     {}",
                    profile.aur_helper.as_deref().unwrap_or("none")
                );
                println!("  Nix installed:  {}", profile.has_nix);
                println!("  NVIDIA GPU:     {}", profile.has_nvidia);
                println!("  In Hyprland:    {}", profile.in_hyprland_session);
                println!(
                    "  Hyprland Ver:   {}",
                    profile.hyprland_version.as_deref().unwrap_or("not installed")
                );
                println!(
                    "  Terminal:       {}",
                    profile.terminal_cmd.as_deref().unwrap_or("none detected")
                );
            }
            ExitCode::SUCCESS
        }
        "--list-rices" => {
            let rices = catalog::load_github_rices();
            println!("=== Top {} Curated GitHub Hyprland Rices ===", rices.len());
            for (i, r) in rices.iter().enumerate() {
                println!(
                    "{:>2}. {:<40} ★ {:<6} [{}] ({}) — native: {}{}",
                    i + 1,
                    r.name,
                    r.formatted_stars(),
                    r.shell_engine,
                    r.repo,
                    r.native_distros.join(", "),
                    if r.archived { "  [ARCHIVED]" } else { "" }
                );
            }
            println!(
                "\n=== {} Instant Universal Built-in Rices ===",
                builtin_rices::BUILTIN_RICES.len()
            );
            for (i, b) in builtin_rices::BUILTIN_RICES.iter().enumerate() {
                println!(
                    "{:>2}. {:<34} [id: {}] — {}",
                    i + 1,
                    b.name,
                    b.id,
                    b.tagline
                );
            }
            ExitCode::SUCCESS
        }
        "--apply-builtin" => {
            let Some(id) = args.get(1) else {
                eprintln!("Usage: hyprland-studio --apply-builtin <id> [--lua] [--nvidia]");
                return ExitCode::FAILURE;
            };
            let Some(rice) = builtin_rices::find_builtin(id) else {
                eprintln!("Unknown built-in rice ID: {id}. Run `hyprland-studio --list-rices` to see IDs.");
                return ExitCode::FAILURE;
            };
            let use_lua = args.iter().any(|a| a == "--lua") && rice.supports_lua;
            let nvidia = args.iter().any(|a| a == "--nvidia");
            let files = builtin_rices::render_builtin_files(rice, use_lua, nvidia);
            match engine::apply_files_with_backup(
                &engine::config_root(),
                &engine::backup_root(),
                rice.name,
                &files,
            ) {
                Ok(meta) => {
                    let reloaded = engine::try_reload_hyprland();
                    println!(
                        "Applied '{}' ({} files). Backup saved: {}{}",
                        rice.name,
                        files.len(),
                        meta.id,
                        if reloaded { " (Hyprland reloaded)" } else { "" }
                    );
                    ExitCode::SUCCESS
                }
                Err(e) => {
                    eprintln!("Error applying built-in rice: {e}");
                    ExitCode::FAILURE
                }
            }
        }
        "--plan-deps" => {
            let target = args
                .get(1)
                .and_then(|s| Distro::from_id(s))
                .unwrap_or_else(|| distro::detect_system().distro);
            let deps: Vec<String> = distro::core_dep_ids()
                .into_iter()
                .map(String::from)
                .collect();
            let aur_helper = ["paru", "yay"]
                .into_iter()
                .find(|h| distro::command_exists(h));
            let plan = distro::build_install_plan(target, &deps, aur_helper);
            println!(
                "# Hyprland Studio Core Dependency Plan for {} ({})",
                target.display_name(),
                target.package_manager()
            );
            println!("{}", plan.combined_shell());
            for note in &plan.notes {
                println!("# Note: {note}");
            }
            ExitCode::SUCCESS
        }
        "--nixos-module" => {
            let deps: Vec<String> = distro::core_dep_ids()
                .into_iter()
                .map(String::from)
                .collect();
            let nvidia = args.iter().any(|a| a == "--nvidia");
            print!("{}", distro::generate_nixos_module(&deps, nvidia));
            ExitCode::SUCCESS
        }
        "--apply-job" => {
            let Some(path) = args.get(1) else {
                eprintln!("Usage: hyprland-studio --apply-job <job.json>");
                return ExitCode::FAILURE;
            };
            match engine::run_apply_job(&PathBuf::from(path)) {
                Ok(meta) => {
                    println!(
                        "Applied '{}' cleanly. Backup saved: {} ({} backed-up, {} introduced)",
                        meta.rice_name,
                        meta.id,
                        meta.saved_files.len(),
                        meta.introduced_files.len()
                    );
                    ExitCode::SUCCESS
                }
                Err(e) => {
                    eprintln!("Error applying rice job: {e}");
                    ExitCode::FAILURE
                }
            }
        }
        other => {
            eprintln!("Unknown option: {other}\n");
            print_help();
            ExitCode::FAILURE
        }
    }
}

fn print_help() {
    println!(
        r#"Hyprland Studio — Universal One-Click Hyprland Ricing Studio

USAGE:
  hyprland-studio                         Launch the GTK4 / Libadwaita desktop app
  hyprland-studio --detect [--json]       Inspect detected Linux distro, GPU & Hyprland readiness
  hyprland-studio --list-rices            List all curated GitHub rices + instant built-in rices
  hyprland-studio --plan-deps [distro]    Print exact core dependency install command for a distro
                                       (arch, nixos, fedora, gentoo, opensuse, debian, ubuntu,
                                        void, alpine, solus, nix)
  hyprland-studio --nixos-module [--nvidia]
                                       Generate a declarative hyprland-studio.nix NixOS module
  hyprland-studio --apply-builtin <id> [--lua] [--nvidia]
                                       One-click apply an instant built-in rice with backup
  hyprland-studio --apply-job <job.json>  Apply a reviewed rice job atomically with backup
"#
    );
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;

    #[test]
    fn os_release_detection_covers_all_supported_distros() {
        let cases = [
            ("ID=arch\nPRETTY_NAME=\"Arch Linux\"", Distro::Arch),
            ("ID=cachyos\nID_LIKE=arch", Distro::Arch),
            ("ID=endeavouros\nID_LIKE=arch", Distro::Arch),
            ("ID=nixos\nPRETTY_NAME=\"NixOS 25.05\"", Distro::NixOS),
            ("ID=fedora\nVERSION_ID=42", Distro::Fedora),
            ("ID=nobara\nID_LIKE=fedora", Distro::Fedora),
            ("ID=gentoo\nPRETTY_NAME=\"Gentoo Linux\"", Distro::Gentoo),
            ("ID=opensuse-tumbleweed\nID_LIKE=\"opensuse suse\"", Distro::OpenSuse),
            ("ID=debian\nPRETTY_NAME=\"Debian GNU/Linux trixie/sid\"", Distro::Debian),
            ("ID=ubuntu\nVERSION_ID=\"25.04\"", Distro::Ubuntu),
            ("ID=void\nPRETTY_NAME=\"Void Linux\"", Distro::Void),
            ("ID=alpine\nPRETTY_NAME=\"Alpine Linux edge\"", Distro::Alpine),
            ("ID=solus\nPRETTY_NAME=\"Solus\"", Distro::Solus),
            ("ID=mysteryos\nPRETTY_NAME=\"Custom Linux\"", Distro::NixUniversal),
        ];

        for (raw, expected) in cases {
            let (detected, _, _, _) = distro::parse_os_release(raw);
            assert_eq!(detected, expected, "Failed parsing: {raw}");
        }
    }

    #[test]
    fn install_plan_generates_valid_commands_for_every_distro() {
        let core: Vec<String> = distro::core_dep_ids().into_iter().map(String::from).collect();
        for &d in Distro::ALL {
            let plan = distro::build_install_plan(d, &core, Some("paru"));
            let shell = plan.combined_shell();
            assert!(!shell.trim().is_empty(), "Empty install plan for {d:?}");
            match d {
                Distro::Arch => assert!(shell.contains("pacman -Syu")),
                Distro::NixOS => assert!(shell.contains("nix profile install") && shell.contains("nixpkgs#hyprland")),
                Distro::Fedora => assert!(shell.contains("dnf install") && shell.contains("copr enable")),
                Distro::Gentoo => assert!(shell.contains("emerge") && shell.contains("gui-wm/hyprland")),
                Distro::OpenSuse => assert!(shell.contains("zypper")),
                Distro::Debian => assert!(shell.contains("apt install")),
                Distro::Ubuntu => assert!(shell.contains("add-apt-repository") && shell.contains("apt install")),
                Distro::Void => assert!(shell.contains("xbps-install") && shell.contains("hyprland-void")),
                Distro::Alpine => assert!(shell.contains("apk add")),
                Distro::Solus => assert!(shell.contains("eopkg install")),
                Distro::NixUniversal => assert!(shell.contains("nix profile install")),
            }
        }
    }

    #[test]
    fn nixos_module_contains_hyprland_and_nvidia_when_enabled() {
        let core: Vec<String> = distro::core_dep_ids().into_iter().map(String::from).collect();
        let nix = distro::generate_nixos_module(&core, true);
        assert!(nix.contains("programs.hyprland"));
        assert!(nix.contains("hardware.nvidia"));
        assert!(nix.contains("waybar"));
        assert!(nix.contains("kitty"));
    }

    #[test]
    fn github_catalog_is_valid_unique_and_sorted_high_stars() {
        let rices = catalog::load_github_rices();
        assert!(rices.len() >= 15, "Expected at least 15 curated GitHub rices");
        let mut ids = std::collections::BTreeSet::new();
        for r in &rices {
            assert!(ids.insert(r.id.clone()), "Duplicate rice id: {}", r.id);
            assert!(r.repo.contains('/'), "Invalid repo format: {}", r.repo);
            assert!(r.stars >= 200, "Unexpected low star count on {}", r.id);
            assert!(!r.dependencies.is_empty(), "No deps listed for {}", r.id);
            assert!(
                !r.preview_candidates().is_empty(),
                "No preview URLs for {}",
                r.id
            );
            // Verify per-distro script builds cleanly for NixOS, Arch, Fedora, Gentoo
            for d in [Distro::Arch, Distro::NixOS, Distro::Fedora, Distro::Gentoo] {
                let script = r.build_install_script(d, Some("yay"), true);
                assert!(script.contains("#!/usr/bin/env bash"));
                // Every script must define the helpers it may call.
                assert!(script.contains("hs_clone() {") && script.contains("hs_aur() {"));
                // Raw `git clone` fails when re-run into an existing dir; use hs_clone.
                let body = script.split("hs_aur() {").nth(1).unwrap();
                assert!(
                    !body.contains("git clone"),
                    "{} uses raw git clone instead of hs_clone",
                    r.id
                );
            }
        }
        // JaKooLit must select distro-specific repo automatically
        let jakoolit = rices.iter().find(|r| r.id == "jakoolit-hyprland").unwrap();
        assert!(jakoolit
            .build_install_script(Distro::Fedora, None, false)
            .contains("Fedora-Hyprland"));
        assert!(jakoolit
            .build_install_script(Distro::NixOS, None, false)
            .contains("NixOS-Hyprland"));
        assert!(jakoolit
            .build_install_script(Distro::Debian, None, false)
            .contains("Debian-Hyprland"));
    }

    #[test]
    fn builtin_rices_render_and_atomic_backup_rollback_works() {
        let base = std::env::temp_dir().join(format!("hyprland-studio-test-{}", std::process::id()));
        let _ = fs::remove_dir_all(&base);
        let cfg = base.join("config");
        let bak = base.join("backups");
        fs::create_dir_all(cfg.join("hypr")).unwrap();
        let original = b"# my original hyprland config\nmonitor=,preferred,auto,1\n";
        fs::write(cfg.join("hypr/hyprland.conf"), original).unwrap();

        let danny = builtin_rices::find_builtin("danny-orbital").unwrap();
        // Verify both universal .conf and Hyprland 0.55+ .lua variants render cleanly
        let conf_files = builtin_rices::render_builtin_files(danny, false, true);
        assert!(conf_files.iter().any(|f| f.rel_path == "hypr/hyprland.conf"));
        assert!(conf_files.iter().any(|f| f.rel_path == "waybar/config.jsonc"));
        let lua_files = builtin_rices::render_builtin_files(danny, true, true);
        assert!(lua_files.iter().any(|f| f.rel_path == "hypr/hyprland.lua"));

        // Apply with backup
        let meta = engine::apply_files_with_backup(&cfg, &bak, danny.name, &conf_files).unwrap();
        assert_eq!(meta.saved_files, vec!["hypr/hyprland.conf"]);
        assert!(meta.introduced_files.contains(&"waybar/config.jsonc".to_string()));
        assert_ne!(fs::read(cfg.join("hypr/hyprland.conf")).unwrap(), original);
        assert!(cfg.join("waybar/config.jsonc").exists());

        // Rollback must restore original hyprland.conf AND remove newly introduced waybar/config.jsonc
        let restored = engine::restore_backup(&cfg, &bak, &meta.id).unwrap();
        assert!(restored >= 2);
        assert_eq!(fs::read(cfg.join("hypr/hyprland.conf")).unwrap(), original);
        assert!(!cfg.join("waybar/config.jsonc").exists());

        // Path traversal must be rejected
        assert!(engine::validate_rel_path("../etc/passwd").is_err());
        assert!(engine::validate_rel_path("/etc/passwd").is_err());
        assert!(engine::validate_rel_path("hypr/.git/config").is_err());

        let _ = fs::remove_dir_all(&base);
    }

    fn scratch(name: &str) -> std::path::PathBuf {
        let dir = std::env::temp_dir().join(format!(
            "hyprland-studio-{name}-{}",
            std::process::id()
        ));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).unwrap();
        dir
    }

    #[test]
    fn back_to_back_backups_never_share_an_id() {
        let base = scratch("backup-ids");
        let cfg = base.join("config");
        let bak = base.join("backups");
        fs::create_dir_all(cfg.join("hypr")).unwrap();
        fs::write(cfg.join("hypr/hyprland.conf"), b"original").unwrap();
        let rice = builtin_rices::find_builtin("danny-orbital").unwrap();
        let files = builtin_rices::render_builtin_files(rice, false, false);

        // Two applies within the same second used to collide, so the second
        // backup overwrote the first one's saved "original" with rice content.
        let first = engine::apply_files_with_backup(&cfg, &bak, rice.name, &files).unwrap();
        let second = engine::apply_files_with_backup(&cfg, &bak, rice.name, &files).unwrap();
        assert_ne!(first.id, second.id);
        assert_eq!(engine::list_backups(&bak).len(), 2);

        engine::restore_backup(&cfg, &bak, &first.id).unwrap();
        assert_eq!(fs::read(cfg.join("hypr/hyprland.conf")).unwrap(), b"original");
        let _ = fs::remove_dir_all(&base);
    }

    #[test]
    fn apply_writes_through_symlinked_dotfiles() {
        let base = scratch("symlink");
        let cfg = base.join("config");
        let bak = base.join("backups");
        let stow = base.join("dotfiles/hypr");
        fs::create_dir_all(cfg.join("hypr")).unwrap();
        fs::create_dir_all(&stow).unwrap();
        fs::write(stow.join("hyprland.conf"), b"stowed").unwrap();
        std::os::unix::fs::symlink(stow.join("hyprland.conf"), cfg.join("hypr/hyprland.conf"))
            .unwrap();

        let rice = builtin_rices::find_builtin("danny-orbital").unwrap();
        let files = builtin_rices::render_builtin_files(rice, false, false);
        let meta = engine::apply_files_with_backup(&cfg, &bak, rice.name, &files).unwrap();

        let link = cfg.join("hypr/hyprland.conf");
        assert!(fs::symlink_metadata(&link).unwrap().file_type().is_symlink());
        assert_ne!(fs::read(stow.join("hyprland.conf")).unwrap(), b"stowed");

        engine::restore_backup(&cfg, &bak, &meta.id).unwrap();
        assert!(fs::symlink_metadata(&link).unwrap().file_type().is_symlink());
        assert_eq!(fs::read(stow.join("hyprland.conf")).unwrap(), b"stowed");
        let _ = fs::remove_dir_all(&base);
    }

    #[test]
    fn arch_mappings_use_current_package_names() {
        let deps: Vec<String> = ["rofi", "quickshell", "swww"].map(String::from).to_vec();
        let shell = distro::build_install_plan(Distro::Arch, &deps, None).combined_shell();
        assert!(shell.contains("pacman -Syu --needed -- awww quickshell rofi"), "{shell}");
        assert!(!shell.contains("rofi-wayland") && !shell.contains("quickshell-git"));
        assert_eq!(distro::resolve_package(Distro::NixOS, "rofi").package, "rofi");
    }

    #[test]
    fn arch_aur_step_is_guarded_without_a_helper() {
        let deps = vec!["wallust".to_string()];
        let shell = distro::build_install_plan(Distro::Arch, &deps, None).combined_shell();
        assert!(shell.contains("command -v paru") && shell.contains("skipping AUR packages"));
    }

    #[test]
    fn hs_clone_is_safe_to_rerun() {
        if !distro::command_exists("git") || !distro::command_exists("bash") {
            return;
        }
        let base = scratch("hs-clone");
        let origin = base.join("origin");
        let run = |args: &[&str], cwd: &std::path::Path| {
            assert!(std::process::Command::new("git")
                .args(args)
                .current_dir(cwd)
                .env("GIT_AUTHOR_NAME", "t")
                .env("GIT_AUTHOR_EMAIL", "t@t")
                .env("GIT_COMMITTER_NAME", "t")
                .env("GIT_COMMITTER_EMAIL", "t@t")
                .status()
                .unwrap()
                .success());
        };
        fs::create_dir_all(&origin).unwrap();
        run(&["init", "-q"], &origin);
        fs::write(origin.join("README"), "v1").unwrap();
        run(&["add", "."], &origin);
        run(&["commit", "-qm", "v1"], &origin);

        let script = format!(
            "set -euo pipefail\n{}\nhs_clone {o} {d} --depth=1\nhs_clone {o} {d} --depth=1\n\
             mkdir -p {x} && touch {x}/f && ! hs_clone {o} {x}\n",
            catalog::SCRIPT_HELPERS,
            o = origin.display(),
            d = base.join("dest").display(),
            x = base.join("occupied").display(),
        );
        let ok = std::process::Command::new("bash")
            .arg("-c")
            .arg(script)
            .status()
            .unwrap()
            .success();
        assert!(ok, "hs_clone failed when re-run or did not refuse a non-git dir");
        assert_eq!(fs::read_to_string(base.join("dest/README")).unwrap(), "v1");
        let _ = fs::remove_dir_all(&base);
    }

    #[test]
    fn every_generated_script_is_valid_bash() {
        if !distro::command_exists("bash") {
            return;
        }
        for r in catalog::load_github_rices() {
            for &d in Distro::ALL {
                let script = r.build_install_script(d, None, true);
                let out = std::process::Command::new("bash")
                    .arg("-n")
                    .arg("-c")
                    .arg(&script)
                    .output()
                    .unwrap();
                assert!(
                    out.status.success(),
                    "{} / {d:?} script has a syntax error: {}",
                    r.id,
                    String::from_utf8_lossy(&out.stderr)
                );
            }
        }
    }
}
