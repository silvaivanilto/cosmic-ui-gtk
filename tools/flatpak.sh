#!/usr/bin/env bash
# Manage global Flatpak overrides for cosmic-ui-gtk and COSMIC configs.
set -u

action=${1:-}
modules=${2:-}
legacy="$HOME/.local/lib/gio/modules"
overrides="${XDG_DATA_HOME:-$HOME/.local/share}/flatpak/overrides"
configs=(
    com.system76.CosmicTheme.Mode
    com.system76.CosmicTheme.Dark
    com.system76.CosmicTheme.Light
    com.system76.CosmicTk
)
blur_manager=ext_background_effect_manager_v1

command -v flatpak >/dev/null || { echo "flatpak is not installed, nothing to do"; exit 0; }

apps() { flatpak list --app --columns=application 2>/dev/null; }

ours() {
    local entries="$modules;$modules:ro;$legacy;$legacy:ro"
    local config
    for config in "${configs[@]}"; do
        entries="$entries;xdg-config/cosmic/$config;xdg-config/cosmic/$config:ro"
    done
    printf '%s' "$entries"
}

prune() {
    local file=$1
    [ -f "$file" ] || return 1
    awk -v drop_fs="$(ours)" -v modules="$modules" -v legacy="$legacy" -v blur="$blur_manager" '
        function keep_fs(token,   n, i, listed) {
            n = split(drop_fs, listed, ";")
            for (i = 1; i <= n; i++) if (listed[i] != "" && listed[i] == token) return 0
            return 1
        }
        function filter_list(val, sep, drop_a, drop_b,   n, i, parts, kept) {
            kept = ""
            n = split(val, parts, sep)
            for (i = 1; i <= n; i++) {
                if (parts[i] == "" || parts[i] == drop_a || (drop_b != "" && parts[i] == drop_b))
                    continue
                kept = (kept == "" ? parts[i] : kept sep parts[i])
            }
            return kept
        }
        /^\[/ { section = $0; order[++sections] = section; next }
        /=/ {
            key = substr($0, 1, index($0, "=") - 1)
            value = substr($0, index($0, "=") + 1)
            if (key == "filesystems") {
                kept = ""
                n = split(value, tokens, ";")
                for (i = 1; i <= n; i++)
                    if (tokens[i] != "" && keep_fs(tokens[i])) kept = kept tokens[i] ";"
                if (kept == "") next
                $0 = key "=" kept
            } else if (section == "[Environment]" && key == "GIO_EXTRA_MODULES") {
                kept = filter_list(value, ":", modules, legacy)
                if (kept == "") next
                $0 = key "=" kept
            } else if (section == "[Environment]" && key == "GDK_WAYLAND_DISABLE") {
                kept = filter_list(value, ",", blur, "")
                kept = filter_list(kept, ":", blur, "")
                if (kept == "") next
                $0 = key "=" kept
            }
            body[section] = body[section] $0 "\n"
            next
        }
        END {
            blank = 0
            for (i = 1; i <= sections; i++) {
                s = order[i]
                if (body[s] == "" || seen[s]) continue
                seen[s] = 1
                if (blank++) print ""
                print s
                printf "%s", body[s]
            }
        }
    ' "$file" > "$file.new" || { rm -f "$file.new"; return 1; }
    if [ -s "$file.new" ]; then
        mv "$file.new" "$file"
    else
        rm -f "$file.new" "$file"
    fi
}

read_env_value() {
    local file=$1 key=$2
    [ -f "$file" ] || return 0
    awk -v target="$key" '
        /^\[/ { section = $0; next }
        section == "[Environment]" && index($0, target "=") == 1 {
            print substr($0, length(target) + 2)
        }
    ' "$file" | tail -n 1
}

forget_per_app() {
    local app cleared=0
    for app in $(apps); do
        grep -qF -e "$modules" -e "$legacy" -e 'xdg-config/cosmic/com.system76.CosmicTheme' \
            -e 'xdg-config/cosmic/com.system76.CosmicTk' \
            "$overrides/$app" 2>/dev/null || continue
        prune "$overrides/$app" && cleared=$((cleared + 1))
    done
    [ "$cleared" -gt 0 ] && echo "cleared $cleared per-application override(s) this tool had written"
    return 0
}

case "$action" in
enable)
    [ -d "$modules" ] || { echo "run 'just install-user' first" >&2; exit 1; }
    forget_per_app
    prune "$overrides/global"
    existing_gio="$(read_env_value "$overrides/global" GIO_EXTRA_MODULES)"
    existing_gdk="$(read_env_value "$overrides/global" GDK_WAYLAND_DISABLE)"
    gio_val="${existing_gio:+${existing_gio}:}$modules"
    gdk_val="${existing_gdk:+${existing_gdk},}$blur_manager"
    grants=(--filesystem="$modules":ro --env=GIO_EXTRA_MODULES="$gio_val"
            --env=GDK_WAYLAND_DISABLE="$gdk_val")
    for config in "${configs[@]}"; do
        grants+=(--filesystem=xdg-config/cosmic/"$config":ro)
    done
    if flatpak override --user "${grants[@]}"; then
        echo "granted to every flatpak, installed or not yet, through the global override:"
        printf '  %s\n' "${grants[@]}"
        echo "flatpaks pick that up the next time they start."
    else
        exit 1
    fi
    ;;
disable)
    had=0
    grep -qF -e "$modules" -e "$legacy" -e 'xdg-config/cosmic/com.system76.CosmicTheme' \
        -e 'xdg-config/cosmic/com.system76.CosmicTk' \
        -e "$blur_manager" "$overrides/global" 2>/dev/null && had=1
    forget_per_app
    prune "$overrides/global"
    if [ "$had" = 1 ]; then
        echo "revoked from every flatpak, leaving any grant this tool did not write"
    else
        echo "no global flatpak grant of ours was in place"
    fi
    ;;
*)
    echo "usage: $0 {enable|disable} <modules-dir>" >&2
    exit 1
    ;;
esac
