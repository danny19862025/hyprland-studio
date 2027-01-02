#!/usr/bin/env bash
# Embedded in Hyprland Studio and invoked via bash; runs dependency installation
# for any supported Linux distro, optional config apply job, or GitHub rice installer.
set -u

mode=${1:-deps}
distro=${2:-arch}
job_file=${3:--}
shift 3 2>/dev/null || true

summary=()
result=0
# Temp files Hyprland Studio wrote for this run (job JSON with full config
# copies, dependency/rice scripts). Removed when the run ends, pass or fail.
cleanup_files=()

finish() {
    local code=$1
    printf '\n╔══════════════════════════════════════════════╗\n'
    printf '║          Hyprland Studio — Setup Summary        ║\n'
    printf '╚══════════════════════════════════════════════╝\n'
    for line in "${summary[@]}"; do
        printf '  • %s\n' "$line"
    done
    if [[ "$job_file" != "-" && -n "$job_file" ]]; then
        cleanup_files+=("$job_file")
    fi
    if [[ ${#cleanup_files[@]} -gt 0 ]]; then
        rm -f -- "${cleanup_files[@]}"
    fi
    if [[ -t 0 ]]; then
        printf '\nPress Enter to close this terminal…'
        read -r _ || true
    fi
    exit "$code"
}

trap 'summary+=("Interrupted by user."); finish 130' HUP INT TERM

printf '╔══════════════════════════════════════════════╗\n'
printf '║      Hyprland Studio — Universal Installer      ║\n'
printf '╚══════════════════════════════════════════════╝\n'
printf 'Target distro: %s | Mode: %s\n\n' "$distro" "$mode"

run_step_file() {
    local script_path=$1
    if [[ ! -f "$script_path" ]]; then
        summary+=("Setup script missing: $script_path")
        return 1
    fi
    printf 'Executing reviewed plan from %s\n\n' "$script_path"
    bash "$script_path"
}

case "$mode" in
    run-script)
        script_path=${1:-}
        [[ -n "$script_path" ]] && cleanup_files+=("$script_path")
        if run_step_file "$script_path"; then
            summary+=("Completed successfully.")
        else
            result=$?
            if [[ $result -eq 10 ]]; then
                summary+=("Stopped by you. Nothing was installed.")
            else
                summary+=("It did NOT finish (code $result). Read the last lines above, then try again.")
            fi
        fi
        ;;
    apply-with-deps)
        binary=${1:-}
        deps_script=${2:-}
        [[ -n "$deps_script" ]] && cleanup_files+=("$deps_script")
        if [[ -n "$deps_script" && -f "$deps_script" ]]; then
            printf 'Step 1/2: Installing missing dependencies for %s…\n\n' "$distro"
            if bash "$deps_script"; then
                summary+=("Dependencies: installed for $distro")
            else
                summary+=("Dependencies: installation failed or cancelled; configs were NOT modified.")
                finish 1
            fi
        else
            summary+=("Dependencies: skipped or already satisfied")
        fi
        if [[ "$job_file" != "-" && -n "$binary" ]]; then
            printf '\nStep 2/2: Applying Hyprland rice with automatic backup…\n'
            if "$binary" --apply-job "$job_file"; then
                summary+=("Rice applied cleanly with full backup snapshot.")
                if [[ -n "${HYPRLAND_INSTANCE_SIGNATURE:-}" ]] && command -v hyprctl >/dev/null 2>&1; then
                    hyprctl reload >/dev/null 2>&1 && summary+=("Live Hyprland session reloaded automatically.") || true
                else
                    summary+=("Log out and choose Hyprland on the login screen to see it.")
                fi
            else
                summary+=("Config apply failed. Original configs remain untouched.")
                finish 1
            fi
        fi
        ;;
    *)
        summary+=("Unknown setup mode: $mode")
        result=1
        ;;
esac

finish "$result"
