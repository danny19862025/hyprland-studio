mod animate;
mod builtin_rices;
mod catalog;
mod distro;
mod dry_run;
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
                eprintln!("Usage: hyprland-studio --apply-builtin <id> [--nvidia]");
                return ExitCode::FAILURE;
            };
            let Some(rice) = builtin_rices::find_builtin(id) else {
                eprintln!("Unknown built-in rice ID: {id}. Run `hyprland-studio --list-rices` to see IDs.");
                return ExitCode::FAILURE;
            };
            let nvidia = args.iter().any(|a| a == "--nvidia");
            if args.iter().any(|a| a == "--dry-run") {
                let profile = distro::detect_system();
                print!(
                    "{}",
                    dry_run::builtin_report(
                        &engine::config_root(),
                        &engine::backup_root(),
                        rice,
                        nvidia,
                        profile.distro,
                        profile.aur_helper.as_deref(),
                    )
                );
                return ExitCode::SUCCESS;
            }
            let files = builtin_rices::render_builtin_files(rice, nvidia);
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
                        if reloaded { " (Hyprland reloaded)" } else { engine::NOT_IN_HYPRLAND_HINT }
                    );
                    ExitCode::SUCCESS
                }
                Err(e) => {
                    eprintln!("Error applying built-in rice: {e}");
                    ExitCode::FAILURE
                }
            }
        }
        "--plan-rice" => {
            let Some(id) = args.get(1).filter(|a| !a.starts_with("--")) else {
                eprintln!("Usage: hyprland-studio --plan-rice <id> [distro]");
                return ExitCode::FAILURE;
            };
            let rices = catalog::load_github_rices();
            let Some(rice) = rices.iter().find(|r| &r.id == id) else {
                eprintln!("Unknown GitHub rice ID: {id}. Run `hyprland-studio --list-rices` to see IDs.");
                return ExitCode::FAILURE;
            };
            let profile = distro::detect_system();
            let target = args
                .get(2)
                .and_then(|s| Distro::from_id(s))
                .unwrap_or(profile.distro);
            print!(
                "{}",
                dry_run::rice_report(
                    &engine::config_root(),
                    &engine::backup_root(),
                    rice,
                    target,
                    profile.aur_helper.as_deref(),
                )
            );
            ExitCode::SUCCESS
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
  hyprland-studio --apply-builtin <id> [--nvidia] [--dry-run]
                                       One-click apply an instant built-in rice with backup
                                       (--dry-run: list packages, files and backup location
                                        without changing anything)
  hyprland-studio --plan-rice <id> [distro]
                                       Dry run for a GitHub rice: packages, pinned clones,
                                       backup folders and the full script (never runs it)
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
            // Floor catches typos (e.g. a dropped digit); newer hand-picked repos like
            // Lickintosh sit below the old 200-star bar on purpose.
            assert!(r.stars >= 50, "Unexpected low star count on {}", r.id);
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
        let conf_files = builtin_rices::render_builtin_files(danny, true);
        assert!(conf_files.iter().any(|f| f.rel_path == "hypr/hyprland.conf"));
        assert!(conf_files.iter().any(|f| f.rel_path == "waybar/config.jsonc"));
        assert!(conf_files.iter().any(|f| f.rel_path == "hypr/hyprland.lua"));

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
        let files = builtin_rices::render_builtin_files(rice, false);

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
        let files = builtin_rices::render_builtin_files(rice, false);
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
             mkdir -p {x} && touch {x}/f && ! hs_clone {o} {x} 2>/dev/null\n",
            catalog::SCRIPT_HELPERS,
            o = format!("file://{}", origin.display()),
            d = base.join("dest").display(),
            x = base.join("occupied").display(),
        );
        let ok = std::process::Command::new("bash")
            .arg("-c")
            .arg(script)
            .stderr(std::process::Stdio::null())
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

    // ---------- Safety fixes ----------

    #[test]
    fn half_finished_apply_rolls_everything_back() {
        let base = scratch("rollback");
        let cfg = base.join("config");
        let bak = base.join("backups");
        fs::create_dir_all(cfg.join("hypr")).unwrap();
        fs::write(cfg.join("hypr/hyprland.conf"), b"original").unwrap();
        // A *file* named "waybar" makes writing waybar/config.jsonc fail midway.
        fs::write(cfg.join("waybar"), b"blocker").unwrap();

        let rice = builtin_rices::find_builtin("danny-orbital").unwrap();
        let files = builtin_rices::render_builtin_files(rice, false);
        let err = engine::apply_files_with_backup(&cfg, &bak, rice.name, &files).unwrap_err();
        assert!(err.contains("rolled every change back"), "{err}");

        // Everything is exactly as before: original kept, nothing new left behind.
        assert_eq!(fs::read(cfg.join("hypr/hyprland.conf")).unwrap(), b"original");
        assert_eq!(fs::read(cfg.join("waybar")).unwrap(), b"blocker");
        for f in &files {
            if f.rel_path != "hypr/hyprland.conf" && !f.rel_path.starts_with("waybar") {
                assert!(!cfg.join(&f.rel_path).exists(), "{} left behind", f.rel_path);
            }
        }
        let _ = fs::remove_dir_all(&base);
    }

    #[test]
    fn restore_saves_current_state_and_cleans_empty_folders() {
        let base = scratch("restore-undo");
        let cfg = base.join("config");
        let bak = base.join("backups");
        fs::create_dir_all(cfg.join("hypr")).unwrap();
        fs::write(cfg.join("hypr/hyprland.conf"), b"original").unwrap();
        let rice = builtin_rices::find_builtin("danny-orbital").unwrap();
        let files = builtin_rices::render_builtin_files(rice, false);
        let meta = engine::apply_files_with_backup(&cfg, &bak, rice.name, &files).unwrap();
        let applied = fs::read(cfg.join("hypr/hyprland.conf")).unwrap();

        engine::restore_backup(&cfg, &bak, &meta.id).unwrap();
        // Folders the rice created (e.g. waybar/) are removed when empty.
        assert!(!cfg.join("waybar").exists());
        assert!(cfg.join("hypr").is_dir(), "pre-existing folder must stay");

        // The restore itself can be undone: the applied state was backed up first.
        let undo = engine::list_backups(&bak)
            .into_iter()
            .find(|b| b.rice_name.starts_with("Before restoring"))
            .expect("restore must save the current state first");
        engine::restore_backup(&cfg, &bak, &undo.id).unwrap();
        assert_eq!(fs::read(cfg.join("hypr/hyprland.conf")).unwrap(), applied);
        let _ = fs::remove_dir_all(&base);
    }

    #[test]
    fn snapshot_includes_symlinked_files_and_flags_gaps() {
        let base = scratch("snapshot");
        let cfg = base.join("config");
        let bak = base.join("backups");
        let stow = base.join("dotfiles");
        fs::create_dir_all(cfg.join("hypr")).unwrap();
        fs::create_dir_all(stow.join("scripts")).unwrap();
        fs::write(stow.join("hyprland.conf"), b"stowed").unwrap();
        std::os::unix::fs::symlink(stow.join("hyprland.conf"), cfg.join("hypr/hyprland.conf"))
            .unwrap();
        std::os::unix::fs::symlink(stow.join("scripts"), cfg.join("hypr/scripts")).unwrap();

        let meta = engine::snapshot_config_dirs(&cfg, &bak, "test").unwrap();
        assert!(meta.saved_files.contains(&"hypr/hyprland.conf".to_string()));
        assert!(meta.incomplete, "a skipped symlinked folder must be reported");
        assert!(meta.warnings.iter().any(|w| w.contains("hypr/scripts")));

        // Size limits are reported instead of silently truncating.
        for i in 0..5 {
            fs::write(cfg.join(format!("hypr/f{i}.conf")), b"x").unwrap();
        }
        let limits = engine::SnapshotLimits { max_depth: 12, max_files: 2, max_bytes: 1 << 20 };
        let small = engine::snapshot_config_dirs_with_limits(&cfg, &bak, "small", limits).unwrap();
        assert!(small.incomplete && small.warnings.iter().any(|w| w.contains("size limit")));
        let _ = fs::remove_dir_all(&base);
    }

    #[test]
    fn about_page_explains_updating_for_each_install_method() {
        let steps = |exe: &str, own| ui::update_steps(std::path::Path::new(exe), own);
        assert!(steps("/home/d/.local/bin/hyprland-studio", true).contains("Update now"));
        assert!(steps("/nix/store/x/bin/hyprland-studio", false).contains("nix profile upgrade"));
        assert!(steps("/home/d/src/target/release/hyprland-studio", false).contains("git pull"));
    }

    #[test]
    fn switch_rice_commands_work_and_match_the_guide() {
        let guide = include_str!("../docs/BEGINNER-GUIDE.md");
        let blocks: Vec<&str> = ui::SWITCH_RICE_STEPS.iter().map(|(_, c)| *c).filter(|c| !c.is_empty()).collect();
        for line in blocks.iter().flat_map(|b| b.lines()) {
            assert!(guide.contains(line), "guide is missing: {line}");
        }
        // Linked folders (Hyprconf, Stow) must survive the round trip.
        let home = scratch("switch-rice");
        let cfg = home.join(".config");
        fs::create_dir_all(home.join("linked")).unwrap();
        fs::create_dir_all(cfg.join("quickshell")).unwrap();
        fs::write(home.join("linked/hyprland.lua"), "old").unwrap();
        std::os::unix::fs::symlink(home.join("linked"), cfg.join("hypr")).unwrap();
        let sh = |script: &str| {
            std::process::Command::new("bash").args(["-c", script]).env("HOME", &home).output().unwrap();
        };
        sh(blocks[0]);
        assert!(!cfg.join("hypr").exists() && !cfg.join("quickshell").exists());
        fs::create_dir_all(cfg.join("hypr")).unwrap();
        fs::write(cfg.join("hypr/hyprland.lua"), "new").unwrap();
        sh(blocks[2]);
        assert_eq!(fs::read_to_string(cfg.join("hypr/hyprland.lua")).unwrap(), "old");
        assert_eq!(fs::read_to_string(cfg.join("hypr.new/hyprland.lua")).unwrap(), "new");
        let _ = fs::remove_dir_all(&home);
    }

    // ---------- Hyprland 0.57 (Lua only) ----------

    #[test]
    fn every_builtin_rice_writes_themed_lua_and_conf() {
        for rice in builtin_rices::BUILTIN_RICES {
            let files = builtin_rices::render_builtin_files(rice, true);
            let text = |path: &str| {
                let f = files.iter().find(|f| f.rel_path == path).unwrap();
                String::from_utf8(f.content.clone()).unwrap()
            };
            let (lua, conf) = (text("hypr/hyprland.lua"), text("hypr/hyprland.conf"));
            for color in &rice.palette[2..] {
                let rgba = format!("rgba({}ee)", color.trim_start_matches('#'));
                assert!(lua.contains(&rgba) && conf.contains(&rgba), "{} {rgba}", rice.id);
            }
            for (key, value) in [
                ("gaps_in", rice.gaps_in),
                ("gaps_out", rice.gaps_out),
                ("border_size", rice.border_size),
                ("rounding", rice.rounding),
            ] {
                assert!(lua.contains(&format!("{key} = {value},")), "{} {key}", rice.id);
            }
            assert!(lua.contains("LIBVA_DRIVER_NAME"));
        }
    }

    #[test]
    fn github_rices_say_what_their_command_really_does() {
        use catalog::InstallKind::{Download, Guided, Installer, Package, Steps};
        let rices = catalog::load_github_rices();
        for (id, distro, want) in [
            ("end-4-illogical-impulse", Distro::Arch, Installer),
            ("hyde-project", Distro::Arch, Installer),
            ("caelestia-shell", Distro::Arch, Installer),
            ("caelestia-shell", Distro::NixOS, Steps),
            ("ml4w-dotfiles", Distro::Arch, Installer),
            ("noctalia-shell", Distro::Arch, Package),
            ("hyprpanel", Distro::Arch, Package),
            ("minflair", Distro::Arch, Guided),
            ("hyprconf", Distro::Arch, Guided),
            ("aylur-dotfiles", Distro::Arch, Download),
        ] {
            let rice = rices.iter().find(|r| r.id == id).unwrap();
            assert_eq!(rice.install_kind(distro), want, "{id}");
            let script = rice.build_install_script(distro, None, true);
            assert!(script.contains(" || exit $?"));
            // The terminal headings are the same steps the app shows.
            for (i, step) in rice.install_steps(distro).iter().enumerate().skip(1) {
                let text = format!("STEP {} of {}: {step}", i + 1, rice.install_steps(distro).len());
                assert!(script.contains(&catalog::shell_quote(&text)), "{id}: {text}");
            }
        }
    }

    #[test]
    fn conf_only_rices_stop_on_hyprland_057_unless_confirmed() {
        let base = scratch("legacy-conf");
        fs::create_dir_all(&base).unwrap();
        use std::os::unix::fs::PermissionsExt;
        let run = |version: &str, answer: &str| {
            fs::write(base.join("Hyprland"), format!("#!/bin/sh\necho 'Hyprland {version} built from branch x'\n")).unwrap();
            fs::set_permissions(base.join("Hyprland"), fs::Permissions::from_mode(0o755)).unwrap();
            let script = format!("set -euo pipefail\n{}\nhs_legacy_conf_check <<< '{answer}'\necho CONTINUED", catalog::SCRIPT_HELPERS);
            let path = format!("{}:{}", base.display(), std::env::var("PATH").unwrap());
            let out = std::process::Command::new("bash").arg("-c").arg(script).env("PATH", path).output().unwrap();
            String::from_utf8_lossy(&out.stdout).contains("CONTINUED")
        };
        assert!(!run("0.57.2", ""));
        assert!(run("0.57.2", "y"));
        assert!(run("0.56.2", ""));
        let _ = fs::remove_dir_all(&base);
    }

    #[test]
    fn guided_install_asks_first_and_checks_the_result() {
        use std::os::unix::fs::PermissionsExt;
        let base = scratch("guided");
        fs::create_dir_all(base.join("cfg/hypr")).unwrap();
        let exe = |name: &str, body: &str| {
            fs::write(base.join(name), format!("#!/bin/sh\n{body}\n")).unwrap();
            fs::set_permissions(base.join(name), fs::Permissions::from_mode(0o755)).unwrap();
        };
        exe("setup.sh", "echo new > \"$XDG_CONFIG_HOME/hypr/hyprland.lua\"");
        let run = |answer: &str, verify: &str| {
            let _ = fs::remove_file(base.join("cfg/hypr/hyprland.lua"));
            exe("Hyprland", &format!("[ \"$1\" = --version ] && echo 'Hyprland 0.57.2 built' || echo '{verify}'"));
            let script = format!(
                "set -euo pipefail\n{}\ncd '{}'\nhs_remember_config\nhs_ask_setup ./setup.sh <<< '{answer}'\n./setup.sh || exit $?\nhs_check_config",
                catalog::SCRIPT_HELPERS,
                base.display()
            );
            let out = std::process::Command::new("bash")
                .arg("-c")
                .arg(script)
                .env("PATH", format!("{}:{}", base.display(), std::env::var("PATH").unwrap()))
                .env("XDG_CONFIG_HOME", base.join("cfg"))
                .output()
                .unwrap();
            (out.status.code().unwrap(), String::from_utf8_lossy(&out.stdout).into_owned())
        };
        let lua = base.join("cfg/hypr/hyprland.lua");
        assert_eq!(run("n", "config ok").0, 10);
        assert!(!lua.exists(), "refusing must not run the installer");
        let (code, text) = run("y", "config ok");
        assert!(code == 0 && text.contains("OK: Hyprland accepts") && lua.exists(), "{text}");
        let (code, text) = run("y", "config has errors");
        assert!(code == 1 && text.contains("PROBLEM"), "{text}");
        let _ = fs::remove_dir_all(&base);
    }

    // ---------- Dry run ----------

    #[test]
    fn builtin_dry_run_reports_without_changing_anything() {
        let base = scratch("dry-run");
        let cfg = base.join("config");
        let bak = base.join("backups");
        fs::create_dir_all(cfg.join("hypr")).unwrap();
        fs::write(cfg.join("hypr/hyprland.conf"), b"original").unwrap();
        let rice = builtin_rices::find_builtin("catppuccin-mocha").unwrap();

        let report =
            dry_run::builtin_report(&cfg, &bak, rice, false, Distro::Arch, Some("paru"));
        println!("{report}");
        assert!(report.contains(&format!("OVERWRITE {}", cfg.join("hypr/hyprland.conf").display())));
        assert!(report.contains(&format!("create    {}", cfg.join("waybar/config.jsonc").display())));
        assert!(report.contains(&bak.display().to_string()));
        // Nothing changed on disk.
        assert_eq!(fs::read(cfg.join("hypr/hyprland.conf")).unwrap(), b"original");
        assert!(!cfg.join("waybar").exists());
        assert!(!bak.exists(), "dry run must not create a backup");
        let _ = fs::remove_dir_all(&base);
    }

    #[test]
    fn rice_dry_run_lists_pins_and_never_runs() {
        let base = scratch("plan-rice");
        let cfg = base.join("config");
        let bak = base.join("backups");
        let rices = catalog::load_github_rices();
        let hyde = rices.iter().find(|r| r.id == "hyde-project").unwrap();
        let report = dry_run::rice_report(&cfg, &bak, hyde, Distro::Arch, Some("paru"));
        println!("{report}");
        assert!(report.contains("pinned to reviewed commit"));
        assert!(report.contains("$HOME/HyDE"));
        assert!(report.contains("hs_clone() {"), "full script is shown");
        assert!(!cfg.exists() && !bak.exists());

        let dux = rices.iter().find(|r| r.id == "dank-material-shell").unwrap();
        let report = dry_run::rice_report(&cfg, &bak, dux, Distro::Arch, None);
        assert!(report.contains("only if its SHA-256 is"));
        let _ = fs::remove_dir_all(&base);
    }

    // ---------- Pinning ----------

    #[test]
    fn every_clone_is_pinned_and_no_raw_curl_pipes_remain() {
        let is_hex = |s: &str, n: usize| s.len() == n && s.chars().all(|c| c.is_ascii_hexdigit());
        for r in catalog::load_github_rices() {
            assert!(!r.pinned_on.is_empty(), "{} has no review date", r.id);
            for cmd in std::iter::once(&r.default_command).chain(r.distro_commands.values()) {
                let words: Vec<&str> = cmd.split_whitespace().collect();
                for (i, w) in words.iter().enumerate() {
                    if *w == "hs_clone" {
                        let url = words[i + 1];
                        let sha = r.pins.get(url).unwrap_or_else(|| panic!("{}: {url} not pinned", r.id));
                        assert!(is_hex(sha, 40), "{}: bad commit {sha}", r.id);
                    }
                    if *w == "hs_run_remote" {
                        assert!(is_hex(words[i + 3], 64), "{}: bad sha256", r.id);
                    }
                }
                assert!(!cmd.contains("<(curl"), "{}: unpinned bash <(curl …)", r.id);
                assert!(
                    !(cmd.contains("curl") && (cmd.contains("| sh") || cmd.contains("| bash"))),
                    "{}: unpinned curl | sh",
                    r.id
                );
            }
        }
    }

    fn git_ok(args: &[&str], cwd: &std::path::Path) -> String {
        let out = std::process::Command::new("git")
            .args(args)
            .current_dir(cwd)
            .env("GIT_AUTHOR_NAME", "t")
            .env("GIT_AUTHOR_EMAIL", "t@t")
            .env("GIT_COMMITTER_NAME", "t")
            .env("GIT_COMMITTER_EMAIL", "t@t")
            .output()
            .unwrap();
        assert!(out.status.success(), "git {args:?}: {}", String::from_utf8_lossy(&out.stderr));
        String::from_utf8_lossy(&out.stdout).trim().to_string()
    }

    #[test]
    fn hs_clone_checks_out_the_pinned_commit() {
        if !distro::command_exists("git") {
            return;
        }
        let base = scratch("hs-pin");
        let origin = base.join("origin");
        fs::create_dir_all(&origin).unwrap();
        git_ok(&["init", "-q"], &origin);
        git_ok(&["config", "uploadpack.allowReachableSHA1InWant", "true"], &origin);
        fs::write(origin.join("README"), "reviewed").unwrap();
        git_ok(&["add", "."], &origin);
        git_ok(&["commit", "-qm", "reviewed"], &origin);
        let reviewed = git_ok(&["rev-parse", "HEAD"], &origin);
        fs::write(origin.join("README"), "newer, unreviewed").unwrap();
        git_ok(&["commit", "-qam", "newer"], &origin);

        let url = format!("file://{}", origin.display());
        let dest = base.join("dest");
        let script = format!(
            "set -euo pipefail\n{}\ndeclare -A HS_PINS=([{u}]={reviewed})\nhs_clone {u} {d}\nhs_clone {u} {d}\n",
            catalog::SCRIPT_HELPERS,
            u = catalog::shell_quote(&url),
            d = dest.display(),
        );
        let out = std::process::Command::new("bash").arg("-c").arg(script).output().unwrap();
        assert!(out.status.success(), "{}", String::from_utf8_lossy(&out.stderr));
        assert_eq!(fs::read_to_string(dest.join("README")).unwrap(), "reviewed");
        assert_eq!(git_ok(&["rev-parse", "HEAD"], &dest), reviewed);
        let _ = fs::remove_dir_all(&base);
    }

    #[test]
    fn hs_run_remote_refuses_changed_installers() {
        if !distro::command_exists("curl") || !distro::command_exists("sha256sum") {
            return;
        }
        let base = scratch("hs-remote");
        let installer = base.join("install.sh");
        let marker = base.join("ran");
        fs::write(&installer, format!("touch {}\n", marker.display())).unwrap();
        let sha = std::process::Command::new("sha256sum").arg(&installer).output().unwrap();
        let sha = String::from_utf8_lossy(&sha.stdout).split_whitespace().next().unwrap().to_string();
        let url = format!("file://{}", installer.display());
        let run = |want: &str| {
            std::process::Command::new("bash")
                .arg("-c")
                .arg(format!(
                    "set -euo pipefail\n{}\nhs_run_remote bash {url} {want}\n",
                    catalog::SCRIPT_HELPERS
                ))
                .stderr(std::process::Stdio::null())
                .status()
                .unwrap()
                .success()
        };
        assert!(!run(&"0".repeat(64)), "a changed installer must be refused");
        assert!(!marker.exists(), "a refused installer must not run");
        assert!(run(&sha));
        assert!(marker.exists(), "the reviewed installer runs");
        let _ = fs::remove_dir_all(&base);
    }

    // ---------- Distro focus & smaller fixes ----------

    #[test]
    fn only_arch_is_primary_and_others_warn() {
        for &d in Distro::ALL {
            assert_eq!(d.is_experimental(), d != Distro::Arch, "{d:?}");
        }
        let rice = &catalog::load_github_rices()[0];
        assert!(rice.build_install_script(Distro::Fedora, None, false).contains("experimental"));
        assert!(!rice.build_install_script(Distro::Arch, None, false).contains("experimental"));
    }

    #[test]
    fn fedora_uses_maintained_copr_and_existing_packages() {
        let deps: Vec<String> =
            ["rofi", "hyprlock", "ghostty", "starship"].map(String::from).to_vec();
        let plan = distro::build_install_plan(Distro::Fedora, &deps, None);
        let shell = plan.combined_shell();
        assert!(shell.contains("copr enable -y sdegler/hyprland"), "{shell}");
        assert!(!shell.contains("solopasha") && !shell.contains("rofi-wayland"));
        assert!(!shell.contains("ghostty") && !shell.contains("starship"), "{shell}");
        assert!(plan.notes.iter().any(|n| n.contains("ghostty")));
    }

    #[test]
    fn update_check_compares_versions_numerically() {
        use crate::ui::is_newer_version as newer;
        assert!(newer("v0.2.0", "0.1.0"));
        assert!(newer("v0.10.0", "0.9.9"));
        assert!(!newer("v0.1.0", "0.1.0"));
        assert!(!newer("v0.1.0", "0.2.0"), "an older release is not an update");
        assert!(!newer("nightly", "0.1.0"));
    }

    #[test]
    fn self_update_only_for_the_copy_install_sh_manages() {
        use crate::ui::can_self_update;
        let base = scratch("self-update").canonicalize().unwrap();
        let home = base.join("home");
        let bin = home.join(".local/bin/hyprland-studio");
        assert!(!can_self_update(&bin, &home), "no ~/.local/bin yet");
        fs::create_dir_all(bin.parent().unwrap()).unwrap();
        assert_eq!(can_self_update(&bin, &home), cfg!(target_arch = "x86_64"));
        // /home can be a symlink (Fedora Atomic), while the exe path is resolved.
        std::os::unix::fs::symlink(&home, base.join("link")).unwrap();
        assert_eq!(can_self_update(&bin, &base.join("link")), cfg!(target_arch = "x86_64"));
        assert!(!can_self_update(std::path::Path::new("/nix/store/x/bin/hyprland-studio"), &home));
        let _ = fs::remove_dir_all(&base);
    }

    // ---------- One-command installer (runs only against a fake local release) ----------

    #[test]
    fn install_script_verifies_checksum_and_installs_for_user_only() {
        for tool in ["bash", "curl", "tar", "sha256sum"] {
            if !distro::command_exists(tool) {
                return;
            }
        }
        let base = scratch("installer");
        let version = "v9.9.9";
        let name = format!("hyprland-studio-{version}-x86_64-linux");
        let releases = base.join("releases");
        let dl = releases.join("download").join(version);
        let pkg = base.join("pkg").join(&name);
        fs::create_dir_all(&dl).unwrap();
        fs::create_dir_all(&pkg).unwrap();
        fs::write(releases.join("latest"), version).unwrap();
        // A stand-in binary: the test must never run the real app.
        fs::write(pkg.join("hyprland-studio"), "#!/bin/sh\necho fake\n").unwrap();
        fs::set_permissions(
            pkg.join("hyprland-studio"),
            std::os::unix::fs::PermissionsExt::from_mode(0o755),
        )
        .unwrap();
        fs::copy("assets/hyprland-studio.desktop", pkg.join("hyprland-studio.desktop")).unwrap();
        fs::copy("assets/hyprland-studio.svg", pkg.join("hyprland-studio.svg")).unwrap();
        let tarball = dl.join(format!("{name}.tar.gz"));
        assert!(std::process::Command::new("tar")
            .arg("-C").arg(base.join("pkg")).arg("-czf").arg(&tarball).arg(&name)
            .status().unwrap().success());
        let sum = std::process::Command::new("sha256sum").arg(format!("{name}.tar.gz"))
            .current_dir(&dl).output().unwrap();
        fs::write(dl.join(format!("{name}.tar.gz.sha256")), &sum.stdout).unwrap();

        let run = |home: &std::path::Path, extra: &[&str]| {
            fs::create_dir_all(home).unwrap();
            std::process::Command::new("bash")
                .arg("scripts/install.sh")
                .args(extra)
                .env("HOME", home)
                .env_remove("XDG_DATA_HOME")
                .env("HS_RELEASE_BASE_URL", format!("file://{}", releases.display()))
                .env("HS_NO_DESKTOP_REFRESH", "1")
                .output()
                .unwrap()
        };

        // Happy path: installs binary, icon and launcher under $HOME only.
        let home = base.join("home");
        let out = run(&home, &[]);
        assert!(out.status.success(), "{}", String::from_utf8_lossy(&out.stderr));
        let bin = home.join(".local/bin/hyprland-studio");
        assert!(bin.is_file());
        assert!(home.join(".local/share/icons/hicolor/scalable/apps/hyprland-studio.svg").is_file());
        let desktop = fs::read_to_string(home.join(".local/share/applications/hyprland-studio.desktop")).unwrap();
        assert!(desktop.contains(&format!("Exec={}", bin.display())));
        // When GTK4 + libadwaita are installed, no false "missing libraries"
        // warning (pipefail + `grep -q` used to report them missing every time).
        let libs = std::process::Command::new("ldconfig").arg("-p").output().map(|o| o.stdout).unwrap_or_default();
        let libs = String::from_utf8_lossy(&libs);
        if libs.contains("libgtk-4.so.1") && libs.contains("libadwaita-1.so.0") {
            let err = String::from_utf8_lossy(&out.stderr);
            assert!(!err.contains("missing runtime libraries"), "false warning: {err}");
        }

        // Uninstall removes exactly what was installed.
        assert!(run(&home, &["--uninstall"]).status.success());
        assert!(!bin.exists());

        // Tampered download: checksum mismatch, nothing installed.
        fs::write(dl.join(format!("{name}.tar.gz.sha256")), format!("{}  {name}.tar.gz\n", "0".repeat(64))).unwrap();
        let home2 = base.join("home2");
        let out = run(&home2, &[]);
        assert!(!out.status.success());
        assert!(String::from_utf8_lossy(&out.stderr).contains("checksum mismatch"));
        assert!(!home2.join(".local/bin/hyprland-studio").exists());
        let _ = fs::remove_dir_all(&base);
    }

    #[test]
    fn failed_hs_clone_stops_the_install_chain() {
        if !distro::command_exists("git") {
            return;
        }
        let base = scratch("hs-clone-fail");
        let origin = base.join("origin");
        fs::create_dir_all(&origin).unwrap();
        git_ok(&["init", "-q"], &origin);
        fs::write(origin.join("install.sh"), "old, unreviewed").unwrap();
        git_ok(&["add", "."], &origin);
        git_ok(&["commit", "-qm", "old"], &origin);
        let url = format!("file://{}", origin.display());
        let missing_pin = "0123456789abcdef0123456789abcdef01234567";
        let marker = base.join("installer-ran");

        // Case 1: an existing checkout cannot be moved to the pin (fetch fails).
        // Case 2: a fresh pinned clone cannot be fetched.
        let existing = base.join("existing");
        git_ok(&["clone", "-q", &url, existing.to_str().unwrap()], &base);
        for dest in [existing, base.join("fresh")] {
            let script = format!(
                "set -euo pipefail\n{}\ndeclare -A HS_PINS=([{u}]={missing_pin})\nhs_clone {u} {d} && touch {m}\n",
                catalog::SCRIPT_HELPERS,
                u = catalog::shell_quote(&url),
                d = dest.display(),
                m = marker.display(),
            );
            let out = std::process::Command::new("bash").arg("-c").arg(script).output().unwrap();
            assert!(!out.status.success(), "script must fail when {} cannot be fetched", dest.display());
            assert!(!marker.exists(), "installer ran after a failed clone into {}", dest.display());
        }
        let _ = fs::remove_dir_all(&base);
    }

    #[test]
    fn apply_and_restore_keep_file_permissions() {
        use std::os::unix::fs::PermissionsExt;
        let base = scratch("perm-keep");
        let config = base.join("config");
        let backups = base.join("backups");
        let script = config.join("waybar/scripts/weather.sh");
        fs::create_dir_all(script.parent().unwrap()).unwrap();
        fs::write(&script, "#!/bin/sh\necho sunny\n").unwrap();
        fs::set_permissions(&script, fs::Permissions::from_mode(0o755)).unwrap();
        let mode = |p: &std::path::Path| fs::metadata(p).unwrap().permissions().mode() & 0o777;

        let snap = engine::snapshot_config_dirs(&config, &backups, "perm").unwrap();
        // Overwriting an executable through the apply path keeps it executable.
        let files = vec![builtin_rices::RiceFile {
            rel_path: "waybar/scripts/weather.sh".to_string(),
            content: b"#!/bin/sh\necho rainy\n".to_vec(),
        }];
        engine::apply_files_with_backup(&config, &backups, "perm2", &files).unwrap();
        assert_eq!(mode(&script), 0o755, "apply dropped the executable bit");

        // A rice installer replaces the script with a plain file; restoring the
        // snapshot must bring back the original executable script.
        fs::remove_file(&script).unwrap();
        fs::write(&script, "broken").unwrap();
        fs::set_permissions(&script, fs::Permissions::from_mode(0o644)).unwrap();
        engine::restore_backup(&config, &backups, &snap.id).unwrap();
        assert_eq!(fs::read_to_string(&script).unwrap(), "#!/bin/sh\necho sunny\n");
        assert_eq!(mode(&script), 0o755, "restore dropped the executable bit");
        let _ = fs::remove_dir_all(&base);
    }

    #[test]
    fn restoring_a_snapshot_removes_files_added_after_it() {
        let base = scratch("snap-added");
        let config = base.join("config");
        let backups = base.join("backups");
        fs::create_dir_all(config.join("hypr")).unwrap();
        fs::write(config.join("hypr/hyprland.conf"), "mine").unwrap();
        let snap = engine::snapshot_config_dirs(&config, &backups, "Before rice").unwrap();
        assert!(!snap.incomplete);

        // A rice installer rewrites one file, adds files and a whole folder,
        // and clones a repository (which restore must leave alone).
        fs::write(config.join("hypr/hyprland.conf"), "rice").unwrap();
        fs::create_dir_all(config.join("hypr/rice/scripts")).unwrap();
        fs::write(config.join("hypr/rice/scripts/bar.sh"), "x").unwrap();
        fs::create_dir_all(config.join("waybar")).unwrap();
        fs::write(config.join("waybar/config.jsonc"), "{}").unwrap();
        let clone = config.join("quickshell/shell");
        fs::create_dir_all(clone.join(".git")).unwrap();
        fs::write(clone.join("shell.qml"), "qml").unwrap();
        // Files outside the snapshot's folders are never touched.
        fs::create_dir_all(config.join("gtk-3.0")).unwrap();
        fs::write(config.join("gtk-3.0/settings.ini"), "keep").unwrap();

        engine::restore_backup(&config, &backups, &snap.id).unwrap();
        assert_eq!(fs::read_to_string(config.join("hypr/hyprland.conf")).unwrap(), "mine");
        assert!(!config.join("hypr/rice").exists(), "added folder should be gone");
        assert!(!config.join("waybar").exists(), "folder created after the snapshot should be gone");
        assert!(clone.join("shell.qml").exists(), "git checkouts are left alone");
        assert!(config.join("gtk-3.0/settings.ini").exists());

        // The removal is undoable: the "Before restoring" backup has them.
        let undo = engine::list_backups(&backups)
            .into_iter()
            .find(|b| b.rice_name.starts_with("Before restoring"))
            .unwrap();
        assert!(undo.saved_files.contains(&"waybar/config.jsonc".to_string()));
        engine::restore_backup(&config, &backups, &undo.id).unwrap();
        assert_eq!(fs::read_to_string(config.join("waybar/config.jsonc")).unwrap(), "{}");
        assert_eq!(fs::read_to_string(config.join("hypr/hyprland.conf")).unwrap(), "rice");
        let _ = fs::remove_dir_all(&base);
    }

    #[test]
    fn incomplete_snapshot_restore_never_deletes_files() {
        use std::os::unix::fs::PermissionsExt;
        let base = scratch("snap-unreadable");
        let config = base.join("config");
        let backups = base.join("backups");
        fs::create_dir_all(config.join("hypr")).unwrap();
        fs::write(config.join("hypr/hyprland.conf"), "mine").unwrap();
        let secret = config.join("hypr/secret.conf");
        fs::write(&secret, "s").unwrap();
        fs::set_permissions(&secret, fs::Permissions::from_mode(0o000)).unwrap();
        if fs::read(&secret).is_ok() {
            // Running as root: permissions don't stop reads, nothing to test.
            let _ = fs::set_permissions(&secret, fs::Permissions::from_mode(0o600));
            let _ = fs::remove_dir_all(&base);
            return;
        }
        let snap = engine::snapshot_config_dirs(&config, &backups, "partial").unwrap();
        assert!(snap.incomplete, "an unreadable file must mark the snapshot incomplete");
        assert!(snap.warnings.iter().any(|w| w.contains("hypr/secret.conf")), "{:?}", snap.warnings);

        fs::set_permissions(&secret, fs::Permissions::from_mode(0o600)).unwrap();
        engine::restore_backup(&config, &backups, &snap.id).unwrap();
        assert!(secret.exists(), "a file skipped by an incomplete snapshot must not be deleted");
        let _ = fs::remove_dir_all(&base);
    }

    #[test]
    fn setup_runner_cleans_up_its_temp_files() {
        let base = scratch("runner-clean");
        fs::create_dir_all(&base).unwrap();
        let runner = std::path::Path::new("scripts/universal-setup.sh");
        let job = base.join("job.json");
        let deps = base.join("deps.sh");
        let payload = base.join("payload.sh");
        for (f, body) in [(&job, "{}"), (&deps, "true\n"), (&payload, "true\n")] {
            fs::write(f, body).unwrap();
        }
        let run = |args: &[&str]| {
            std::process::Command::new("bash")
                .arg(runner)
                .args(args)
                .stdin(std::process::Stdio::null())
                .output()
                .unwrap()
        };
        let s = |p: &std::path::Path| p.to_str().unwrap().to_string();
        // Failed apply: the job file (a full copy of the configs) is still removed.
        let out = run(&["apply-with-deps", "arch", &s(&job), "false", &s(&deps)]);
        assert!(!out.status.success());
        assert!(!job.exists() && !deps.exists(), "job/deps temp files left behind");
        assert!(!base.join("job.json.done").exists(), "stray .done marker");

        let out = run(&["run-script", "arch", "-", &s(&payload)]);
        assert!(out.status.success(), "{}", String::from_utf8_lossy(&out.stdout));
        assert!(!payload.exists(), "script payload left behind");
        let _ = fs::remove_dir_all(&base);
    }

    #[test]
    fn detect_reports_the_terminal_the_launcher_tries_first() {
        assert_eq!(
            distro::detect_terminal(),
            distro::terminal_candidates().into_iter().next()
        );
    }
}
