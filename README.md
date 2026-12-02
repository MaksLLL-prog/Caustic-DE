 <div align="center">

# <img width="560" alt="Caustic DE" src="https://github.com/user-attachments/assets/3fc0dfdf-a050-4b41-8517-0a647a28f26f" />

### A desktop that feels right.

**Fast. Convenient. Beautiful.**

A native Wayland desktop environment for Arch Linux, built with Rust.

<br>

![Version](https://img.shields.io/badge/version-0.2.7-9B78F5?style=flat-square)
![Status](https://img.shields.io/badge/status-early%20alpha-D97706?style=flat-square)
![Wayland](https://img.shields.io/badge/display-Wayland-38BDF8?style=flat-square)
![Platform](https://img.shields.io/badge/platform-Arch%20Linux-1793D1?style=flat-square)
[![License](https://img.shields.io/badge/license-GPL--3.0-4b9b80?style=flat-square)](LICENSE)

<br>

[Website](https://caustic-website-omega.vercel.app/) ·
[Devlog](https://caustic-website-omega.vercel.app/en/devlog) ·
[Roadmap](https://caustic-website-omega.vercel.app/en/roadmap) ·
[Documentation](https://caustic-website-omega.vercel.app/en/documentation) ·
[Issues](https://github.com/MaksLLL-prog/Caustic-DE/issues)

</div>

<br>

<p align="center">
  <img width="100%" alt="Caustic DE desktop" src="https://github.com/user-attachments/assets/9d61dcb3-b728-49fd-8c2f-6c3915ac4c16" />
</p>

---

## Overview

**Caustic DE** is an independent desktop environment for Linux, designed around one idea: the desktop should feel like a single, coherent experience.

Built specifically for Arch Linux, Caustic brings together its own Wayland compositor, desktop shell, graphical settings application, and system utilities — developed as one Rust workspace.

It does not rely on an existing desktop environment. Instead, it builds its own approach to window management, rendering, and everyday desktop interaction.

### Design principles

| Principle | What it means |
|:--|:--|
| **01 — Fast** | Efficient native components and hardware-accelerated rendering. |
| **02 — Convenient** | Clear controls, accessible settings, and a unified workspace. |
| **03 — Beautiful** | Consistent geometry, restrained effects, and smooth visual interactions. |

## Desktop experience

Caustic is built around a shared visual language and a desktop shell designed to keep everyday interactions simple.

### Workspace

- **Top panel** — application launcher, workspace navigation, clock, and system indicators.
- **Control Center** — audio controls, appearance settings, screen lock, Wi-Fi, battery status, and shortcuts.
- **Bottom dock** — quick access to applications and system utilities.
- **Workspaces** — clickable and scrollable workspace indicators.
- **Window decorations** — custom titlebars, rounded corners, focus highlights, and window controls.

<p align="center">
  <img width="100%" alt="Caustic DE workspace" src="https://github.com/user-attachments/assets/4c7b986d-718a-4c77-9400-3e8239ba3cc1" />
</p>

### Appearance

The interface uses restrained geometry, depth, and configurable visual effects.

- Dark and light themes.
- Custom accent colors.
- Adjustable window and screen corner rounding.
- PNG, JPEG, and WebP wallpapers.
- Animated GLSL caustic shaders.
- Translucent surfaces, background blur, and specular highlights.

<p align="center">
  <img width="100%" alt="Caustic DE appearance" src="https://github.com/user-attachments/assets/3acdb7b3-6036-4f5d-8360-d47c1a6eff21" />
</p>

### Application discovery

Caustic discovers applications through the system `PATH`, including terminals, file managers, editors, system monitors, and launchers.

Applications are discovered by role. Terminal-based utilities can be opened in a detected terminal emulator. The `@settings` role prioritizes `caustic-settings` and falls back to a text configuration editor.

---

## Core features

### Wayland compositor

`caustic-comp` is Caustic's compositor, written in Rust and powered by [Smithay](https://github.com/Smithay/smithay).

It manages display backends, window composition, workspaces, input, and graphical effects.

| Display & hardware | Development & testing |
|:--|:--|
| Native Wayland, without XWayland | Nested `winit` backend |
| Direct DRM/KMS output | Windowed mode |
| Multi-monitor support | Run inside an existing graphical session |
| HiDPI and fractional scaling | Live configuration reload |
| VRR / Adaptive Sync | Fullscreen mode by default |
| 120 Hz / 144 Hz configurations | |

### GPU rendering

Caustic uses OpenGL and custom GLSL shaders for its graphical pipeline.

- Animated caustic shaders.
- Configurable background blur.
- Dual-Kawase blur for the lock screen.
- Specular highlights.
- Rounded surfaces and subtle borders.

### Screen capture

Screen capture is integrated into the compositor and controlled through `causticctl`.

- Screenshot capture through `wlr-screencopy`.
- PipeWire-based screen streaming.

### Session lock

Caustic implements a native Wayland session lock using `ext-session-lock-v1`.

- Dedicated lock screen.
- PAM authentication.
- Dual-Kawase background blur.

### Keyboard & mouse

| Shortcut | Action |
|:--|:--|
| `Super + Q` | Close focused window |
| `Super + 1–5` | Switch workspace |
| `Super + ← / →` | Previous / next workspace |
| `Super + Enter` | Open detected terminal |
| `Super + Tab` | Cycle through windows |
| Titlebar drag | Move window |
| `Super` / `Alt` + left drag | Move window |
| `Super` / `Alt` + right drag | Resize window |

---

## Customization

Configure Caustic through its graphical settings application, `caustic-settings`, or by editing the configuration file directly:

```text
~/.config/caustic/caustic.toml
```

### Settings

| Section | Controls |
|:--|:--|
| **Appearance** | Theme, accent color, and interface geometry |
| **Wallpaper** | Custom image backgrounds |
| **Shell** | Panel and dock configuration |

Before saving changes, `caustic-settings` automatically creates a `.bak` backup of the configuration file.

### Configuration reference

| Option | Description |
|:--|:--|
| `theme_mode` | Dark or light appearance |
| `accent_color` | Interface accent color |
| `corner_radius` | Window and UI corner radius |
| `screen_corner_radius` | Screen corner rounding; default `14`, `0` disables |
| `wallpaper` | PNG, JPEG, or WebP wallpaper path |
| `bar_height` | Top panel height |
| `dock_height` | Bottom dock height |
| `border_width` | Window border thickness |
| `active_border` | Focused window border color |
| `inactive_border` | Unfocused window border color |
| `caustic_intensity` | Animated shader intensity |

> **Live reload:** Theme, accent color, corner radius, wallpaper, and compositor appearance changes are applied dynamically. Panel and dock dimensions require restarting `caustic-shell`.

---

## Architecture

Caustic is organized as a modular Rust workspace. Its components communicate through Unix Domain Sockets.

| Component | Responsibility |
|:--|:--|
| `caustic-comp` | Wayland compositor, display backends, window management, workspaces, and rendering |
| `caustic-shell` | Top panel, workspace indicators, dock, Control Center, and system indicators |
| `caustic-settings` | Graphical settings for appearance, wallpaper, and shell |
| `causticctl` | Command-line control utility and screen capture controls |

<details>
<summary><strong>Technology stack</strong></summary>

<br>

| Technology | Purpose |
|:--|:--|
| [Rust](https://www.rust-lang.org/) | Core development language |
| [Wayland](https://wayland.freedesktop.org/) | Native display protocol |
| [Smithay](https://github.com/Smithay/smithay) | Wayland compositor infrastructure |
| [DRM/KMS](https://docs.kernel.org/gpu/drm-kms.html) | Hardware display output |
| [winit](https://github.com/rust-windowing/winit) | Nested compositor backend |
| [OpenGL / GLSL](https://www.khronos.org/opengl/) | GPU rendering and visual effects |
| [PipeWire](https://pipewire.org/) | Screen capture streaming |
| [PAM](https://github.com/linux-pam/linux-pam) | Session authentication |
| [TOML](https://toml.io/) | Configuration format |
| Unix Domain Sockets | Inter-component communication |

</details>

---

## Getting started

Caustic currently targets **Arch Linux**.

### 1. Install dependencies

```bash
sudo pacman -S --needed \
  git rust pkgconf clang \
  wayland libinput mesa libxkbcommon \
  pipewire dbus seatd pam
```

Enable `seatd` and add your user to the `seat` group:

```bash
sudo systemctl enable --now seatd
sudo usermod -aG seat "$USER"
```

Log out and log back in for the group membership change to take effect.

### 2. Clone and build

```bash
git clone https://github.com/MaksLLL-prog/Caustic-DE.git
cd Caustic-DE

cargo build --workspace
```

This builds the four workspace components:

- `caustic-comp`
- `caustic-shell`
- `caustic-settings`
- `causticctl`

### 3. Run

The nested `winit` backend lets you test Caustic inside your current graphical session.

**Fullscreen mode (default):**

```bash
cargo run -p caustic-comp -- --backend winit
```

**Windowed mode:**

```bash
CAUSTIC_WINDOWED=1 cargo run -p caustic-comp -- --backend winit
```

### 4. Install the Arch package

```bash
cd packaging
makepkg -si
```

---

## Development status

<p>
  <img src="https://img.shields.io/badge/Release-v0.2.7-9B78F5?style=flat-square" alt="v0.2.7">
  <img src="https://img.shields.io/badge/Stage-Early%20Alpha-D97706?style=flat-square" alt="Early Alpha">
</p>

Caustic DE is an experimental project under active development. It is **not yet ready for daily-driver use**. Some functionality remains incomplete, and bugs or unexpected behavior are to be expected.

Current development is focused on improving the reliability and consistency of the existing desktop experience.

Follow the project:

- **[Devlog](https://caustic-website-omega.vercel.app/en/devlog)** — development updates and technical notes.
- **[Roadmap](https://caustic-website-omega.vercel.app/en/roadmap)** — completed milestones and upcoming work.
- **[Documentation](https://caustic-website-omega.vercel.app/en/documentation)** — setup, shortcuts, configuration, and troubleshooting.

For bug reports and feature requests, visit [GitHub Issues](https://github.com/MaksLLL-prog/Caustic-DE/issues).

---

## Contributing

Contributions, testing reports, and feedback are welcome.

You can help by:

- Reporting bugs, especially window management and input issues.
- Testing Caustic across different GPUs, monitors, and refresh rates.
- Suggesting improvements to the desktop experience.
- Contributing code and documentation.

When reporting a bug, include relevant logs, steps to reproduce the issue, and screenshots when possible.

---

## License

Caustic DE is licensed under the **GNU General Public License v3.0**.

See [LICENSE](LICENSE) for details.

---

<div align="center">

<img width="100" alt="Caustic DE logo" src="https://github.com/user-attachments/assets/3fc0dfdf-a050-4b41-8517-0a647a28f26f" />

**Caustic DE**

*Fast. Convenient. Beautiful.*

A different approach to the Linux desktop.

<br>

[Website](https://caustic-website-omega.vercel.app/) ·
[GitHub](https://github.com/MaksLLL-prog/Caustic-DE) ·
[Issues](https://github.com/MaksLLL-prog/Caustic-DE/issues)

<br>

<sub>Built with</sub>

<p>
  <a href="https://www.rust-lang.org/"><img src="https://cdn.simpleicons.org/rust/DEA584" width="26" alt="Rust"></a>
  &nbsp;&nbsp;
  <a href="https://wayland.freedesktop.org/"><img src="https://cdn.simpleicons.org/wayland/FFBC00" width="26" alt="Wayland"></a>
  &nbsp;&nbsp;
  <a href="https://archlinux.org/"><img src="https://cdn.simpleicons.org/archlinux/1793D1" width="26" alt="Arch Linux"></a>
  &nbsp;&nbsp;
  <a href="https://www.opengl.org/"><img src="https://cdn.simpleicons.org/opengl/5586A4" width="26" alt="OpenGL"></a>
</p>

</div>