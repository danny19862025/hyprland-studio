//! `--dry-run` reports: show exactly what an install would do without changing
//! anything. Every function here only *reads* the filesystem.

use crate::{
    builtin_rices::{self, BuiltinRice},
    catalog::GithubRice,
    distro::{self, Distro},
    engine,
};
use std::{fmt::Write as _, fs, path::Path};

fn section(out: &mut String, title: &str) {
    let _ = writeln!(out, "\n== {title} ==");
}

fn experimental_note(out: &mut String, target: Distro) {
    if target.is_experimental() {
        let _ = writeln!(
            out,
            "⚠ {} support is experimental — commands are best-effort and not regularly tested.",
            target.display_name()
        );
    }
}

/// Where the next backup for `label` would be written.
fn next_backup_dir(backup_dir: &Path, label: &str) -> String {
    format!(
        "{}/<timestamp>-{}/",
        backup_dir.display(),
        engine::slugify(label)
    )
}

fn describe_target(path: &Path) -> String {
    match fs::symlink_metadata(path) {
        Ok(m) if m.file_type().is_symlink() => match fs::canonicalize(path) {
            Ok(real) => format!(" (symlink — writes through to {})", real.display()),
            Err(_) => " (dangling symlink — will be replaced)".to_string(),
        },
        _ => String::new(),
    }
}

/// Dry-run report for an instant built-in rice.
pub fn builtin_report(
    config_dir: &Path,
    backup_dir: &Path,
    rice: &BuiltinRice,
    nvidia: bool,
    target: Distro,
    aur_helper: Option<&str>,
) -> String {
    let mut out = format!(
        "DRY RUN — {} (nothing will be installed, written, or backed up)\n",
        rice.name
    );
    experimental_note(&mut out, target);

    section(&mut out, "1. Packages that would be installed");
    let missing: Vec<String> = rice
        .dependencies
        .iter()
        .filter(|d| !distro::is_dep_installed(d))
        .map(|d| (*d).to_string())
        .collect();
    if missing.is_empty() {
        out.push_str("None — every dependency is already installed.\n");
    } else {
        let _ = writeln!(out, "Missing: {}", missing.join(", "));
        let plan = distro::build_install_plan(target, &missing, aur_helper);
        let _ = writeln!(out, "Command ({}):", target.package_manager());
        for line in plan.combined_shell().lines() {
            let _ = writeln!(out, "  {line}");
        }
        for note in &plan.notes {
            let _ = writeln!(out, "  note: {note}");
        }
    }

    section(&mut out, "2. Config files that would be written");
    let files = builtin_rices::render_builtin_files(rice, nvidia);
    let diffs = engine::build_diff_previews(config_dir, &files);
    let (mut new, mut changed, mut same) = (0, 0, 0);
    for d in &diffs {
        let path = config_dir.join(&d.rel_path);
        let verb = match d.status {
            "New" => {
                new += 1;
                "create   "
            }
            "Modified" => {
                changed += 1;
                "OVERWRITE"
            }
            _ => {
                same += 1;
                "unchanged"
            }
        };
        let _ = writeln!(out, "  {verb} {}{}", path.display(), describe_target(&path));
    }
    let _ = writeln!(out, "Total: {new} new, {changed} overwritten, {same} unchanged.");

    section(&mut out, "3. Backup");
    if changed + new == 0 {
        out.push_str("Nothing would change, so the backup would only record the current files.\n");
    }
    let _ = writeln!(
        out,
        "The {changed} overwritten file(s) would be copied to {} before writing,\nand the {new} new file(s) recorded so Restore can delete them.",
        next_backup_dir(backup_dir, rice.name)
    );
    out.push_str("\nRe-run without --dry-run to apply.\n");
    out
}

/// Pull `hs_clone URL DIR` and `hs_run_remote INTERP URL SHA` calls out of a
/// rice command so the report can list them in plain words.
/// (url, destination folder) for clones; (url, sha256) for remote installers.
type Pairs = Vec<(String, String)>;

fn parse_actions(command: &str) -> (Pairs, Pairs) {
    let words: Vec<&str> = command.split_whitespace().collect();
    let mut clones = Vec::new();
    let mut remotes = Vec::new();
    for (i, w) in words.iter().enumerate() {
        match *w {
            "hs_clone" if i + 2 < words.len() => {
                let dir = words[i + 2].trim_matches('"').to_string();
                clones.push((words[i + 1].to_string(), dir));
            }
            "hs_run_remote" if i + 3 < words.len() => {
                remotes.push((words[i + 2].to_string(), words[i + 3].to_string()));
            }
            _ => {}
        }
    }
    (clones, remotes)
}

/// Dry-run report for a third-party GitHub rice. Prints the full script but
/// never runs it.
pub fn rice_report(
    config_dir: &Path,
    backup_dir: &Path,
    rice: &GithubRice,
    target: Distro,
    aur_helper: Option<&str>,
) -> String {
    let mut out = format!(
        "DRY RUN — {} ({}) — nothing will be run\n",
        rice.name,
        rice.github_url()
    );
    experimental_note(&mut out, target);
    if rice.archived {
        out.push_str("⚠ This repository is archived upstream and no longer maintained.\n");
    }

    if rice.legacy_conf {
        out.push_str("⚠ Only has the old hyprland.conf format, which Hyprland 0.57+ ignores.\n");
    }
    for (i, step) in rice.install_steps(target).iter().enumerate() {
        let _ = writeln!(out, "Step {}: {step}", i + 1);
    }

    section(&mut out, "1. Packages that would be installed");
    let plan = distro::build_install_plan(target, &rice.dependencies, aur_helper);
    let _ = writeln!(out, "Dependencies: {}", rice.dependencies.join(", "));
    for line in plan.combined_shell().lines() {
        let _ = writeln!(out, "  {line}");
    }
    for note in &plan.notes {
        let _ = writeln!(out, "  note: {note}");
    }

    let command = rice.command_for(target);
    let (clones, remotes) = parse_actions(command);

    section(&mut out, "2. Code that would be downloaded");
    if clones.is_empty() && remotes.is_empty() {
        out.push_str("No git clones or remote installers (see the script below).\n");
    }
    for (url, dir) in &clones {
        let pin = rice
            .pins
            .get(url)
            .map(|sha| format!("pinned to reviewed commit {}", &sha[..12.min(sha.len())]))
            .unwrap_or_else(|| "NOT pinned — latest default branch".to_string());
        let _ = writeln!(out, "  clone {url}\n     -> {dir}  ({pin})");
    }
    for (url, sha) in &remotes {
        let _ = writeln!(
            out,
            "  download + run {url}\n     only if its SHA-256 is {sha} (refuses otherwise)"
        );
    }
    if command.contains("hs_aur") {
        out.push_str("  AUR packages are built from the AUR's latest PKGBUILD (cannot be pinned).\n");
    }

    section(&mut out, "3. Files at risk & backup");
    out.push_str(
        "The rice's own installer decides which files it changes. Before launching it,\nHyprland Studio snapshots these folders:\n",
    );
    for dir in engine::RICE_CONFIG_DIRS.iter().chain(engine::EXTRA_BACKUP_DIRS) {
        let p = config_dir.join(dir);
        let state = if p.is_dir() { "exists — would be backed up" } else { "not present" };
        let _ = writeln!(out, "  {}  ({state})", p.display());
    }
    let _ = writeln!(
        out,
        "Snapshot location: {}\nFiles outside these folders (shell rc files, themes, login manager) are NOT backed up.",
        next_backup_dir(backup_dir, &format!("Before {}", rice.name))
    );

    section(&mut out, "4. Full script that would run in your terminal");
    out.push_str(&rice.build_install_script(target, aur_helper, true));
    out.push('\n');
    out
}
