# Game Power Booster

[![Release](https://img.shields.io/github/v/release/ExLimeX/game-power-booster?style=flat-square&color=2ea44f)](https://github.com/ExLimeX/game-power-booster/releases)
[![License: MIT](https://img.shields.io/badge/License-MIT-blue.svg?style=flat-square)](LICENSE)
[![Platform](https://img.shields.io/badge/Platform-Windows%20(x64%20%2F%20x86)-0078d4.svg?style=flat-square)](https://microsoft.com)
[![Rust](https://img.shields.io/badge/Language-Rust%202021-f74c00.svg?style=flat-square)](https://www.rust-lang.org/)
[![CPU Overhead](https://img.shields.io/badge/CPU%20Overhead-0.000%25-brightgreen.svg?style=flat-square)](https://github.com/ExLimeX/game-power-booster)
[![RAM Usage](https://img.shields.io/badge/RAM-~2.5%20MB-brightgreen.svg?style=flat-square)](https://github.com/ExLimeX/game-power-booster)

**Game Power Booster** is an ultra-lightweight, zero-overhead Windows utility written in pure Rust and native Win32 API. It automatically elevates Windows power plans to **High Performance** or **Ultimate Performance** when games launch, and immediately restores your power-saving or balanced plan when you exit.

Unlike heavy Electron, .NET, or Chromium-based gaming overlays that consume hundreds of megabytes of RAM and background CPU cycles, Game Power Booster compiles to a single **~530 KB executable** with **0.000% idle CPU usage** and **~2.5 MB working set memory**.

<p align="center">
  <img src="assets/screenshot.png" alt="Game Power Booster UI" width="480">
</p>

---

## English

### Key Features

- **Zero-Latency Event-Driven Detection**: Uses native Windows `SetWinEventHook` (`EVENT_SYSTEM_FOREGROUND`) to detect game switches in 0 milliseconds without aggressive polling loops.
- **Triple-Engine Detection Pipeline**:
  - **Steam Auto-Detection**: Scans all Steam library drives via `libraryfolders.vdf` and app manifests. Any Steam game is recognized automatically out of the box.
  - **Windows Game Bar & Registry Catalog**: Integrates with `HKCU\System\GameConfigStore` to recognize Microsoft Store and Xbox app games.
  - **DirectX / Vulkan Fullscreen Detector**: Identifies exclusive or borderless 3D full-screen titles.
  - **Custom Game & Exclusion Lists**: Easily add any `.exe` or exclude background software (e.g. Wallpaper Engine).
- **Native Win32 Power Switching**: Calls Windows `PowrProf.dll` (`PowerSetActiveScheme`) directly in-process with zero cmd/console window flashes.
- **One-Click Ultimate Performance Unlock**: Built-in button to instantly unhide the Windows Ultimate Performance power scheme.
- **Multi-Language Support (i18n)**:
  - Supports 6 languages: **Ukrainian**, **English**, **German**, **Spanish**, **French**, **Polish**.
  - Automatically matches Windows UI language on first launch.
  - Live language switcher in the interface without needing a restart.
- **Windows Autostart**: Built-in toggle to launch silently in the background on Windows startup.
- **System Tray Integration**:
  - Color-coded live status icon (Green = Standby, Yellow = Gaming Active).
  - Tray context menu with forced mode overrides (Power Saver, Balanced, High Performance, Auto).
  - Background minimization with memory working set trimming.
- **Self-Regulating Low Priority**: Runs in `IDLE_PRIORITY_CLASS` so it never contends with games for CPU time.

### Installation & Download

1. Download the latest release from the [GitHub Releases](https://github.com/ExLimeX/game-power-booster/releases) page:
   - **64-bit (x64)**: `game-power-booster-<version>-windows-x64.zip` or standalone `game-power-booster.exe`
   - **32-bit (x86)**: `game-power-booster-<version>-windows-x86.zip` or standalone `game-power-booster-x86.exe`
2. Extract the archive to any directory of your choice.
3. Launch the executable.

### Configuration

Settings are saved in JSON format under:
```
%APPDATA%\GamePowerBooster\config.json
```

---

## Українська (Ukrainian)

### Основні можливості

- **Миттєве подієве виявлення (0 мс)**: Використовує нативний Win32 `SetWinEventHook` для перехоплення фокусу вікон без навантаження на процесор.
- **Потрійний механізм детекції ігор**:
  - **Автоматичне виявлення ігор Steam**: Сканує всі бібліотеки Steam на всіх дисках через `libraryfolders.vdf`. Ігри розпізнаються без ручного додавання.
  - **Каталог Windows Game Bar**: Зчитує `HKCU\System\GameConfigStore` для підтримки ігор Xbox та Microsoft Store.
  - **Детектор повноекранних 3D/DirectX**: Визначає повноекранні та безрамкові 3D-ігри.
  - **Списки ігор та виключень**: Можливість додавати власні ігри та ігнорувати фоновий софт (наприклад, Wallpaper Engine).
- **Нативне керування живленням**: Працює напряму через `PowrProf.dll` (`PowerSetActiveScheme`) без відкриття чорних вікон консолі `powercfg`.
- **Розблокування Ultimate Performance в один клік**: Кнопка для розблокування прихованої схеми живлення максимальної продуктивності Windows.
- **Багатомовність (i18n)**:
  - 6 мов інтерфейсу: **Українська**, **English**, **Deutsch**, **Español**, **Français**, **Polski**.
  - Автоматичне визначення мови системи при першому запуску.
  - Миттєве перемикання мови через меню у верхній панелі без перезапуску програми.
- **Автозавантаження**: Зручна галочка для автозапуску разом із Windows у згорнутому стані.
- **Системний трей**:
  - Кольорова індикація статусу (Зелений = Очікування, Жовтий = Гра активна).
  - Контекстне меню з примусовими режимами (Економія, Збалансований, Максимальна продуктивність, Авто).
  - Згортання у трей зі скиданням робочого набору пам'яті до 2.5 МБ.
- **Автоматичний низький пріоритет**: Програма самостійно переводить себе в `IDLE_PRIORITY_CLASS`, щоб не відбирати жодного такту CPU в ігор.

### Завантаження та встановлення

1. Завантажте останній реліз зі сторінки [GitHub Releases](https://github.com/ExLimeX/game-power-booster/releases):
   - **64-бітна версія (x64)**: `game-power-booster-<version>-windows-x64.zip` або автономний `game-power-booster.exe`
   - **32-бітна версія (x86)**: `game-power-booster-<version>-windows-x86.zip` або автономний `game-power-booster-x86.exe`
2. Розархівуйте в будь-яку зручну папку.
3. Запустіть файл програми.

---

## Building from Source

### Prerequisites
- [Rust toolchain](https://www.rust-lang.org/tools/install) (stable, 2021 edition)
- Windows 10 or Windows 11 (x64)

### Compile
```powershell
# Clone repository
git clone https://github.com/ExLimeX/game-power-booster.git
cd game-power-booster

# Build optimized release binary
cargo build --release
```

The compiled standalone executable will be located at:
```
target/release/game-power-booster.exe
```

---

## License

This project is licensed under the [MIT License](LICENSE) - see the LICENSE file for details.
