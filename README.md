# cosmic-ui-gtk

Brings the **libcosmic** visual language — frosted glass, live COSMIC palette,
typography, corner radii, spacing, and widget styling — to GTK 3, GTK 4, and
libadwaita applications.

![GTK widgets styled with cosmic-ui-gtk following COSMIC's dark theme and frosted glass](docs/showcase.png)

## What it does

`cosmic-ui-gtk` is a lightweight, zero-dependency GIO module (`libcosmic_ui_gtk.so`)
that loads into GTK 3 and GTK 4 processes on Wayland. It reads your live COSMIC
settings (`~/.config/cosmic/`) and translates them into GTK stylesheets and
compositor blur requests:

- **Frosted glass**: requests `ext_background_effect_manager_v1` blur from
  `cosmic-comp` and applies the configured window, sidebar, and secondary-pane
  opacities (turning maximized/fullscreen windows solid when
  `frosted_maximized_apps` is off).
- **Full widget styling**: styles buttons, entries, search fields, dropdowns,
  combo boxes, switches, sliders, spin buttons, checks/radios, tabs, lists,
  tables (`GtkTreeView` and `GtkColumnView`), menus, popovers (without tails),
  dialogs, toasts, scrollbars, header bars, and sidebars according to
  libcosmic's rules and spacing scale.
- **Live reload**: watches COSMIC and GTK config directories via `inotify` so
  theme, accent, density, high-contrast, and frosted-glass changes apply to
  already-open windows immediately.
- **Icon aliases**: maps symbolic icons that GTK requests but COSMIC's icon
  theme lacks (such as spin-button, sidebar-toggle, and password-peek icons) to
  the corresponding COSMIC icons, with Papirus fallback when installed.

Everything follows your COSMIC configuration rather than hardcoding a look. When
frosted glass is disabled — or on X11 / compositors without blur — windows stay
solid and keep working normally.

## Installing

Prebuilt `.deb`, `.rpm`, and Arch Linux (`.pkg.tar.zst`) packages are published
on the [Releases](https://github.com/silvaivanilto/cosmic-ui-gtk/releases) tab.

To build from source on a COSMIC Wayland session, you need `git`, `just`, and
Rust 1.82 or newer. On Pop!_OS, Ubuntu, or Debian:

```sh
sudo apt install git just cargo
```

Build and install:

```sh
git clone https://github.com/silvaivanilto/cosmic-ui-gtk
cd cosmic-ui-gtk
just setup
```

`just setup` installs:
1. the system GIO module for native applications (`/usr/lib/…/gio/modules/libcosmic_ui_gtk.so` or `/usr/lib64/gio/modules/libcosmic_ui_gtk.so`);
2. a user copy for Flatpak sandboxes (`~/.local/lib/cosmic-ui-gtk/libcosmic_ui_gtk.so`);
3. global Flatpak overrides (`tools/flatpak.sh enable`) so Flatpak apps pick it up automatically;
4. icon aliases (`~/.local/share/icons/Cosmic`);
5. `~/.config/environment.d/95-cosmic-ui-gtk.conf` setting `GDK_WAYLAND_DISABLE` so GTK 4.23.3+ does not claim the blur protocol with a misaligned shadow margin.

For a user-only installation without `sudo`:

```sh
just setup-user
```

To remove everything cleanly:

```sh
just uninstall
```

### Recipes

| recipe | does |
| --- | --- |
| `just setup` | full system + Flatpak + session install |
| `just setup-user` | user-only install without root |
| `just uninstall` | removes every installed file, link, and override |
| `just install` | installs the system GIO module |
| `just install-user` | installs the Flatpak-accessible copy |
| `just flatpak-enable` / `flatpak-disable` | manages global Flatpak overrides |
| `just session-enable` / `session-reload` | configures and reloads `environment.d` |
| `just icons-enable` | links missing symbolic icons to COSMIC equivalents |
| `just status` | prints installed paths, blur ownership, and config status |
| `just check` | runs `cargo fmt`, `clippy`, and all tests |
| `just test-install` | verifies install/repeat/uninstall against a temporary prefix |
| `just deb` | builds a `.deb` package |

## Environment Variables

| variable | effect |
| --- | --- |
| `COSMIC_UI_GTK_DEBUG=1` | log diagnostics to `stderr` |
| `COSMIC_UI_GTK_ALPHA=0.78` | force frosted glass at a specific opacity (`0.05`–`1.0`) |
| `COSMIC_UI_GTK_CSS_EXTRA=file.css` | append custom CSS rules after the generated stylesheet |
| `COSMIC_UI_GTK_CSS=file.css` | replace the component rules (COSMIC's generated palette is still prepended) |
| `COSMIC_UI_GTK_NO_CSS=1` | attach Wayland blur only, without loading stylesheets |
| `COSMIC_UI_GTK_DISABLE=1` | disable the module completely for that process |

Helpers for testing locally without installing:

- `./tools/try.sh <app>` runs an application with `COSMIC_UI_GTK_DEBUG=1` against `target/release/libcosmic_ui_gtk.so`.
- `./tools/try.sh --content <app>` also loads `examples/content-gtk*.css` to let blur show through text views.
- `flatpak run --env=COSMIC_UI_GTK_DEBUG=1 <app-id>` enables logging inside Flatpaks.
- `tests/support/sample.py <3|4|adw>` opens a small sample window for GTK 3, GTK 4, or libadwaita.

## Architecture

- `src/lib.rs`: GIO module entry point, single-process claim, session lifecycle, and stylesheet composition.
- `src/cosmic.rs`: RON reader for COSMIC theme/toolkit config (`CosmicTheme.Mode`, `Dark`/`Light`, `CosmicTk`) and palette extraction.
- `src/platform/`: low-level FFI (`ffi.rs`), GLib/GTK symbols (`gtk.rs`), Wayland `ext_background_effect_manager_v1` protocol (`wayland.rs`), and per-window blur lifecycle (`blur.rs`).
- `src/toolkit/`: runtime `dlopen(RTLD_NOLOAD)`/`dlsym` bindings for GTK 3 (`gtk3.rs`), GTK 4 (`gtk4.rs`), popover arrow removal, toolbar icon sizing, and sidebar titlebar detection.
- `src/watch.rs`: `inotify` directory watcher integrated into the GLib main loop.
- `src/style/`: stylesheet assembler (`mod.rs`), computed theme variables (`values.rs`), and 158+ structural/visual tests (`tests.rs`).
- `css/`: modular CSS files split into `css/common/`, `css/gtk3/`, and `css/gtk4/`, using `${name}` placeholders resolved from `src/style/values.rs`.

## Limits

- **Self-painting engines**: Gecko (`libxul.so` — Firefox, Thunderbird) and Chromium/Electron paint their own backgrounds; `libxul.so` processes are intentionally left untouched.
- **Separate surfaces**: popovers, menus, tooltips, and `picture` widgets stay opaque by design.
- **XWayland / X11**: XWayland windows in a Wayland session receive colours and widget styling, without blur; pure X11 sessions are left untouched.
- **User `gtk.css`**: only `gtk.css` files containing `/* GENERATED BY COSMIC */` are followed for palette definitions.

## Acknowledgments

`cosmic-ui-gtk` began as a fork of
**[libcosmic-gtk-appearance](https://github.com/marcelogomes90/libcosmic-gtk-appearance)**
by **Marcelo Gomes (`marcelogomes90`)**. Huge thanks to the original project for
the foundational GIO module architecture, zero-dependency `dlopen`/`dlsym` FFI
approach, Wayland blur integration (`ext_background_effect_manager_v1`), and
initial COSMIC theme reader that made this project possible.

## License

`LGPL-3.0-or-later`. See [LICENSE](LICENSE).
