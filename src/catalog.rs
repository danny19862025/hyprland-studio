use crate::distro::{self, Distro};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct GithubRice {
    pub id: String,
    pub name: String,
    pub author: String,
    pub repo: String,
    pub stars: u64,
    pub shell_engine: String,
    pub category: String,
    pub tagline: String,
    pub description: String,
    pub highlights: Vec<String>,
    pub tags: Vec<String>,
    pub palette: [String; 4],
    pub bar_style: String,
    pub native_distros: Vec<String>,
    pub dependencies: Vec<String>,
    pub default_command: String,
    #[serde(default)]
    pub distro_commands: HashMap<String, String>,
}

impl GithubRice {
    pub fn github_url(&self) -> String {
        format!("https://github.com/{}", self.repo)
    }

    pub fn formatted_stars(&self) -> String {
        if self.stars >= 1000 {
            format!("{:.1}k", (self.stars as f64) / 1000.0)
        } else {
            self.stars.to_string()
        }
    }

    pub fn supports_distro_natively(&self, distro: Distro) -> bool {
        self.native_distros.iter().any(|d| d == distro.id())
    }

    pub fn compat_label(&self, distro: Distro) -> String {
        if self.supports_distro_natively(distro) {
            format!("Native for {}", distro.short_name())
        } else {
            format!("Universal Deps + Manual/Script ({})", distro.short_name())
        }
    }

    /// Build the exact transparent shell script to install dependencies (for the
    /// user's distro) and launch this GitHub rice's installer safely.
    pub fn build_install_script(
        &self,
        distro: Distro,
        aur_helper: Option<&str>,
        install_deps: bool,
    ) -> String {
        let mut lines = vec![
            "#!/usr/bin/env bash".to_string(),
            "set -euo pipefail".to_string(),
            format!("# Hyprland Studio — One-Click Rice Plan: {}", self.name),
            format!("# Repository: {}", self.github_url()),
            format!("# Target distro: {}", distro.display_name()),
            "mkdir -p \"$HOME/HyprlandStudio-Rices\"".to_string(),
            String::new(),
        ];

        if install_deps {
            let plan = distro::build_install_plan(distro, &self.dependencies, aur_helper);
            let combined = plan.combined_shell();
            if !combined.trim().is_empty() {
                lines.push(format!(
                    "echo '==> [1/2] Installing dependencies for {}…'",
                    distro.display_name()
                ));
                lines.push(combined);
                lines.push(String::new());
            }
        }

        lines.push(format!(
            "echo '==> [2/2] Running {} setup…'",
            self.name
        ));
        let cmd = self
            .distro_commands
            .get(distro.id())
            .cloned()
            .unwrap_or_else(|| self.default_command.clone());
        lines.push(cmd);
        lines.join("\n")
    }
}

pub fn load_github_rices() -> Vec<GithubRice> {
    let raw = include_str!("../data/github-rices.json");
    serde_json::from_str(raw).expect("Embedded github-rices.json must be valid JSON")
}

/// Optionally refresh live star counts from the public GitHub API.
/// Gracefully returns only the repos that succeeded without failing offline.
pub fn fetch_live_stars(rices: &[GithubRice]) -> HashMap<String, u64> {
    let mut updated = HashMap::new();
    let Ok(client) = reqwest::blocking::Client::builder()
        .timeout(std::time::Duration::from_secs(6))
        .user_agent("HyprlandStudio/0.1")
        .build()
    else {
        return updated;
    };

    for rice in rices {
        let url = format!("https://api.github.com/repos/{}", rice.repo);
        let Ok(resp) = client.get(&url).send() else {
            continue;
        };
        if !resp.status().is_success() {
            continue;
        }
        if let Ok(json) = resp.json::<serde_json::Value>()
            && let Some(stars) = json["stargazers_count"].as_u64()
        {
            updated.insert(rice.id.clone(), stars);
        }
    }
    updated
}
