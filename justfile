name       := "cosmic-ui-gtk"
lib        := "libcosmic_ui_gtk.so"
version    := `sed -n 's/^version = "\(.*\)"/\1/p' Cargo.toml | head -1`
multiarch  := `dpkg-architecture -qDEB_HOST_MULTIARCH 2>/dev/null || gcc -print-multiarch 2>/dev/null || true`
gio_subdir := if multiarch != "" { 'lib' / multiarch / 'gio/modules' } else if path_exists('/usr/lib64/gio/modules') == 'true' { 'lib64/gio/modules' } else { 'lib/gio/modules' }
deb_arch   := `dpkg-architecture -qDEB_HOST_ARCH 2>/dev/null || echo amd64`
maintainer := env('MAINTAINER', 'Marcelo <marcelo.sobrinho@outlook.com>')
sudo       := env('SUDO', 'sudo')

prefix       := env('PREFIX', '/usr')
libdir       := env('LIBDIR', prefix / gio_subdir)
docdir       := prefix / 'share/doc' / name
datadir      := prefix / 'share' / name
user_libdir  := home_directory() / '.local/lib' / name
legacy_lib   := home_directory() / '.local/lib/gio/modules' / lib
session_envd := home_directory() / '.config/environment.d'
session_env  := session_envd / '95-cosmic-ui-gtk.conf'
user_datadir := home_directory() / '.local/share' / name
user_icondir := env('XDG_DATA_HOME', home_directory() / '.local/share') / 'icons/Cosmic/scalable/actions'
debroot      := 'target/deb' / name

[private]
default:
    @just --list

build:
    cargo build --release --locked

check:
    cargo fmt --all -- --check
    cargo clippy --release --all-targets -- -D warnings
    cargo test --release --locked

# Check that installing, repeating and uninstalling all converge
test-install:
    tests/install.sh

# Install for native applications and for every flatpak
setup: install install-user icons-enable flatpak-enable session-enable
    @printf '\n%s\n' 'Done. What that means:'
    @printf '  %s\n' 'applications started from now on pick the library up'
    @printf '  %s\n' 'applications already open keep the copy they loaded'
    @printf '  %s\n' 'the blur setting reaches applications opened from now on'
    @printf '  %s\n' 'run `just status` to see what is in place'

# Install for native applications and for every flatpak (user-only, no root needed)
setup-user: install-user icons-enable flatpak-enable session-enable-user
    @printf '\n%s\n' 'Done (user-only install). What that means:'
    @printf '  %s\n' 'flatpaks pick the library up on their next start'
    @printf '  %s\n' 'native applications pick it up via GIO_EXTRA_MODULES at your next login'
    @printf '  %s\n' 'run `just status` to see what is in place'

# Copy the library to one tree, atomically so running applications keep their mapping
[private]
stage destdir sudo='':
    #!/usr/bin/env bash
    set -euo pipefail
    src_root="$PWD"
    script='
    set -euo pipefail
    src_root=$1 lib=$2 libdir=$3 docdir=$4 datadir=$5
    place() {
        local source=$1 target=$2
        install -D -m 0644 "$source" "$target.new"
        mv -f "$target.new" "$target"
    }
    place "$src_root/target/release/$lib" "$libdir/$lib"
    place "$src_root/README.md" "$docdir/README.md"
    place "$src_root/LICENSE" "$docdir/LICENSE"
    place "$src_root/LICENSE.GPL-3" "$docdir/LICENSE.GPL-3"
    install -d -m 0755 "$datadir/examples"
    for sheet in "$src_root"/examples/*.css; do
        place "$sheet" "$datadir/examples/$(basename "$sheet")"
    done
    '
    if [ -n '{{sudo}}' ]; then
        {{sudo}} bash -c "$script" _ \
            "$src_root" '{{lib}}' '{{destdir}}{{libdir}}' '{{destdir}}{{docdir}}' '{{destdir}}{{datadir}}'
    else
        bash -c "$script" _ \
            "$src_root" '{{lib}}' '{{destdir}}{{libdir}}' '{{destdir}}{{docdir}}' '{{destdir}}{{datadir}}'
    fi

# Install for applications running on the system
install: build (stage '' sudo)
    @printf '%s\n' 'installed {{libdir}}/{{lib}}'
    @printf '%s\n' '          {{docdir}} and {{datadir}}'
    @printf '%s\n' 'GTK applications pick it up on their next start; open ones keep the old copy.'

# Install the copy flatpaks can reach
install-user: build
    #!/usr/bin/env bash
    set -euo pipefail
    if [ -e '{{legacy_lib}}' ]; then
        rm -f '{{legacy_lib}}'
        printf '%s\n' 'removed the copy this tool used to install at {{legacy_lib}}'
    fi
    install -D -m 0644 target/release/{{lib}} '{{user_libdir}}/{{lib}}.new'
    mv -f '{{user_libdir}}/{{lib}}.new' '{{user_libdir}}/{{lib}}'
    install -d -m 0755 '{{user_datadir}}/examples'
    install -m 0644 examples/*.css '{{user_datadir}}/examples/'
    printf '%s\n' 'installed {{user_libdir}}/{{lib}} — this is the copy flatpaks reach'

# Give the symbolic icons the COSMIC theme lacks the icon libcosmic uses for them
icons-enable: icons-disable
    #!/usr/bin/env bash
    set -euo pipefail
    theme=''
    IFS=: read -r -a dirs <<< "${XDG_DATA_DIRS:-/usr/local/share:/usr/share}"
    for dir in "${dirs[@]}"; do
        if [ -r "$dir/icons/Cosmic/index.theme" ]; then theme="$dir/icons/Cosmic"; break; fi
    done
    if [ -z "$theme" ]; then
        printf '%s\n' 'the COSMIC icon theme is not installed, no icon aliases'
        exit 0
    fi
    linked=0
    while read -r from to _; do
        case "$from" in ''|'#'*|'!'*) continue ;; esac
        # Never shadow an icon COSMIC draws itself.
        [ -z "$(find "$theme" -name "$from.svg" -print -quit)" ] || continue
        target="$(find "$theme/scalable" -name "$to.svg" -print -quit)"
        [ -n "$target" ] || continue
        install -d -m 0755 '{{user_icondir}}'
        ln -sfn "$target" '{{user_icondir}}'/"$from.svg"
        linked=$((linked + 1))
    done < icons/cosmic-aliases
    printf '%s\n' "linked $linked icon aliases into {{user_icondir}}"
    # Cosmic and Pop stay the main themes; where both lack an icon, it comes
    # from Papirus before Adwaita. A copy of each one's index.theme in the
    # user's icons folder, which GTK reads before the system's, puts Papirus
    # in its inheritance before Adwaita (or before hicolor). The dark or light
    # Papirus follows the COSMIC mode at install time.
    dark=true
    mode="${XDG_CONFIG_HOME:-$HOME/.config}/cosmic/com.system76.CosmicTheme.Mode/v1/is_dark"
    if [ -r "$mode" ] && [ "$(tr -d '[:space:]' < "$mode")" = false ]; then dark=false; fi
    if $dark; then papirus=Papirus-Dark; else papirus=Papirus; fi
    found=''
    for dir in "${dirs[@]}"; do
        if [ -r "$dir/icons/$papirus/index.theme" ]; then found=yes; break; fi
    done
    if [ -z "$found" ]; then
        printf '%s\n' "$papirus is not installed, icons COSMIC lacks keep coming from its own fallbacks"
        exit 0
    fi
    icons_home="$(dirname "$(dirname "$(dirname '{{user_icondir}}')")")"
    for name in Cosmic Pop; do
        source=''
        for dir in "${dirs[@]}"; do
            if [ -r "$dir/icons/$name/index.theme" ]; then source="$dir/icons/$name/index.theme"; break; fi
        done
        [ -n "$source" ] || continue
        install -d -m 0755 "$icons_home/$name"
        { printf '%s\n' '# GENERATED BY cosmic-ui-gtk: Papirus fills in what COSMIC and Pop lack'
          awk -v papirus="$papirus" 'BEGIN { FS = OFS = "," }
            /^Inherits=/ {
                sub(/^Inherits=/, ""); out = ""; done = 0
                for (i = 1; i <= NF; i++) {
                    if (!done && ($i == "Adwaita" || $i == "hicolor")) { out = out (out ? "," : "") papirus; done = 1 }
                    if ($i != papirus) out = out (out ? "," : "") $i
                }
                if (!done) out = out (out ? "," : "") papirus
                print "Inherits=" out; next
            }
            { print }' "$source"
        } > "$icons_home/$name/index.theme.new"
        mv -f "$icons_home/$name/index.theme.new" "$icons_home/$name/index.theme"
    done
    printf '%s\n' "icons Cosmic and Pop lack now come from $papirus"

# Take the icon aliases away, and nothing else of the user's Cosmic icons
[private]
icons-disable:
    #!/usr/bin/env bash
    set -euo pipefail
    user_theme="$(dirname "$(dirname '{{user_icondir}}')")"
    while read -r from _; do
        case "$from" in ''|'#'*) continue ;; esac
        from="${from#!}"
        link='{{user_icondir}}'/"$from.svg"
        if [ -L "$link" ]; then
            case "$(readlink "$link")" in */icons/Cosmic/*) rm -f "$link" ;; esac
        fi
    done < icons/cosmic-aliases
    # The Papirus fallback, only the copies this project wrote.
    icons_home="$(dirname "$user_theme")"
    for name in Cosmic Pop; do
        index="$icons_home/$name/index.theme"
        if [ -f "$index" ] && head -n 1 "$index" | grep -q '^# GENERATED BY cosmic-ui-gtk'; then
            rm -f "$index"
        fi
    done
    rmdir "$icons_home/Pop" 2>/dev/null || true
    # The three directories the aliases live in, only when left empty.
    rmdir '{{user_icondir}}' 2>/dev/null || true
    rmdir "$(dirname '{{user_icondir}}')" 2>/dev/null || true
    rmdir "$(dirname "$(dirname '{{user_icondir}}')")" 2>/dev/null || true

# Hand the blur protocol to this library in applications the session starts
session-enable:
    #!/usr/bin/env bash
    set -euo pipefail
    install -d -m 0755 '{{session_envd}}'
    printf '%s\n' 'GDK_WAYLAND_DISABLE=${GDK_WAYLAND_DISABLE:+${GDK_WAYLAND_DISABLE}:}ext_background_effect_manager_v1' \
        > '{{session_env}}.new'
    mv -f '{{session_env}}.new' '{{session_env}}'
    printf '%s\n' 'wrote {{session_env}}'
    just session-reload

# Hand blur and user GIO module loading to this library without touching /usr
session-enable-user:
    #!/usr/bin/env bash
    set -euo pipefail
    install -d -m 0755 '{{session_envd}}'
    printf '%s\n%s\n' \
        'GDK_WAYLAND_DISABLE=${GDK_WAYLAND_DISABLE:+${GDK_WAYLAND_DISABLE}:}ext_background_effect_manager_v1' \
        'GIO_EXTRA_MODULES=${GIO_EXTRA_MODULES:+${GIO_EXTRA_MODULES}:}{{user_libdir}}' \
        > '{{session_env}}.new'
    mv -f '{{session_env}}.new' '{{session_env}}'
    printf '%s\n' 'wrote {{session_env}} (with GIO_EXTRA_MODULES for user-only install)'
    just session-reload

# Give it back to GTK
[private]
session-disable:
    #!/usr/bin/env bash
    set -euo pipefail
    if [ -e '{{session_env}}' ]; then
        rm -f '{{session_env}}'
        printf '%s\n' 'removed {{session_env}}'
    else
        printf '%s\n' 'no session setting was in place'
    fi
    just session-reload

# COSMIC starts applications as systemd user services, and the user manager
# reads environment.d only when it starts or reloads: reload it, so the setting
# reaches applications opened from now on without a new login. A reload keeps
# a variable whose file was removed, so the manager's name is taken out of it.
[private]
session-reload:
    #!/usr/bin/env bash
    set -euo pipefail
    if ! systemctl --user show-environment >/dev/null 2>&1; then
        printf '%s\n' 'no systemd user session here: the setting applies from your next login'
        exit 0
    fi
    systemctl --user daemon-reload
    if [ ! -e '{{session_env}}' ]; then
        drop_from_env() {
            local var=$1 token=$2 current rest
            current=$(systemctl --user show-environment | sed -n "s/^${var}=//p")
            rest=$(printf '%s' "$current" | tr ':' '\n' | grep -vxF "$token" | grep -v '^$' | paste -sd: || true)
            if [ -n "$current" ] && [ -z "$rest" ]; then
                systemctl --user unset-environment "$var"
            elif [ "$rest" != "$current" ]; then
                systemctl --user set-environment "${var}=${rest}"
            fi
        }
        drop_from_env GDK_WAYLAND_DISABLE ext_background_effect_manager_v1
        drop_from_env GIO_EXTRA_MODULES '{{user_libdir}}'
    fi
    printf '%s\n' 'the user session reloaded it: applications opened from now on follow it'

# Grant the user copy to every flatpak, present and future
flatpak-enable:
    tools/flatpak.sh enable '{{user_libdir}}'

# Take that grant back
flatpak-disable:
    tools/flatpak.sh disable '{{user_libdir}}'

# Remove everything this installed
uninstall: flatpak-disable session-disable icons-disable uninstall-user uninstall-system
    @printf '\n%s\n' 'Nothing of this library is left pointing at a file that no longer exists.'
    @printf '%s\n' 'Applications already open keep what they loaded until they restart.'

[private]
uninstall-system:
    #!/usr/bin/env bash
    set -euo pipefail
    for tree in '{{docdir}}' '{{datadir}}'; do
        case "$tree" in
            */{{name}}) ;;
            *) printf '%s\n' "refusing to remove $tree, it is not a {{name}} directory" >&2; exit 1 ;;
        esac
    done
    if [ ! -e '{{libdir}}/{{lib}}' ] && [ ! -d '{{docdir}}' ] && [ ! -d '{{datadir}}' ]; then
        printf '%s\n' 'nothing was installed for the system'
        exit 0
    fi
    script='
    set -euo pipefail
    target_lib=$1 docdir=$2 datadir=$3
    if [ -e "$target_lib" ]; then
        rm -f "$target_lib"
        printf "%s\n" "removed $target_lib"
    fi
    for tree in "$docdir" "$datadir"; do
        if [ -d "$tree" ]; then
            rm -rf "$tree"
            printf "%s\n" "removed $tree"
        fi
    done
    '
    if [ -n '{{sudo}}' ]; then
        {{sudo}} bash -c "$script" _ '{{libdir}}/{{lib}}' '{{docdir}}' '{{datadir}}'
    else
        bash -c "$script" _ '{{libdir}}/{{lib}}' '{{docdir}}' '{{datadir}}'
    fi

[private]
uninstall-user:
    #!/usr/bin/env bash
    set -euo pipefail
    removed=0
    for leftover in '{{user_libdir}}/{{lib}}' '{{legacy_lib}}'; do
        if [ -e "$leftover" ]; then
            rm -f "$leftover"
            printf '%s\n' "removed $leftover"
            removed=1
        fi
    done
    for tree in '{{user_libdir}}' '{{user_datadir}}'; do
        if [ -d "$tree" ]; then
            rm -rf "$tree"
            printf '%s\n' "removed $tree"
            removed=1
        fi
    done
    [ "$removed" = 1 ] || printf '%s\n' 'nothing was installed for your user'

# Report what is in place and what is actually driving your session
status:
    #!/usr/bin/env bash
    set -u
    say() { printf '  %-7s %s\n' "$1" "$2"; }
    present() { [ -e "$1" ] && say yes "$2" || say no "$2"; }
    printf '%s\n' 'Installed:'
    present '{{libdir}}/{{lib}}' 'system copy at {{libdir}}/{{lib}}'
    present '{{user_libdir}}/{{lib}}' 'copy flatpaks reach at {{user_libdir}}/{{lib}}'
    present '{{legacy_lib}}' 'stale copy at {{legacy_lib}} (run `just install-user` to clear)'
    present '{{session_env}}' 'session setting at {{session_env}}'
    aliases=$(find '{{user_icondir}}' -maxdepth 1 -type l 2>/dev/null | wc -l)
    [ "$aliases" -gt 0 ] && say yes "$aliases COSMIC icon aliases at {{user_icondir}}" \
        || say no 'COSMIC icon aliases (run `just icons-enable`)'
    overrides="${XDG_DATA_HOME:-$HOME/.local/share}/flatpak/overrides/global"
    if grep -qF '{{user_libdir}}' "$overrides" 2>/dev/null; then
        say yes 'flatpak grant in the global override'
    else
        say no 'flatpak grant in the global override'
    fi
    printf '\n%s\n' 'Driving the blur:'
    if printf '%s' "${GDK_WAYLAND_DISABLE:-}" | grep -q 'ext_background_effect_manager_v1'; then
        say yes 'GDK_WAYLAND_DISABLE names the manager in this shell'
    elif systemctl --user show-environment 2>/dev/null | grep -q '^GDK_WAYLAND_DISABLE=.*ext_background_effect_manager_v1'; then
        say yes 'the user session hands GDK_WAYLAND_DISABLE to the applications it starts'
    elif [ -e '{{session_env}}' ]; then
        say no 'the session setting is installed but has not reached this shell'
        printf '          %s\n' 'environment.d only reaches what the systemd user session starts;'
        printf '          %s\n' 'the library claims the protocol itself for anything else.'
    else
        say no 'nothing hands the blur to this library yet'
    fi
    printf '\n%s\n' 'COSMIC appearance:'
    for leaf in gtk-3.0 gtk-4.0; do
        sheet="${XDG_CONFIG_HOME:-$HOME/.config}/$leaf/gtk.css"
        if grep -qF 'GENERATED BY COSMIC' "$sheet" 2>/dev/null; then
            say yes "COSMIC palette for $leaf"
        else
            say no "COSMIC palette for $leaf (the library falls back to the GTK colours)"
        fi
    done
    root="${XDG_CONFIG_HOME:-$HOME/.config}/cosmic"
    sysroot="/usr/share/cosmic"
    read_cosmic() {
        if [ -r "$root/$1" ]; then cat "$root/$1"
        elif [ -r "$sysroot/$1" ]; then cat "$sysroot/$1"
        else echo unknown; fi
    }
    dark=$(read_cosmic "com.system76.CosmicTheme.Mode/v1/is_dark")
    mode=$([ "$dark" = false ] && echo Light || echo Dark)
    frosted=$(read_cosmic "com.system76.CosmicTheme.$mode/v2/frosted_windows")
    say "$frosted" "frosted_windows in the $mode theme"

# Build a .deb
deb: build (stage debroot)
    install -d -m 0755 {{debroot}}/DEBIAN
    printf '%s\n' \
      'Package: {{name}}' \
      'Version: {{version}}' \
      'Section: x11' \
      'Priority: optional' \
      'Architecture: {{deb_arch}}' \
      'Depends: libc6, libwayland-client0' \
      'Maintainer: {{maintainer}}' \
      'Description: Make GTK windows follow the COSMIC appearance settings' \
      ' A GIO module that lets GTK3 and GTK4 applications pick up the COSMIC' \
      ' desktop appearance: frosted glass when it is enabled, the accent colour' \
      ' on window decorations, and the theme corner radius. It follows the' \
      ' configuration rather than forcing a look, and stays inert when the blur' \
      ' is unavailable.' \
      > {{debroot}}/DEBIAN/control
    dpkg-deb --root-owner-group --build {{debroot}} target/deb/{{name}}_{{version}}_{{deb_arch}}.deb
    @ls -l target/deb/*.deb

clean:
    cargo clean
