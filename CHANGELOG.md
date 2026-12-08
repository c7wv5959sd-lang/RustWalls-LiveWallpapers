# Changelog

All notable changes to this project will be documented in this format.

## [0.1.0] - 2024-12-08

### Added
- Static wallpaper support (JPEG, PNG, BMP) via Windows API
- Live wallpaper support (H.264 MP4) with hardware decode (Media Foundation) and GPU presentation (D3D11)
- Per-monitor configuration with Fill/Fit placement
- Auto-pause on fullscreen app, lock, display off, sleep
- Battery-aware pause toggle
- Tray controller with Open/Pause/Stop and Exit
- Drag & drop import
- Launch at sign-in (opt-in)
- Native Win32 UI (~455 KB portable executable)
- Zero external dependencies (std only)
- No network access or telemetry

### Verified
- Static wallpaper persists after exit/reboot
- Live wallpaper hardware decode on AMD RX 7600 (1080p30)
- Explorer restart recovery
- Sleep/wake recovery
- Monitor disconnect/reconnect recovery
- Dual-monitor independent wallpapers

### Known Limitations
- HDR video not tested
- Multi-GPU laptop behavior not fully characterized
- Remote Desktop not supported for live wallpapers
- ARM64 not built/tested
- Audio always muted
- Only H.264 MP4 supported
- Very long videos (>1 hour) not tested