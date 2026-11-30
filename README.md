<div align="center">
  <img width="680" alt="Caustic-DE Logo" src="https://github.com/user-attachments/assets/3fc0dfdf-a050-4b41-8517-0a647a28f26f" />

# 
**A desktop that feels right.**  
<sub>Fast. Convenient. Beautiful.</sub>

<p>
  A native Wayland desktop environment for Arch Linux, built from the ground up in Rust.
</p>

<p>
  <a href="https://github.com/MaksLLL-prog/Caustic-DE">
    <img src="https://img.shields.io/badge/Project-Caustic--DE-273449?style=flat-square" alt="Project">
  </a>
  <img src="https://img.shields.io/badge/Version-0.2.7-647bdb?style=flat-square" alt="Version">
  <img src="https://img.shields.io/badge/Status-Early%20Alpha-orange?style=flat-square" alt="Status">
  <img src="https://img.shields.io/badge/Wayland-Native-4b9b80?style=flat-square" alt="Wayland">
  <a href="LICENSE">
    <img src="https://img.shields.io/badge/License-GPL--3.0-blue?style=flat-square" alt="License">
  </a>
</p>

<p>
  <a href="#the-desktop-experience">Experience</a> &nbsp;·&nbsp;
  <a href="#built-in-features">Features</a> &nbsp;·&nbsp;
  <a href="#customization">Customization</a> &nbsp;·&nbsp;
  <a href="#under-the-hood">Architecture</a> &nbsp;·&nbsp;
  <a href="#installation">Installation</a> &nbsp;·&nbsp;
  <a href="#development">Roadmap</a>
</p>

<br>

<img src="https://github.com/user-attachments/assets/9aacd21a-7c05-438d-a470-7f2c14d62e07" width="100%" alt="Caustic-DE Desktop">

</div>

---

## What is Caustic?

**Caustic-DE is a desktop environment built around a simple idea: the desktop should work with you, not get in your way.**

Designed for Arch Linux and built in Rust, Caustic brings together a custom Wayland compositor, a dedicated desktop shell, and its own command-line utilities. These components are developed as parts of one environment, with a shared approach to interaction, appearance, and system integration.

Caustic runs directly on Wayland without XWayland and provides its own display management and composition infrastructure.

The goal is to create a desktop that feels cohesive from the moment you start using it: applications are easy to access, workspaces help keep activities organized, and visual elements follow a consistent design language.

<table>
  <tr>
    <td width="33.3%" valign="top">
      <strong>Fast</strong><br>
      <sub>Efficient Rust components, hardware-accelerated rendering, and a focus on responsive interactions.</sub>
    </td>
    <td width="33.3%" valign="top">
      <strong>Convenient</strong><br>
      <sub>A straightforward desktop layout, accessible controls, and a unified workspace experience.</sub>
    </td>
    <td width="33.3%" valign="top">
      <strong>Beautiful</strong><br>
      <sub>Carefully balanced geometry, translucent surfaces, subtle lighting, and smooth transitions.</sub>
    </td>
  </tr>
</table>

---

## The Desktop Experience

Caustic is designed as one connected desktop experience. The panel, dock, workspaces, and visual effects are intended to feel like parts of the same system rather than separate applications.

### A Workspace That Stays Out of Your Way

The desktop layout combines a compact top panel with a dedicated bottom dock.

- **Top panel** — workspace navigation, clock, system indicators, and session controls.
- **Bottom dock** — convenient access to applications and system utilities.
- **Workspaces** — separate activities and keep open work organized.

The emphasis is on keeping frequently used controls within reach without taking attention away from the applications themselves.

### One Consistent Visual Language

Caustic's appearance is built around depth, geometry, and restraint. Instead of relying on excessive decoration, it uses a consistent set of visual elements throughout the desktop.

- Dark and light appearance modes.
- Configurable accent colors.
- Rounded interface elements and translucent surfaces.
- Background blur and subtle lighting effects.
- Smooth visual transitions.

The result is intended to feel cohesive, readable, and visually balanced.

### Your Linux Applications

A desktop environment should work with the tools you already use.

Caustic's role-based application discovery searches your system's `PATH` for common utilities, including terminals, file managers, text editors, system monitors, and application launchers.

When a terminal-based utility is launched, Caustic can open it inside a detected terminal emulator.

---

## Built-in Features

### Native Wayland Compositor

At the heart of Caustic is **`caustic-comp`**, a custom Wayland compositor written in Rust.

Rather than placing a desktop shell on top of an existing compositor, Caustic develops its own display and composition stack. This gives the project direct control over window composition, display management, and desktop-level effects.

| Display & Hardware | Development & Testing |
|:--|:--|
| Native Wayland operation without XWayland | Nested `winit` backend |
| DRM/KMS hardware display backend | Testing inside an existing graphical session |
| Multi-monitor support | Run in a separate window without switching TTYs |
| HiDPI and fractional scaling | |
| VRR / Adaptive Sync | |
| High-refresh-rate configurations, including 120 Hz and 144 Hz | |

### GPU-Accelerated Visual Effects

Caustic uses custom GLSL shaders to create its graphical effects.

Current capabilities include:

- Background blur with configurable intensity.
- Dual-Kawase blur for the lock screen.
- Specular highlights.
- Smooth graphical transitions.

These effects are part of the desktop's visual pipeline and help maintain a consistent appearance across the interface.

### Screen Capture

Screen capture is integrated into the compositor rather than being treated as an unrelated desktop utility.

- `wlr-screencopy` for screenshot capture.
- PipeWire-based screen capture streaming.
- Screenshot and stream controls through `causticctl`.

### Native Screen Lock

Caustic implements a Wayland session lock using `ext-session-lock-v1`.

- Dedicated lock screen.
- PAM-based password authentication.
- Configurable PAM authentication service.
- Dual-Kawase background blur.

---

## Customization

Caustic provides configuration options for both the desktop shell and compositor, allowing you to adjust the appearance and dimensions of the environment.

The main configuration file is located at:

```text
~/.config/caustic/caustic.toml
```

### `[appearance]` — Theme & Geometry

| Setting | Description |
|:--|:--|
| `theme_mode` | Dark or light theme |
| `accent_color` | Interface accent color |
| `corner_radius` | Interface corner radius |

### `[shell]` — Desktop Layout

| Setting | Description |
|:--|:--|
| `bar_height` | Top panel height |
| `dock_height` | Bottom dock height |

### Compositor — Window Appearance

| Setting | Description |
|:--|:--|
| `border_width` | Window border thickness |
| `active_border` | Focused window border color |
| `inactive_border` | Unfocused window border color |
| `caustic_intensity` | Intensity of the Caustic visual effect |

> [!TIP]
> **Live customization:** Theme and accent color changes are applied dynamically. Changes to panel and dock dimensions take effect after restarting `caustic-shell`.

---

## Under the Hood

Caustic is organized into three primary workspace components. Each has a dedicated responsibility, allowing the compositor, desktop interface, and system controls to evolve independently.

| Component | Responsibility |
|:--|:--|
| `caustic-comp` | Wayland compositor, display management, and rendering |
| `caustic-shell` | Desktop interface, panel, dock, and system indicators |
| `causticctl` | Command-line control and desktop utilities |

The components communicate over Unix Domain Sockets.

<details>
<summary><strong>Technology Stack</strong></summary>
<br>

| Technology | Purpose |
|:--|:--|
| [Rust](https://www.rust-lang.org/) | Core development language |
| [Wayland](https://wayland.freedesktop.org/) | Display protocol |
| [DRM/KMS](https://docs.kernel.org/gpu/drm-kms.html) | Hardware display management |
| [winit](https://github.com/rust-windowing/winit) | Nested compositor backend |
| [GLSL](https://www.khronos.org/opengl/) | Custom graphical effects |
| [PipeWire](https://pipewire.org/) | Screen capture streaming |
| [PAM](https://github.com/linux-pam/linux-pam) | Authentication |
| [TOML](https://toml.io/) | Configuration |
| Unix Domain Sockets | Inter-component communication |

</details>

---

## Installation

Caustic-DE currently targets **Arch Linux**.

### 1. Install Dependencies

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

> [!NOTE]
> Log out and log back in for the group membership change to take effect.

### 2. Clone and Build

Clone the repository and build the complete workspace:

```bash
git clone https://github.com/MaksLLL-prog/Caustic-DE.git
cd Caustic-DE
cargo build --workspace
```

The workspace builds all three components:

- `caustic-comp`
- `caustic-shell`
- `causticctl`

### 3. Run or Install

**Run in development mode**

The nested `winit` backend starts the compositor in a separate window inside your current graphical session. This is useful for development and testing without replacing your active desktop.

```bash
cargo run -p caustic-comp -- --backend winit
```

**Build and install the Arch package**

```bash
cd packaging
makepkg -si
```

---

## Development

> [!WARNING]
> **Early Alpha — Active Development (`v0.2.7`)**
>
> Caustic-DE is an experimental project and is not production-ready. Some functionality is still incomplete, and bugs or unexpected behavior are to be expected. The current focus is improving the reliability of the existing desktop experience before expanding its feature set.

### Roadmap

Current development priorities include:

- [ ] Window closing, dragging, and focus management.
- [ ] Complete mouse and pointer interactions.
- [ ] Interactive workspace switching.
- [ ] Improved multi-monitor behavior.
- [ ] Rendering stability and performance.
- [ ] Interface consistency and visual refinement.
- [ ] Graphical Settings application.
- [ ] Wallpaper customization.

### Active Issues

Development tasks and planned improvements are tracked through GitHub Issues.

| Issue | Description |
|:--|:--|
| [#1 — Window & Input Management](https://github.com/MaksLLL-prog/Caustic-DE/issues/1) | Window interactions, pointer handling, and workspace switching |
| [#2 — UI/UX Overhaul](https://github.com/MaksLLL-prog/Caustic-DE/issues/2) | Interface refinement, workspace indicator, wallpaper picker, and Settings |

See [all open issues](https://github.com/MaksLLL-prog/Caustic-DE/issues) for the latest development tasks.

---

## Contributing

Caustic-DE is an open-source project, and contributions from the community are welcome.

You can help the project move forward by:

- Reporting bugs through [GitHub Issues](https://github.com/MaksLLL-prog/Caustic-DE/issues/new).
- Testing Caustic on different hardware and monitor configurations.
- Suggesting improvements to the desktop experience.
- Contributing code and documentation.
- Reviewing existing [development tasks](https://github.com/MaksLLL-prog/Caustic-DE/issues).

Whether you are testing the compositor, improving the interface, or helping with documentation, your feedback is valuable.

---

## License

Caustic-DE is distributed under the **GNU General Public License v3.0**.

See [LICENSE](LICENSE) for details.

---

<div align="center">

**Caustic-DE**  
*Fast. Convenient. Beautiful.*  
<sub>A different approach to the Linux desktop.</sub>

<p>
  <a href="https://github.com/MaksLLL-prog/Caustic-DE">Repository</a> &nbsp;·&nbsp;
  <a href="https://github.com/MaksLLL-prog/Caustic-DE/issues">Issues</a> &nbsp;·&nbsp;
  <a href="https://github.com/MaksLLL-prog/Caustic-DE/issues/new">Report a bug</a>
</p>

<br>

<sub><strong>Built with</strong></sub>

<p>
  <a href="https://www.rust-lang.org/" title="Rust">
    <img src="https://cdn.simpleicons.org/rust/DEA584" width="38" height="38" alt="Rust">
  </a>
  &nbsp;&nbsp;&nbsp;&nbsp;
  <a href="https://wayland.freedesktop.org/" title="Wayland">
    <img src="https://cdn.simpleicons.org/wayland/FFBC00" width="38" height="38" alt="Wayland">
  </a>
  &nbsp;&nbsp;&nbsp;&nbsp;
  <a href="https://archlinux.org/" title="Arch Linux">
    <img src="https://cdn.simpleicons.org/archlinux/1793D1" width="38" height="38" alt="Arch Linux">
  </a>
  &nbsp;&nbsp;&nbsp;&nbsp;
  <a href="https://www.opengl.org/" title="OpenGL">
    <img src="https://cdn.simpleicons.org/opengl/5586A4" width="38" height="38" alt="OpenGL">
  </a>
</p>

</div>
