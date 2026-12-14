#!/usr/bin/env bash
# Check that installing, repeating, recovering and uninstalling all converge.
set -uo pipefail

root="$(cd "$(dirname "$0")/.." && pwd)"
cd "$root"

name=cosmic-ui-gtk
lib=libcosmic_ui_gtk.so
multiarch="$(dpkg-architecture -qDEB_HOST_MULTIARCH 2>/dev/null || gcc -print-multiarch 2>/dev/null || true)"
if [ -n "$multiarch" ]; then
    gio_subdir="lib/$multiarch/gio/modules"
elif [ -d /usr/lib64/gio/modules ]; then
    gio_subdir="lib64/gio/modules"
else
    gio_subdir="lib/gio/modules"
fi

real_home="$HOME"
work="$(mktemp -d)"
trap 'rm -rf "$work"' EXIT
prefix="$work/prefix"
fake_home="$work/home"
stub="$work/stub"
mkdir -p "$prefix" "$fake_home" "$stub"

cat > "$stub/flatpak" <<'STUB'
#!/bin/sh
case "${1:-}" in
    list) exit 0 ;;
    override) printf '%s\n' "$*" >> "${FLATPAK_STUB_LOG:-/dev/null}" ; exit 0 ;;
    *) exit 0 ;;
esac
STUB
chmod +x "$stub/flatpak"
export FLATPAK_STUB_LOG="$work/override.log"

module="$prefix/$gio_subdir/$lib"
docs="$prefix/share/doc/$name"
data="$prefix/share/$name"
user_lib="$fake_home/.local/lib/$name/$lib"
user_data="$fake_home/.local/share/$name"
legacy="$fake_home/.local/lib/gio/modules/$lib"
session="$fake_home/.config/environment.d/95-cosmic-ui-gtk.conf"
overrides="$fake_home/.local/share/flatpak/overrides/global"
icons="$fake_home/.local/share/icons/Cosmic/scalable/actions"

# A COSMIC icon theme of our own: list-add exists and value-increase does not,
# so value-increase gets an alias; document-edit exists in the theme itself,
# so it must never be shadowed; pin is missing, so view-pin gets nothing.
share="$work/share"
mkdir -p "$share/icons/Cosmic/scalable/actions"
printf '[Icon Theme]\nName=COSMIC\nInherits=Pop,hicolor\n' > "$share/icons/Cosmic/index.theme"
# Pop, which COSMIC inherits, and Papirus, which fills in what both lack.
mkdir -p "$share/icons/Pop"
printf '[Icon Theme]\nName=Pop\nInherits=Pop-Extra,Adwaita,hicolor\n' > "$share/icons/Pop/index.theme"
mkdir -p "$share/icons/Papirus-Dark"
printf '[Icon Theme]\nName=Papirus-Dark\n' > "$share/icons/Papirus-Dark/index.theme"
for icon in list-add-symbolic document-edit-symbolic edit-symbolic; do
    printf '<svg/>\n' > "$share/icons/Cosmic/scalable/actions/$icon.svg"
done

failures=0
checks=0

ok() { checks=$((checks + 1)); printf '  ok    %s\n' "$1"; }
bad() { checks=$((checks + 1)); failures=$((failures + 1)); printf '  FAIL  %s\n' "$1"; }
exists() { [ -e "$1" ] && ok "$2" || bad "$2"; }
absent() { [ -e "$1" ] && bad "$2" || ok "$2"; }
holds() { grep -qF -- "$2" "$1" 2>/dev/null && ok "$3" || bad "$3"; }
lacks() { grep -qF -- "$2" "$1" 2>/dev/null && bad "$3" || ok "$3"; }

run() {
    env HOME="$fake_home" \
        XDG_DATA_HOME="$fake_home/.local/share" \
        XDG_CONFIG_HOME="$fake_home/.config" \
        XDG_RUNTIME_DIR="$fake_home/run" \
        XDG_DATA_DIRS="$share" \
        DBUS_SESSION_BUS_ADDRESS="unix:path=$fake_home/run/no-bus" \
        RUSTUP_HOME="${RUSTUP_HOME:-$real_home/.rustup}" \
        CARGO_HOME="${CARGO_HOME:-$real_home/.cargo}" \
        PREFIX="$prefix" SUDO= PATH="$stub:$PATH" \
        just "$@" > "$work/out" 2>&1
    local code=$?
    [ "$code" = 0 ] || { printf '  FAIL  just %s exited %s\n' "$*" "$code"; sed 's/^/        /' "$work/out"; failures=$((failures + 1)); }
    checks=$((checks + 1))
    return 0
}

no_leftover_staging() {
    local found
    found="$(find "$prefix" "$fake_home" -name '*.new' 2>/dev/null)"
    [ -z "$found" ] && ok "$1" || { bad "$1"; printf '        %s\n' "$found"; }
}

everything_is_in_place() {
    exists "$module" 'the module is installed for the system'
    exists "$docs/README.md" 'the README is installed'
    exists "$docs/LICENSE" 'the licence is installed'
    exists "$data/examples/content-gtk3.css" 'the example stylesheets are installed'
    exists "$user_lib" 'the copy flatpaks reach is installed'
    exists "$user_data/examples/content-gtk4.css" 'the user examples are installed'
    holds "$session" 'ext_background_effect_manager_v1' 'the session setting names the blur manager'
    [ "$(readlink "$icons/value-increase-symbolic.svg")" = "$share/icons/Cosmic/scalable/actions/list-add-symbolic.svg" ] \
        && ok 'a missing icon is aliased to the COSMIC one' || bad 'a missing icon is aliased to the COSMIC one'
    absent "$icons/document-edit-symbolic.svg" 'an icon COSMIC draws itself is not shadowed'
    absent "$icons/view-pin-symbolic.svg" 'an alias whose COSMIC icon is missing is skipped'
    holds "$fake_home/.local/share/icons/Cosmic/index.theme" 'Inherits=Pop,Papirus-Dark,hicolor' 'Cosmic falls to Pop, then Papirus'
    holds "$fake_home/.local/share/icons/Pop/index.theme" 'Inherits=Pop-Extra,Papirus-Dark,Adwaita,hicolor' 'Pop falls to Papirus before Adwaita'
    no_leftover_staging 'no staging file is left behind'
}

printf '%s\n' '== a clean install =='
run build
run install
run install-user
run icons-enable
run session-enable
everything_is_in_place
cmp -s target/release/"$lib" "$module" && ok 'the installed module is the one just built' \
    || bad 'the installed module is the one just built'

# systemd expands the session file itself: an empty GDK_WAYLAND_DISABLE must
# not leave a leading ':' (GTK 4 then prints its protocol list in every app).
generator=/usr/lib/systemd/user-environment-generators/30-systemd-environment-d-generator
if [ -x "$generator" ]; then
    expanded=$(env -i HOME="$fake_home" XDG_CONFIG_HOME="$fake_home/.config" "$generator" | grep '^GDK_WAYLAND_DISABLE=' || true)
    [ "$expanded" = 'GDK_WAYLAND_DISABLE=ext_background_effect_manager_v1' ] \
        && ok 'an empty GDK_WAYLAND_DISABLE expands without a leading separator' \
        || bad "an empty GDK_WAYLAND_DISABLE expands without a leading separator (got: $expanded)"
    expanded=$(env -i HOME="$fake_home" XDG_CONFIG_HOME="$fake_home/.config" GDK_WAYLAND_DISABLE=wp_viewporter "$generator" | grep '^GDK_WAYLAND_DISABLE=' || true)
    [ "$expanded" = 'GDK_WAYLAND_DISABLE=wp_viewporter:ext_background_effect_manager_v1' ] \
        && ok 'a GDK_WAYLAND_DISABLE already set keeps its protocols' \
        || bad "a GDK_WAYLAND_DISABLE already set keeps its protocols (got: $expanded)"
fi

printf '%s\n' '== installing again changes nothing =='
tree() { { find "$prefix" "$fake_home" -type f | sort | xargs -r md5sum; find "$fake_home" -type l -printf '%p %l\n' | sort; } | md5sum; }
before="$(tree)"
run install
run install-user
run icons-enable
run session-enable
after="$(tree)"
[ "$before" = "$after" ] && ok 'the second install leaves the same tree' \
    || bad 'the second install leaves the same tree'

printf '%s\n' '== an interrupted install is repaired =='
: > "$module"
printf 'GDK_WAYLAND_DISABLE=${GDK_WAYLAND_' > "$session"
touch "$module.new" "$fake_home/.local/lib/$name/$lib.new"
mkdir -p "$(dirname "$legacy")" && touch "$legacy"
rm -rf "$data/examples"
rm -f "$icons/value-increase-symbolic.svg"
ln -s "$share/icons/Cosmic/scalable/actions/list-add-symbolic.svg" "$icons/document-edit-symbolic.svg"
run install
run install-user
run icons-enable
run session-enable
everything_is_in_place
cmp -s target/release/"$lib" "$module" && ok 'the truncated module was replaced' \
    || bad 'the truncated module was replaced'
absent "$legacy" 'the stale copy was cleared'

printf '%s\n' '== uninstalling keeps what we never wrote =='
mkdir -p "$(dirname "$overrides")"
cat > "$overrides" <<OVERRIDE
[Context]
filesystems=xdg-config/kdeglobals:ro;$fake_home/.local/lib/$name:ro;xdg-data/color-schemes:ro;xdg-config/cosmic/com.system76.CosmicTheme.Dark;

[Environment]
GIO_EXTRA_MODULES=/opt/custom/gio:$fake_home/.local/lib/$name
GDK_WAYLAND_DISABLE=wp_viewporter,ext_background_effect_manager_v1
EDITOR=vim
OVERRIDE
printf '<svg/>\n' > "$icons/my-own-symbolic.svg"
run uninstall
absent "$icons/value-increase-symbolic.svg" 'the icon aliases are gone'
absent "$fake_home/.local/share/icons/Cosmic/index.theme" 'the Papirus fallback is gone'
absent "$fake_home/.local/share/icons/Pop" 'the Pop copy is gone'
exists "$icons/my-own-symbolic.svg" 'an icon the user put there survived'
rm -f "$icons/my-own-symbolic.svg"
absent "$module" 'the system module is gone'
absent "$docs" 'the documentation directory is gone'
absent "$data" 'the data directory is gone'
absent "$user_lib" 'the user copy is gone'
absent "$user_data" 'the user data directory is gone'
absent "$session" 'the session setting is gone'
holds "$overrides" 'kdeglobals' 'a foreign filesystem grant survived'
holds "$overrides" 'color-schemes' 'a second foreign grant survived'
holds "$overrides" 'EDITOR=vim' 'a foreign environment variable survived'
holds "$overrides" 'GIO_EXTRA_MODULES=/opt/custom/gio' 'a foreign GIO_EXTRA_MODULES entry survived'
holds "$overrides" 'GDK_WAYLAND_DISABLE=wp_viewporter' 'a foreign GDK_WAYLAND_DISABLE protocol survived'
lacks "$overrides" "$name" 'our own filesystem grant is gone'
lacks "$overrides" 'ext_background_effect_manager_v1' 'our own blur protocol entry is gone'

printf '%s\n' '== uninstalling again is still clean =='
run uninstall
absent "$module" 'nothing came back'
absent "$user_lib" 'nothing came back for the user'
absent "$fake_home/.local/share/icons/Cosmic" 'the emptied alias directories are gone'

printf '\n%s\n' "$checks checks, $failures failure(s)"
[ "$failures" = 0 ]
