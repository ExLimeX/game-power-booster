# Changelog

All notable changes to **Game Power Booster** will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.0.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

---

## [1.0.0] - 2026-10-28

### Added
- **Instant Event-Driven Game Detection**: Integrated Win32 `SetWinEventHook` listening to `EVENT_SYSTEM_FOREGROUND` for zero-latency power scheme switching.
- **Triple-Engine Detection Pipeline**:
  - Steam Library VDF & appmanifest parser for automatic detection of all installed Steam games.
  - Windows Gaming Registry & Game Bar catalog scan.
  - Fullscreen Exclusive / Borderless 3D viewport detection via Win32 desktop geometry analysis.
- **Power Management via Native Win32 API**: Direct bindings to `PowrProf.dll` (`PowerSetActiveScheme`, `PowerGetActiveScheme`, `PowerEnumerate`).
- **One-Click Ultimate Performance Unlocker**: Directly enables Windows hidden `e9a42b02-d5df-448d-aa00-03f14749eb61` scheme without needing administrative command prompt.
- **System Tray Integration**:
  - Live color-coded status tray icons (Green for idle/standby, Yellow for active gaming).
  - Context menu with one-click forced overrides: Auto-switching, Power Saver, Balanced, High Performance.
  - Close-to-tray and minimize-to-tray support.
- **Windows Autostart Support**: Built-in registry toggle (`HKCU\Software\Microsoft\Windows\CurrentVersion\Run`) with working directory preservation.
- **Multi-Language Architecture (i18n)**:
  - 6 supported languages: Ukrainian (Українська), English, German (Deutsch), Spanish (Español), French (Français), Polish (Polski).
  - Automatic system UI language detection on first start (`GetUserDefaultUILanguage`).
  - Dynamic on-the-fly language switching in the UI dropdown without process restart.
- **Self-Adjusting Low Priority & Working Set Optimization**: Automatically configures `IDLE_PRIORITY_CLASS` and trims working set memory via `SetProcessWorkingSetSize`.
- **Zero-CPU Idle Architecture**: Standard Win32 GDI message loop consuming 0.000% CPU when idle and ~2.5 MB RAM.
