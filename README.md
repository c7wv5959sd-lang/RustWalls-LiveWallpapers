# Rustwalls

A native Windows 10/11 wallpaper application. Set still images or looping local videos as your desktop wallpaper. Fast to open, simple to use, and cheap to run while gaming.

<img width="900" height="900" alt="Industrial Gear R Logo" src="https://github.com/user-attachments/assets/f221c488-2eef-44ff-bcd1-c6f8df6375eb" />

## Features

| Feature | Description |
|---------|-------------|
| **Still wallpapers** | JPEG, PNG, BMP — set through Windows API, persists after reboot, zero processes/RAM when app closed |
| **Live wallpapers** | Local H.264 MP4 with hardware video decoding (Media Foundation) and GPU presentation (Direct3D 11) |
| **Per-monitor** | Different wallpaper per monitor, independent Fill or Fit placement |
| **Auto-pause** | Pauses when fullscreen app covers wallpaper, session locks, display turns off, or system sleeps |
| **Battery aware** | Optional pause-on-battery toggle |
| **Low resources** | Static: 0 processes, 0 RAM. Paused: <15 MB, 0% CPU/GPU. Playing: HW decode, 15/30/60 FPS caps |
| **Native Win32 UI** | No Electron, Chromium, WebView, or heavyweight runtimes — ~455 KB executable |
| **Tray controller** | Open, Pause/Resume, Stop and Exit (restores still wallpaper) |
| **Drag & drop** | Drop images or videos onto the window to import |
| **Launch at sign-in** | Opt-in via Settings menu |
| **No network/telemetry** | All files and settings stored locally in `%LOCALAPPDATA%\Rustwalls` |

## Quick Start

### Download (Recommended)
Download the latest `rustwalls.exe` from [Releases](../../releases) — portable, no install required.

### Build from Source
```powershell
# Prerequisites: Rust stable (1.75+), Windows SDK 10.0.19041+, VS Build Tools with "Desktop development with C++"
git clone https://github.com/yourname/rustwalls
cd rustwalls
cargo build --release
# Output: target/release/rustwalls.exe (~455 KB, portable)
```

## Usage

1. **Run `rustwalls.exe`** — compact picker window opens with wallpaper grid, **Add** button, **Settings** button
2. **Add wallpapers** — click **Add** or drag JPG/PNG/BMP/MP4 files onto the window
3. **Apply** — select a thumbnail, choose monitor and **Fill** (crop) or **Fit** (letterbox), click **Set Wallpaper**
4. **Live wallpaper active** — tray icon appears with:
   - **Open** — show picker window
   - **Pause / Resume** — toggle manual pause
   - **Stop and Exit** — restore still wallpaper and terminate controller

### Settings (⚙ button)
- **15 / 30 / 60 FPS** — frame rate cap for live playback (default: 30)
- **Pause on battery** — auto-pause live wallpapers when unplugged
- **Launch at sign-in** — start controller automatically (only when live wallpapers configured)

### Per-Monitor Setup
Repeat for each monitor: select wallpaper → choose monitor → choose Fill/Fit → click **Set Wallpaper**

## Architecture

```
rustwalls.exe
├── Picker UI (default, no args)
│   ├── Win32 window with owner-drawn thumbnail grid
│   ├── Drag & drop (WM_DROPFILES)
│   ├── Settings in %LOCALAPPDATA%\Rustwalls
│   └── Exits after setting wallpaper
├── Controller (--controller)
│   ├── Single instance, event-driven (no polling)
│   ├── WinEvent hooks: fullscreen, lock, display off, sleep
│   ├── Power notifications: battery, display on/off
│   ├── Spawns one renderer per monitor in job object
│   └── Tray icon with context menu
└── Renderer (--render <hwnd> <path> <fit|fill> <fps>)
    ├── Media Foundation source reader → H.264 hardware decode
    ├── D3D11 device + swap chain on desktop WorkerW layer
    ├── GPU-to-GPU frame presentation (no CPU copies)
    └── Loops seamlessly, muted by default
```

### Desktop Layer Integration
Finds Explorer's `WorkerW` window behind `SHELLDLL_DefView` and creates a child at `WS_EX_NOACTIVATE | WS_EX_LAYERED` (or `WS_EX_TRANSPARENT` on layered desktops). Places wallpaper behind desktop icons while leaving icons, right-click menus, and taskbar fully functional. Recovers from Explorer restarts, sleep, display changes, and monitor disconnects.

## Resource Usage Targets

| State | CPU | GPU | RAM (Private WS) | Processes |
|-------|-----|-----|------------------|-----------|
| Static (app closed) | 0% | 0% | 0 MB | 0 |
| Live paused (UI closed) | 0.0% | 0.0% | < 15 MB | 1 (controller) |
| Live playing (1080p30) | Low | HW decode + render | ~50-100 MB | 1 controller + N renderers |

*Measure on your hardware: `rustwalls.exe --probe-video <path>`*

## Supported Formats

| Type | Formats | Notes |
|------|---------|-------|
| Still | JPEG, PNG, BMP | Set via Windows API, persists after reboot |
| Video | H.264 MP4 only | HEVC, VP9, AV1 not supported; audio always muted |

## Verification Checklist

- [ ] Static wallpaper persists after app exit and reboot
- [ ] Live wallpaper plays with hardware decode (check Task Manager → GPU → Video Decode)
- [ ] Fullscreen game pauses live wallpaper on covered monitor(s)
- [ ] Lock screen (Win+L) pauses live wallpaper
- [ ] Display off (timeout/lid) pauses live wallpaper
- [ ] Explorer restart (Task Manager → Restart) recovers wallpaper
- [ ] Sleep/wake recovers wallpaper
- [ ] Monitor disconnect/reconnect recovers wallpaper
- [ ] Dual monitor: independent wallpapers, independent pause
- [ ] Tray menu: Open, Pause/Resume, Stop and Exit work
- [ ] Settings persist: FPS cap, pause on battery, launch at sign-in
- [ ] Drag & drop imports files
- [ ] Unsupported files show clear error
- [ ] No network connections (verify with Resource Monitor)
- [ ] Release EXE runs on clean Windows without extra installs

## Known Limitations

- **HDR video**: Not tested; requires HDR display and swap chain format changes
- **Multi-GPU (laptop dGPU+iGPU)**: Renderer uses monitor-associated adapter; behavior not fully characterized
- **Remote Desktop**: Live wallpapers not supported over RDP (falls back to still)
- **ARM64**: Not built/tested; x64 only
- **Audio**: Always muted; no UI to enable
- **Video formats**: Only H.264 MP4; HEVC, VP9, AV1 not supported
- **Very long videos** (>1 hour): Memory scales with decode buffer; not tested

## Project Structure

```
├── src/
│   ├── main.rs              # Entry point, command routing
│   ├── win.rs               # Win32 FFI, COM helpers, DPI awareness
│   ├── ui.rs                # Picker window, thumbnail grid, settings menu
│   ├── desktop.rs           # Desktop layer integration (WorkerW), covered detection
│   ├── media.rs             # Media Foundation + D3D11 hardware decode/present
│   ├── picture.rs           # GDI+ still images, monitor enumeration, wallpaper apply
│   ├── files.rs             # Atomic settings/storage in %LOCALAPPDATA%\Rustwalls
│   ├── controller.rs        # Background controller, WinEvent hooks, tray
│   ├── display_fallback.rs  # Fallback for systems without Desktop Wallpaper COM
│   ├── probe.rs             # Resource measurement (CPU, GPU engines, VRAM)
│   └── tests.rs             # Unit tests (placement math, path validation)
├── build.rs                 # Build script, Windows resource compilation (icon)
├── resources.rc             # Windows resource with application icon
├── Cargo.toml               # Package config (LTO, strip, panic=abort)
└── windows.manifest         # App manifest (DPI awareness, common controls)
```

## Building

```powershell
# Standard release build (optimized, LTO, stripped)
cargo build --release

# Run tests
cargo test                    # Unit tests
cargo test --features fixture-shell  # Integration tests (require fixture media)
```

### Release Profile (Cargo.toml)
```toml
[profile.release]
opt-level = "s"      # Optimize for size
lto = true           # Link-time optimization
codegen-units = 1    # Better optimization
strip = true         # Strip symbols
panic = "abort"      # Smaller, no unwinding
```

Output: `target/release/rustwalls.exe` (~455 KB, statically linked, no external dependencies)

## License

MIT — see [LICENSE](LICENSE) for details.

## Acknowledgments

Inspired by [Lively Wallpaper](https://github.com/lively-community/lively). Built with raw Win32 FFI, Media Foundation, Direct3D 11, and GDI+ — no external crates beyond `std`.
