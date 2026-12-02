<div align="center">

<img width="640" alt="Caustic-DE Logo" src="https://github.com/user-attachments/assets/3fc0dfdf-a050-4b41-8517-0a647a28f26f" />

#

### A desktop that feels right.

**Fast. Convenient. Beautiful.**

A native Wayland desktop environment for Arch Linux, built in Rust.

<p>
  <img src="https://img.shields.io/badge/Version-0.2.7-9B78F5?style=flat-square" alt="Version">
  <img src="https://img.shields.io/badge/Status-Early%20Alpha-D97706?style=flat-square" alt="Status">
  <img src="https://img.shields.io/badge/Wayland-Native-38BDF8?style=flat-square" alt="Wayland">
  <img src="https://img.shields.io/badge/Arch%20Linux-Target-1793D1?style=flat-square" alt="Arch Linux">
  <a href="LICENSE"><img src="https://img.shields.io/badge/License-GPL--3.0-4b9b80?style=flat-square" alt="License"></a>
</p>

<p>
  <a href="https://caustic-website-omega.vercel.app/"><strong>Website</strong></a> ·
  <a href="https://caustic-website-omega.vercel.app/en/devlog">Devlog</a> ·
  <a href="https://caustic-website-omega.vercel.app/en/roadmap">Roadmap</a> ·
  <a href="https://caustic-website-omega.vercel.app/en/documentation">Documentation</a> ·
  <a href="https://github.com/MaksLLL-prog/Caustic-DE/issues">Issues</a>
</p>

<br>

<img width="1920" height="1080" alt="Screenshot From 2026-12-02 18-50-39" src="https://github.com/user-attachments/assets/9d61dcb3-b728-49fd-8c2f-6c3915ac4c16" />

</div>

---

## About

Caustic DE is an independent desktop environment for Linux, built around a straightforward idea:

**The desktop should feel like one coherent environment — not a collection of unrelated tools.**

Built specifically for Arch Linux, Caustic combines a custom Wayland compositor, desktop shell, graphical settings application, and command-line utilities into one Rust workspace.

Instead of relying on an existing desktop shell or compositor, Caustic develops its own display, window composition, and desktop interaction layers.

The project focuses on three principles:

| | Principle | Approach |
|:--:|:--|:--|
| <img src="https://cdn.simpleicons.org/speedtest/9B78F5" width="24" alt="Speed"> | **Fast** | Efficient native components and hardware-accelerated rendering. |
| <img src="https://cdn.simpleicons.org/target/9B78F5" width="24" alt="Convenience"> | **Convenient** | Clear controls, accessible settings, and a unified workspace. |
| <img src="https://cdn.simpleicons.org/figma/9B78F5" width="24" alt="Design"> | **Beautiful** | Consistent geometry, thoughtful visual effects, and smooth transitions. |

## The Desktop Experience

Caustic brings its desktop elements together through a shared visual system, `caustic-ui`.

### Workspace

- **Top panel** — Caustic launcher, workspace navigation, clock, and system indicators.
- **Control Center** — quick access to audio controls, appearance, screen lock, Wi-Fi, battery status, and settings.
- **Bottom dock** — pinned applications and system utilities.
- **Workspaces** — switch between workspaces using clickable or scrollable indicators.
- **Window decorations** — custom titlebars, rounded corners, focus highlights, and window controls.

<br>

# <img width="1920" height="1080" alt="Screenshot From 2026-12-02 18-50-53" src="https://github.com/user-attachments/assets/4c7b986d-718a-4c77-9400-3e8239ba3cc1" />


### Appearance

The interface is designed around restrained geometry, depth, and consistent styling.

- Dark and light themes.
- Configurable accent colors.
- Adjustable window and screen corner rounding.
- Custom image wallpapers: PNG, JPEG, and WebP.
- Animated GLSL caustic shaders.
- Translucent surfaces, background blur, and specular highlights.
- 
<br>

# <img width="1920" height="1080" alt="Screenshot From 2026-12-02 18-52-21" src="https://github.com/user-attachments/assets/3acdb7b3-6036-4f5d-8360-d47c1a6eff21" />

### Application Discovery

Caustic searches the system `PATH` for common Linux applications, including terminals, file managers, editors, system monitors, and launchers.

Applications are discovered by role. Terminal-based utilities can be launched inside a detected terminal emulator. The `@settings` role prioritizes `caustic-settings` and falls back to a text configuration editor.

---

## Features

### Native Wayland Compositor

`caustic-comp` is Caustic's own compositor, written in Rust and powered by [Smithay](https://github.com/Smithay/smithay).

It manages the display backend, window composition, workspaces, input, and graphical effects.

| Display & Hardware | Development & Testing |
|:--|:--|
| Native Wayland operation without XWayland | Nested `winit` backend |
| Direct DRM/KMS output | Windowed mode with `CAUSTIC_WINDOWED=1` |
| Multi-monitor support | Run inside an existing graphical session |
| HiDPI and fractional scaling | Live configuration reload |
| VRR / Adaptive Sync | Native fullscreen mode by default |
| 120 Hz / 144 Hz configurations | |

### GPU Rendering & Effects

Caustic uses OpenGL and custom GLSL shaders for its graphical pipeline.

- Animated caustic shaders.
- Configurable background blur.
- Dual-Kawase blur for the lock screen.
- Specular highlights.
- Rounded surfaces and subtle borders.

### Screen Capture

Screen capture functionality is integrated into the compositor and controlled through `causticctl`.

- `wlr-screencopy` screenshot capture.
- PipeWire-based screen streaming.

### Session Lock

Caustic implements a native Wayland session lock using `ext-session-lock-v1`.

- Dedicated lock screen.
- PAM authentication.
- Dual-Kawase background blur.

### Keyboard & Mouse Shortcuts

| Shortcut | Action |
|:--|:--|
| `Super + Q` | Close focused window |
| `Super + 1..5` | Switch to workspace 1–5 |
| `Super + Left / Right` | Switch workspace |
| `Super + Enter` | Open detected terminal |
| `Super + Tab` | Cycle through open windows |
| Titlebar drag | Move window |
| `Super` or `Alt` + Left Drag | Move window |
| `Super` or `Alt` + Right Drag | Resize window |

---

## Customization

Caustic can be configured manually or through its graphical settings application, `caustic-settings`.

The configuration file is located at:

```text
~/.config/caustic/caustic.toml
```

The settings application provides three main sections:

- **Appearance** — theme, accent color, and geometry.
- **Wallpaper** — custom image backgrounds.
- **Shell** — panel and dock configuration.

Before saving changes, `caustic-settings` automatically creates a `.bak` backup of the configuration file.

### Configuration Reference

| Setting | Description |
|:--|:--|
| `theme_mode` | Dark or light appearance |
| `accent_color` | Interface accent color |
| `corner_radius` | Window and UI corner radius |
| `screen_corner_radius` | Screen corner rounding; default `14`, `0` disables |
| `wallpaper` | Path to a PNG, JPEG, or WebP wallpaper |
| `bar_height` | Top panel height |
| `dock_height` | Bottom dock height |
| `border_width` | Window border thickness |
| `active_border` | Focused window border color |
| `inactive_border` | Unfocused window border color |
| `caustic_intensity` | Animated caustic shader intensity |

> **Live reload:** Theme, accent color, corner radius, wallpaper, and compositor appearance changes are applied dynamically when the configuration changes. Panel and dock dimensions require restarting `caustic-shell`.

---

## Architecture

Caustic is organized as a modular Rust workspace. Its components communicate through Unix Domain Sockets.

| Component | Responsibility |
|:--|:--|
| `caustic-comp` | Wayland compositor, display backends, window management, workspaces, and rendering |
| `caustic-shell` | Top panel, workspace indicators, dock, Control Center, and system indicators |
| `caustic-settings` | Graphical settings application for appearance, wallpaper, and shell |
| `causticctl` | Command-line control utility and screen capture controls |

<details>
<summary><strong>Technology Stack</strong></summary>

<br>

| Technology | Role |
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

## Installation

Caustic currently targets **Arch Linux**.

### 1. Dependencies

Install the required packages:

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

### 2. Clone & Build

```bash
git clone https://github.com/MaksLLL-prog/Caustic-DE.git
cd Caustic-DE

cargo build --workspace
```

This builds all four workspace components:

- `caustic-comp`
- `caustic-shell`
- `caustic-settings`
- `causticctl`

### 3. Run

The nested `winit` backend allows you to test Caustic inside your current graphical session.

**Fullscreen mode (default):**

```bash
cargo run -p caustic-comp -- --backend winit
```

**Windowed mode:**

```bash
CAUSTIC_WINDOWED=1 cargo run -p caustic-comp -- --backend winit
```

### 4. Install the Arch Package

```bash
cd packaging
makepkg -si
```

---

## Development

<blockquote>
<strong>Early Alpha · v0.2.7</strong>

Caustic DE is an experimental project under active development. It is not yet ready for daily-driver use. Some functionality remains incomplete, and bugs or unexpected behavior are to be expected.

The project is currently focused on improving the reliability and consistency of its existing desktop experience.
</blockquote>

Follow the project's development through the official website:

<p align="center">
  <a href="https://caustic-website-omega.vercel.app/">
    <img src="https://img.shields.io/badge/Explore-Caustic%20Website-9B78F5?style=for-the-badge" alt="Caustic Website">
  </a>
</p>

- **[Devlog](https://caustic-website-omega.vercel.app/en/devlog)** — development updates and technical notes.
- **[Roadmap](https://caustic-website-omega.vercel.app/en/roadmap)** — completed milestones and upcoming work.
- **[Documentation](https://caustic-website-omega.vercel.app/en/documentation)** — setup, shortcuts, configuration, and troubleshooting.

For bug reports and feature requests, use [GitHub Issues](https://github.com/MaksLLL-prog/Caustic-DE/issues).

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

**Caustic DE**

*Fast. Convenient. Beautiful.*

<sub>A different approach to the Linux desktop.</sub>

<br>

<a href="https://caustic-website-omega.vercel.app/">Website</a> ·
<a href="https://github.com/MaksLLL-prog/Caustic-DE">GitHub</a> ·
<a href="https://github.com/MaksLLL-prog/Caustic-DE/issues">Issues</a>


<sub><strong>Built with</strong></sub>

<p>
  <a href="https://www.rust-lang.org/"><img src="https://cdn.simpleicons.org/rust/DEA584" width="32" height="32" alt="Rust"></a>
  &nbsp;&nbsp;&nbsp;
  <a href="https://wayland.freedesktop.org/"><img src="https://cdn.simpleicons.org/wayland/FFBC00" width="32" height="32" alt="Wayland"></a>
  &nbsp;&nbsp;&nbsp;
  <a href="https://archlinux.org/"><img src="https://cdn.simpleicons.org/archlinux/1793D1" width="32" height="32" alt="Arch Linux"></a>
  &nbsp;&nbsp;&nbsp;
  <a href="https://www.opengl.org/"><img src="https://cdn.simpleicons.org/opengl/5586A4" width="32" height="32" alt="OpenGL"></a>
</p>

</div>