````markdown
# desktop-stack

Fastfetch-friendly detector for a Linux desktop stack.

It prints a compact line like:

```text
Hyprland · Noctalia Shell (Quickshell) · swaync · swww · hypridle/hyprlock
````

or:

```text
Hyprland · Waybar · swaync · hyprpaper
```

The tool is intended for use inside Fastfetch custom command modules.

## Features

* Detects compositor/session:

  * Hyprland
  * Sway
  * Niri
  * River
  * Wayfire
  * Labwc
  * KDE Plasma
  * GNOME Shell
* Detects desktop shell/bar:

  * Quickshell
  * Noctalia Shell
  * end-4 / Illogical Impulse
  * Caelestia Shell
  * DankMaterialShell
  * Waybar
  * HyprPanel
  * AGS
  * Astal
  * Eww
  * Yambar
  * Ironbar
  * Polybar
* Detects common services:

  * swaync, mako, dunst, fnott
  * swww, hyprpaper, swaybg, mpvpaper, wpaperd
  * hypridle, hyprlock, swayidle, swaylock, gtklock

## Why

Fastfetch already shows the terminal shell, such as:

```text
zsh
fish
bash
```

But it does not necessarily describe the graphical desktop shell, for example:

```text
Hyprland + Waybar
Hyprland + Noctalia Shell
Hyprland + end-4 / Illogical Impulse
```

This tool fills that gap.

## Performance

The detector is designed to be fast:

* no `ps`
* no `pgrep`
* no `grep`
* no `hyprctl`
* no recursive config scanning
* reads `/proc` directly
* uses a small cache by default

Default cache TTL is `15` seconds.

## Build

```bash
cargo build --release
```

Install:

```bash
install -Dm755 target/release/desktop-stack ~/.local/bin/desktop-stack
```

## Usage

Default compact output:

```bash
desktop-stack
```

Full output:

```bash
desktop-stack --full
```

Debug output:

```bash
desktop-stack --debug
```

Disable cache:

```bash
desktop-stack --no-cache
```

Clear cache:

```bash
desktop-stack --clear-cache
```

## Fastfetch config

Add this to `~/.config/fastfetch/config.jsonc`:

```jsonc
{
  "type": "command",
  "key": "Desktop Stack",
  "text": "~/.local/bin/desktop-stack",
  "format": "{result}"
}
```

Recommended version with explicit cache TTL:

```jsonc
{
  "type": "command",
  "key": "Desktop Stack",
  "text": "DESKTOP_STACK_CACHE_TTL=30 ~/.local/bin/desktop-stack",
  "format": "{result}"
}
```

## Environment variables

### `DESKTOP_STACK_CACHE_TTL`

Cache lifetime in seconds.

```bash
DESKTOP_STACK_CACHE_TTL=60 desktop-stack
```

Use `0` to disable cache:

```bash
DESKTOP_STACK_CACHE_TTL=0 desktop-stack
```

### `DESKTOP_STACK_SEPARATOR`

Custom separator between parts.

```bash
DESKTOP_STACK_SEPARATOR=" | " desktop-stack
```

Example output:

```text
Hyprland | Waybar | swaync | swww
```

### `DESKTOP_STACK_OVERRIDE`

Force custom output.

```bash
DESKTOP_STACK_OVERRIDE="Hyprland · MyShell" desktop-stack
```

## Benchmark

Example with `hyperfine`:

```bash
hyperfine \
  'desktop-stack --no-cache' \
  'desktop-stack'
```

The cached version should usually be almost instant. The uncached version should still be fast because it reads `/proc` directly instead of spawning multiple external commands.

## Notes

The detector only reports currently running components.

Launchers like `rofi`, `wofi`, `fuzzel`, or `walker` are often not shown because they usually run only while the launcher window is open.

For best results, run it from the same user session as Fastfetch.

```
```
