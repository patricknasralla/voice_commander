# Push-to-talk Key via the GlobalShortcuts portal, not evdev

On Linux/Wayland, the Push-to-talk Key is read through the xdg-desktop-portal GlobalShortcuts interface (KDE delivers both press and release), not by reading `/dev/input/event*` directly. Reading evdev would be simpler and desktop-agnostic, but requires the user to join the `input` group, which grants every process they run permanent access to every keystroke — a system-wide keylogger permission, unacceptable for a tool whose whole point is privacy.

## Consequences

- Key release depends on the portal implementation; KDE supports it, others are unverified.
- KDE owns the stored binding: the key captured by `voiceinput --setup` is passed as the preferred trigger, but later rebinding may require KDE's shortcut settings.
- The key is consumed by KDE and never reaches the focused app.
- Key listening sits behind a Key Listener adapter, so evdev (or a Windows low-level hook) can be added later without touching the rest of the pipeline.
