<div align="center">

# Caustic-DE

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

**Caustic-DE** is a custom Linux desktop environment designed to bring performance, usability, and visual design together in one cohesive experience.

Built entirely in Rust, Caustic combines its own Wayland compositor, desktop shell, and system utilities. It runs natively on Wayland without XWayland, keeping the graphical environment focused on modern Linux technologies.

> **Your desktop should feel natural to use.** Applications should be easy to reach, workspaces should be easy to navigate, and the interface should provide everything you need without competing for your attention.

<table>
  <tr>
    <td width="33.3%" valign="top">
      <strong>Fast</strong><br>
      <sub>Responsive interactions, efficient architecture, and hardware-accelerated graphics.</sub>
    </td>
    <td width="33.3%" valign="top">
      <strong>Convenient</strong><br>
      <sub>Straightforward navigation, accessible controls, and a unified workspace.</sub>
    </td>
    <td width="33.3%" valign="top">
      <strong>Beautiful</strong><br>
      <sub>Consistent visual design, translucent surfaces, subtle lighting, and smooth animations.</sub>
    </td>
  </tr>
</table>

---

## The Desktop Experience

Caustic is built as a unified environment rather than a collection of unrelated interface components.

### A Clean Workspace

The desktop pairs a minimal top panel with a dedicated bottom dock:

- **Top panel** — workspace navigation, clock, system indicators, and session controls
- **Bottom dock** — quick access to applications and system utilities
- **Workspaces** — clean separation of activities to keep the desktop uncluttered

### A Consistent Visual Language

The interface is shaped around depth, geometry, and restraint — making the desktop feel connected and visually balanced without overwhelming it with effects:

- Dark and light appearance modes with configurable accent colors
- Rounded interface elements and translucent surfaces
- Background blur, subtle highlights, and lighting effects
- Smooth visual transitions

### Your Existing Linux Applications

Caustic integrates seamlessly with tools already installed on your system. Its role-based discovery scans `PATH` for common utilities — terminals, file managers, text editors, system monitors, and application launchers — and automatically launches terminal-based utilities inside a detected terminal emulator.

---

## Built-in Features

### Native Wayland Compositor

At the core of Caustic is `caustic-comp`, a custom Wayland compositor written in Rust. Rather than relying on an external compositor, Caustic provides its own display and composition stack.

| Display & Hardware | Development Backend |
|:--|:--|
| Native Wayland without XWayland | Nested `winit` backend |
| DRM/KMS hardware display backend | Test inside an existing graphical session |
| Multi-monitor, HiDPI & fractional scaling | Run in a window without switching TTYs |
| VRR / Adaptive Sync & high refresh rates (120 Hz / 144 Hz) | |

### GPU-Accelerated Effects

Custom GLSL shaders power Caustic's visual pipeline:

- Background blur with configurable intensity
- Dual-Kawase blur for the lock screen
- Specular highlights and smooth graphical transitions

### Screen Capture & Session Lock

- **Screen Capture** — built-in `wlr-screencopy` screenshots and PipeWire screen streaming, controlled via `causticctl`
- **Screen Lock** — native Wayland session lock (`ext-session-lock-v1`) featuring PAM authentication, configurable auth service, and Dual-Kawase background blur

---

## Customization

Caustic exposes appearance and layout controls for both the desktop shell and compositor in:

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

### Window Appearance — Compositor Controls

| Setting | Description |
|:--|:--|
| `border_width` | Window border thickness |
| `active_border` | Focused window border color |
| `inactive_border` | Unfocused window border color |
| `caustic_intensity` | Intensity of the Caustic visual effect |

> [!TIP]
> **Live customization:** Theme and accent color changes apply dynamically, while panel and dock dimensions take effect after restarting `caustic-shell`.

---

## Under the Hood

Caustic is organized into three primary workspace components communicating over Unix Domain Sockets:

| Component | Responsibility |
|:--|:--|
| `caustic-comp` | Wayland compositor, display management, and rendering |
| `caustic-shell` | Desktop interface, panel, dock, and system indicators |
| `causticctl` | Command-line control and desktop utilities |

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

### 1. Install Dependencies & Enable `seatd`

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
> Log out and log back in for the `seat` group membership to take effect.

### 2. Build from Source

```bash
git clone https://github.com/MaksLLL-prog/Caustic-DE.git
cd Caustic-DE
cargo build --workspace
```

The workspace builds `caustic-comp`, `caustic-shell`, and `causticctl`.

### 3. Run or Install

**Run in development mode** (nested `winit` window inside your current session):

```bash
cargo run -p caustic-comp -- --backend winit
```

**Install on Arch Linux** via `makepkg`:

```bash
cd packaging
makepkg -si
```

---

## Development

> [!WARNING]
> **Early Alpha — Active Development (`v0.2.7`)**  
> Caustic-DE is an experimental project and is not yet production-ready. Expect incomplete features and occasional bugs while the core desktop experience is stabilized.

### Roadmap

- [ ] Window closing, dragging, and focus management
- [ ] Complete mouse and pointer interactions
- [ ] Interactive workspace switching
- [ ] Improved multi-monitor behavior
- [ ] Rendering stability and performance
- [ ] Interface consistency and visual refinement
- [ ] Graphical Settings application
- [ ] Wallpaper customization

### Active Issues

| Issue | Description |
|:--|:--|
| [#1 — Window & Input Management](https://github.com/MaksLLL-prog/Caustic-DE/issues/1) | Window interactions, pointer handling, and workspace switching |
| [#2 — UI/UX Overhaul](https://github.com/MaksLLL-prog/Caustic-DE/issues/2) | Interface refinement, workspace indicator, wallpaper picker, and Settings |

Browse [all open issues](https://github.com/MaksLLL-prog/Caustic-DE/issues) for the latest development tasks.

---

## Contributing

Testing, feedback, and contributions are always welcome. You can help by:

- Reporting bugs via [GitHub Issues](https://github.com/MaksLLL-prog/Caustic-DE/issues/new)
- Testing on different hardware and multi-monitor setups
- Suggesting improvements or contributing code and documentation
- Reviewing existing [development tasks](https://github.com/MaksLLL-prog/Caustic-DE/issues)

---

## License

Caustic-DE is distributed under the **GNU General Public License v3.0**. See [LICENSE](LICENSE) for details.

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
