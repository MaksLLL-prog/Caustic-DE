# Caustic-DE

### A different perspective on the Linux desktop.

**Fast. Convenient. Beautiful.**

Caustic-DE is a modern desktop environment for Linux, built from the ground up in Rust and powered by a custom Wayland compositor.

We believe a desktop should be more than a collection of windows, panels, and applications. It should feel like a natural extension of the way you work — responsive, effortless, and thoughtfully designed.

That's what we're building with Caustic.

No unnecessary complexity. No visual clutter. Just a desktop that brings performance, usability, and aesthetics together.

![Caustic-DE Desktop](https://github.com/user-attachments/assets/9aacd21a-7c05-438d-a470-7f2c14d62e07)

---

## The idea behind Caustic

A great desktop environment doesn't demand your attention. It gives you the freedom to focus on what matters.

Every interaction should feel intentional. Every element should have a purpose. Every animation should feel natural.

Caustic is built around three principles.

### Speed, without compromise.

A desktop should never feel like an obstacle between you and your work.

Built in Rust, Caustic focuses on efficient resource usage, responsive interactions, and hardware-accelerated rendering. Its architecture is designed to keep the compositor and desktop shell lightweight and independent.

The goal isn't simply to make things faster. It's to make the entire experience feel effortless.

### Convenience, by design.

Technology should simplify everyday life, not make it more complicated.

Caustic brings essential desktop functionality into one cohesive environment. Workspaces, application access, system information, and session controls are always within reach.

The interface stays out of your way while keeping everything important close at hand.

### Beauty, in every detail.

We believe performance and visual quality should never be mutually exclusive.

Caustic embraces a refined visual language built around depth, translucency, subtle lighting, carefully balanced geometry, and fluid motion.

Custom GLSL shaders bring the interface to life through GPU-accelerated blur, specular highlights, and other visual effects.

Not decoration for the sake of decoration — but a visual experience where every detail belongs.

---

## A desktop with its own identity

Caustic isn't just a compositor with a panel attached to it. It's an attempt to create a unified desktop experience where every component feels like part of the same system.

### The Desktop Shell

<text>One interface. Everything within reach.</text>

The custom shell provides a carefully arranged workspace with a minimal top panel and a floating bottom dock.

The top panel brings together workspace navigation, time, connectivity, audio, battery information, and session controls without overwhelming the screen.

The dock provides quick access to everyday applications and system utilities, keeping the desktop clean while making essential tools immediately accessible.

### Workspaces

<text>A cleaner way to organize your digital space.</text>

Workspaces provide a way to separate applications and activities without losing context.

Integrated directly into the desktop panel, they are designed to make switching between different tasks feel natural.

### Application Discovery

<text>Your Linux applications, seamlessly integrated.</text>

Caustic discovers available applications and utilities directly from the system environment.

Its role-based launcher identifies common application categories, including terminals, file managers, editors, and system monitors.

Rather than forcing users into a predefined software ecosystem, Caustic works with the tools they already know.

---

## Built from the ground up

Caustic is developed in Rust with a modular architecture designed specifically for a native Linux desktop.

At its core are two main components:

**caustic-comp**

The heart of the environment. A custom Wayland compositor responsible for display integration, desktop composition, and graphical effects.

**caustic-shell**

The visual layer of Caustic. It provides the desktop panel, workspace switcher, application dock, and other user-facing functionality.

The two components communicate through a lightweight IPC system based on Unix Domain Sockets.

The graphics stack uses custom GLSL shaders, while TOML configuration provides a straightforward way to customize desktop behavior.

Caustic supports nested development through `winit` and a hardware-oriented backend based on `udev` and DRM/KMS.

---

## Where we are now

<badge color="warning">Early Alpha · v0.2.7</badge>

Caustic is still young. And there is a lot left to build.

The current version represents the foundation of the desktop environment: its compositor, shell, visual identity, and core infrastructure.

But a working foundation is only the beginning of a reliable desktop experience.

Right now, development is focused on making Caustic more stable, predictable, and complete. Window management, input handling, workspace interactions, rendering, and other parts of the environment still require testing, debugging, and continuous refinement.

Expect bugs. Expect unfinished features. Expect things to change.

This is an early development build, not a finished desktop environment.

We prefer to be transparent about that. Building something worthwhile takes time, iteration, and a lot of fixing along the way.

---

## What's next?

The journey towards a complete desktop environment is ongoing.

Some of the areas we're working towards include:

- More complete window and input management.
- Reliable window interactions and focus handling.
- Improved workspace navigation.
- Better multi-monitor support.
- Refined compositor and rendering performance.
- Custom wallpaper management.
- A dedicated graphical Settings application.
- Further visual refinements and desktop customization.

The priority is not adding features just to make a longer feature list. It's making the existing experience genuinely good.

---

## Join the journey

Caustic-DE is an evolving open-source project, and every stage of its development matters.

Testing, feedback, bug reports, and contributions help shape what Caustic will eventually become.

If you're interested in a different approach to the Linux desktop, you're welcome to follow the project, explore the code, and be part of its development.

---

## License

Caustic-DE is released under the **GNU General Public License v3.0**.

See [LICENSE](LICENSE) for details.

---

<p align="center">

  <h2>Caustic-DE</h2>

  **Fast. Convenient. Beautiful.**

  <sub>Built with Rust. Designed for Linux. Made to feel different.</sub>

</p>
