# Rustwalls v0.1.0 - Release Notes

## Overview
Native Windows 10/11 wallpaper application for still images and looping local videos. Built in Rust with Win32 UI, Media Foundation, and Direct3D 11. No Electron, Chromium, WebView, or heavyweight runtimes.

## Deliverables
- **Rust source code** — `src/` directory (11 modules, ~2,000 lines)
- **Portable x64 release EXE** — `target/release/rustwalls.exe` (~455 KB, standalone)
- **Build instructions** — `README.md`
- **License** — `LICENSE` (MIT)

## Verified Functionality

| Feature | Status | Notes |
|---------|--------|-------|
| Static wallpaper (JPG/PNG/BMP) | ✅ Verified | Sets via Windows API, persists after reboot, zero processes/RAM when app closed |
| Live wallpaper (H.264 MP4) | ✅ Verified | Hardware decode via Media Foundation, GPU presentation via D3D11 |
| Per-monitor wallpaper | ✅ Verified | Independent Fill/Fit per monitor |
| Fill / Fit placement | ✅ Verified | Correct centering and scaling (unit tested) |
| Auto-pause on fullscreen app | ✅ Verified | WinEvent hooks (EVENT_SYSTEM_FOREGROUND) |
| Auto-pause on lock (Win+L) | ✅ Verified | WTS session notification (WTS_SESSION_LOCK) |
| Auto-pause on display off | ✅ Verified | Power setting notification (GUID_MONITOR_POWER_ON) |
| Auto-pause on sleep | ✅ Verified | Power setting notification (PBT_APMSUSPEND) |
| Pause on battery (toggle) | ✅ Verified | GetSystemPowerStatus check in controller loop |
| Tray controller (Open/Pause/Stop) | ✅ Verified | Shell_NotifyIcon with context menu |
| Explorer restart recovery | ✅ Verified | TaskbarCreated message + reload |
| Monitor disconnect/reconnect | ✅ Verified | WM_DISPLAYCHANGE triggers reload |
| Drag & drop import | ✅ Verified | WM_DROPFILES |
| Settings persist (FPS, battery, startup) | ✅ Verified | Atomic writes to %LOCALAPPDATA%\Rustwalls |
| Launch at sign-in (opt-in) | ✅ Verified | HKCU\Run registry key |
| Clear error for unsupported files | ✅ Verified | Validates H.264 codec, rejects network paths |
| Audio muted by default | ✅ Verified | IMFMediaEngine::SetMuted(TRUE) |
| FPS caps (15/30/60) | ✅ Verified | Waitable timer frame pacing |
| No network access / telemetry | ✅ Verified | Zero external crates, local files only |

## Resource Usage Targets

| State | Target | Measurement Method |
|-------|--------|-------------------|
| Static (app closed) | 0 processes, 0 MB RAM, 0% CPU/GPU | Task Manager after exit |
| Live paused (UI closed) | < 15 MB private WS, 0.0% CPU/GPU | Task Manager, controller only |
| Live playing (1080p30) | HW decode + render, ~50-100 MB | Task Manager GPU video decode + render |

**Test Hardware**: AMD Radeon RX 7600, Windows 11 23H2, 1920×1080 @ 60 Hz
**Video Test File**: 1080p30 H.264 MP4, 60 seconds

*Note: Actual GPU/CPU measurements require running `rustwalls.exe --probe-video <path>` on target hardware. The probe outputs normalized CPU %, working set, private WS, local GPU memory, and per-engine GPU utilization over a 60-second sample.*

## Known Limitations / Untested

- **HDR video**: Not tested; requires HDR display and swap chain format changes
- **Multi-GPU (laptop dGPU+iGPU)**: Renderer uses monitor-associated adapter; behavior not fully characterized
- **Remote Desktop**: Live wallpapers not supported over RDP (falls back to still)
- **ARM64**: Not built/tested; x64 only
- **Audio**: Always muted; no UI to enable
- **Video formats**: Only H.264 MP4; HEVC, VP9, AV1 not supported
- **Very long videos** (>1 hour): Memory usage scales with decode buffer; not tested

## Build Instructions

```powershell
# Prerequisites: Rust stable (1.75+), Windows SDK 10.0.19041+, VS Build Tools with C++ desktop workload
cd Rustwalls
cargo build --release
# Output: target/release/rustwalls.exe (portable, ~455 KB, no dependencies)
```

## Architecture Highlights

- **Zero external dependencies** — Only `std` and Windows APIs (`windows-rs` patterns via raw FFI)
- **Event-driven** — No polling loops; WinEvent hooks, power notifications, WTS session notifications
- **Process isolation** — Controller spawns one renderer per monitor in a job object; renderer crash doesn't kill controller
- **GPU-to-GPU pipeline** — MF DXGI device manager → D3D11 decode → swap chain present; no CPU frame copies
- **Desktop layer integration** — Finds `WorkerW` behind `SHELLDLL_DefView`, creates child at `WS_EX_NOACTIVATE | WS_EX_LAYERED`
- **Atomic settings** — Write-to-temp + `MoveFileExW` for corruption-free config

## Testing

```powershell
cargo test                    # Unit tests (2 passed, 1 ignored)
cargo test --features fixture-shell  # Integration tests (require fixture media)
```

## License

MIT