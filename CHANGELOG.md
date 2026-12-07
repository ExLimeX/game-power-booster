# Changelog

All notable changes to **Game Power Booster** will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.0.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

---

## [1.1.0] - 2026-12-07

### Fixed
- **Win32 Re-Entrancy & Memory Safety**: Wrapped `AppState` in `RefCell` and dropped borrows before modal calls (`TrackPopupMenu`, `GetOpenFileNameW`, `DestroyWindow`), eliminating potential Rust aliasing UB and use-after-free on tray exit.
- **Game Detector State & Background Fallback**: Fixed standby transitions when a background game exits without switching foreground windows, enabled periodic fallback process scanning, and added instant cache invalidation on config/UI changes.
- **32-bit FFI Compatibility**: Added `#[cfg(target_pointer_width = "32")]` / `"64"` bindings for `SetWindowLongW` / `SetWindowLongPtrW` so both x86 and x64 MSVC/GNU builds link cleanly.
- **ComboBox & Ultimate Performance Unlocker**: Filtered `WM_COMMAND` notifications by `CBN_SELCHANGE`, parsed the newly created scheme GUID from `powercfg -duplicatescheme`, and properly refreshed both power plan dropdowns.
- **Base Plan Restoration on Exit**: Exiting either via `[X]` or the system tray now consistently restores the user's configured base power plan when active.
- **Safety & Hygiene**: Replaced `static mut` with `AtomicPtr`, removed `LoadLibraryA`/`transmute` in favor of direct static linking to `powrprof`/`user32`/`shell32`, guarded `Guid::from_str_guid` against non-ASCII UTF-8 slices, prevented `GetOpenFileNameW` from locking browsed directories (`OFN_NOCHANGEDIR`), and filtered generic folder names (`bin`, `x64`, etc.) in `WindowsGameStore`.

### Added
- **Complete Localization**: Localized power scheme fallback names and detection reasons across all 6 languages.
- **UX & Resource Cleanup**: Added `Tab` keyboard navigation (`IsDialogMessageW`), tray icon restoration after `explorer.exe` restart (`TaskbarCreated`), log listbox trimming (max 300 entries), `DestroyIcon` cleanup, and unit tests across core modules.
- **Dual-Toolchain Build & CI/CD**: Upgraded `build.rs` for both MSVC (`rc.exe`) and GNU (`windres`) across x64 and x86 targets; added GitHub Actions CI & automated dual-architecture release workflows.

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
