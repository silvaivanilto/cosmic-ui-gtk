#!/usr/bin/env bash
# Run an application against the local release build with debug logging.
set -u

here="$(cd "$(dirname "$0")/.." && pwd)"
staging="$here/target/try"
library="$here/target/release/libcosmic_ui_gtk.so"
[ -f "$library" ] || { echo "build it first: just build" >&2; exit 1; }

content=0
[ "${1:-}" = "--content" ] && { content=1; shift; }
[ $# -gt 0 ] || { echo "usage: $0 [--content] <command> [args...]" >&2; exit 1; }

mkdir -p "$staging"
cp -f "$library" "$staging/"

if [ "$content" = 1 ]; then
    target="$(command -v "$1" 2>/dev/null || true)"
    extra="$here/examples/content-gtk4.css"
    if [ -n "$target" ] \
       && ! /bin/grep -qF 'libgtk-4.so.1' "$target" 2>/dev/null \
       &&   /bin/grep -qF 'libgtk-3.so.0' "$target" 2>/dev/null; then
        extra="$here/examples/content-gtk3.css"
    fi
    echo "[try.sh] extra stylesheet: $(basename "$extra")" >&2
    export COSMIC_UI_GTK_CSS_EXTRA="$extra"
fi

exec env COSMIC_UI_GTK_DEBUG=1 GIO_EXTRA_MODULES="$staging" "$@"
