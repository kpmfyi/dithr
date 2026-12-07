# Dithr Native (macOS Metal)

Native macOS Metal + WGSL crisp-pixel generative music instrument and frameless Liquid Glass desktop player. Runs the full Dithr shader suite, 1000-palette OKLCH catalog, live system audio loopback, Apple Music / Spotify transport sync, kinetic lyrics, and offline MP4 / ProRes 4444 alpha video export.

## Requirements

- **macOS 13.0 (Ventura) or newer** with Metal GPU (Apple Silicon recommended)
- **To run a shared `Dithr.app` build:** No Rust or Xcode required.
  - Local audio playback works out of the box on macOS (falls back to built-in `afconvert` if `ffmpeg` isn't installed).
  - Optional: [`ffmpeg`](https://formulae.brew.sh/formula/ffmpeg) (`brew install ffmpeg`) is required for MP4 / ProRes 4444 video exports and broader audio codecs.
- **To build from source:**
  - Rust toolchain (`rustup` / `cargo` 1.80+)
  - Xcode Command Line Tools (`swiftc`, `codesign`)
  - `python3` (used by the bundle script to generate `AppIcon.icns`)

## Building & Packaging

Build and ad-hoc sign `Dithr.app` (targets macOS 13.0+):

```sh
bash native/scripts/build_app_bundle.sh
open native/target/release/Dithr.app
```

To package a shareable `.zip` for another macOS tester (preserves bundle structure, executable bits, and code signature via `ditto`):

```sh
bash native/scripts/build_app_bundle.sh --zip
# -> native/target/release/Dithr-macos-<arch>.zip
```

For fast local iteration with terminal logs:

```sh
cargo run --release --manifest-path native/Cargo.toml
```

Run native unit tests:

```sh
cargo test --manifest-path native/Cargo.toml
```

## Sharing with Another Tester

Because `Dithr.app` is ad-hoc signed (not notarized with an Apple Developer ID yet), macOS Gatekeeper may flag downloaded `.zip` builds on first launch:

1. Unzip `Dithr-macos-arm64.zip` and move `Dithr.app` into `/Applications` (or anywhere convenient).
2. If macOS says the app cannot be opened from an unidentified developer, **Control-click `Dithr.app` → Open**, or clear quarantine in Terminal:
   ```sh
   xattr -dr com.apple.quarantine /path/to/Dithr.app
   ```
3. **Optional permissions (prompted on first use):**
   - **Screen & System Audio Recording** (*System Settings → Privacy & Security → Screen & System Audio Recording*): Enables `dithr-audiotap` (ScreenCaptureKit audio-only loopback) so Dithr reacts to any audio playing on the Mac (Apple Music, Spotify, browser, DAW) without BlackHole or virtual audio drivers.
   - **Automation** (*System Settings → Privacy & Security → Automation → Dithr → Music / Spotify*): Lets Dithr display the live Track & Artist, sync lyrics, and control Play/Pause, Previous/Next, scrubbing, and volume in Apple Music or Spotify.

## Modes & Controls

Dithr has two shell modes: **Studio** (full parameter deck, study/module/palette browser, song-arc timeline) and **Player** (frameless desktop sculpture with auto-hiding Liquid Glass dock and centered `K` Controls HUD).

### Keyboard Shortcuts

| Key | Action |
| --- | --- |
| `P` | Switch between **Player** and **Studio** modes |
| `L` (or `⌘L`) | Toggle **Live System Audio** (ScreenCaptureKit + Apple Music / Spotify sync) |
| `K` (or `⌘K`) | Toggle Player **Controls & Up Next HUD** |
| `M` (or `⌘M`) | Cycle through all 11 dynamic SDF shape masks |
| `←` / `→` | Previous / Next visual study |
| `Space` (or `⌘↩`) | Play / Pause (controls Apple Music / Spotify in Live Audio mode) |
| `G` | Shuffle OKLCH palette (taste-ranked) |
| `[` / `]` | Previous / Next track (controls Apple Music / Spotify in Live Audio mode) |
| `⌘O` | Open local audio file (`.wav`, `.mp3`, `.m4a`, `.flac`, `.aiff`, `.ogg`) — or drag & drop files/folders onto the window |
| `Y` | Toggle kinetic synced lyrics |
| `T` | Toggle Always on Top (pin Player window) |
| `C` | Trigger section transition / organic burst |
| `D` / `R` | Cycle dither mode / palette role shift |
| `I` | Toggle FPS / diagnostics badge |
| `V` | Toggle VSync (60 FPS paced vs. uncapped benchmark) |
| `F` | Toggle fullscreen |
| `Tab` | Hide / show overlay UI |
| `⌘E` / `⇧⌘E` | Export **1080p60 MP4** / **Transparent Alpha ProRes 4444 `.mov`** |

### Video Export

Use the macOS **Playback** menu (`Export 1080p60 MP4…`, `Square 1:1`, `Vertical 9:16`, `Transparent Alpha (ProRes 4444)…`, or `4K60 MP4…`):

- **With a local audio file loaded:** Renders the full track with muxed audio (and optional burned-in lyrics for MP4).
- **Without a local file (Live Audio / Demo mode):** Renders a 12-second 60fps beat-driven clip using your active study, palette, and shape mask.
- Completed exports are automatically revealed in Finder.

CLI offline export is also supported:

```sh
./native/target/release/Dithr.app/Contents/MacOS/dithr-native \
  --render path/to/track.mp3 out.mov --alpha --choreo
```

## Embedding & Forking the Shader Engine

`native/` exposes a headless library target (`dithr_native` in `native/src/lib.rs`) completely decoupled from `winit`, `egui`, and macOS window chrome. Future forks (screensavers, wallpaper engines, camera/silhouette instruments, VJ outputs, audio plugins, or batch renderers) can depend on `dithr_native` and drive `engine::RenderEngine::encode_frame()` directly using validated `recipe::NativeRecipe` presets.

See [native/IDEAS.md](IDEAS.md) for curated future directions and session-kickoff notes (album-art palette sync, notch mini-widget, wallpaper/screensaver targets, Vision camera silhouette input, and universal Now Playing).

Desktop preferences and the last active `NativeRecipe` are saved automatically to `~/Library/Application Support/Dithr/state.json`. You can also launch straight into Player / Live Audio mode with `--player --live`.

## Architecture

| Path | Responsibility |
| --- | --- |
| `native/src/lib.rs` | Headless library entry point (`dithr_native`) decoupled from desktop UI for reuse in forks |
| `native/src/recipe.rs` | Versioned, validated `NativeRecipe` JSON presets and `AppPreferences` persistence |
| `native/src/main.rs` | `winit` + `wgpu` Metal app lifecycle, 60 FPS frame pacing, occlusion sleep, input & live transport dispatch |
| `native/src/engine.rs` | Metal compute + sediment ping-pong pipeline and full-screen crisp-pixel compositor |
| `native/src/shaders/sim*.wgsl` | WGSL compute simulation studies (reaction-diffusion, kinetic, attractors, fracture, media, ultra 3D) |
| `native/src/shaders/compositor.wgsl` | Discrete pigment dithering, 11 audio-driven SDF shape masks, and Liquid Glass dock shader |
| `native/src/live_audio.rs` | ScreenCaptureKit PCM ring buffer (`SystemAudioTap`) + in-process `NSAppleScript` / `NSRunningApplication` Apple Music & Spotify sync/control |
| `native/src/swift/dithr_audiotap.swift` | Lightweight macOS 13+ ScreenCaptureKit audio-only loopback helper (48 kHz mono Float32 PCM) |
| `native/src/mac_menu.rs` | Native macOS `NSMenu` bar and AppKit `NSSavePanel` / `NSOpenPanel` dialogs |
| `native/src/ui.rs` | Studio sidebar, frameless Player UI, two-line Now Playing pill, auto-hiding dock icons, and `K` HUD |
| `native/src/audio.rs` / `sampler.rs` / `song_map.rs` | Real-time FFT, 4-stem energy extraction, section/phrase tracking, and local audio playback |
| `native/src/palette.rs` | 1000-palette OKLCH catalog (`assets/palettes.json`) and online taste-rubric ranking |
| `native/src/lyrics.rs` | LRC parsing, LRCLIB lookup, and ASS subtitle generation for video export |
| `native/src/exporter.rs` | Headless Metal 60fps renderer + `ffmpeg` H.264 / ProRes 4444 alpha encoder |
| `native/scripts/build_app_bundle.sh` | Builds `dithr-native`, compiles `dithr-audiotap`, generates `AppIcon.icns`, signs `Dithr.app`, and optionally zips it |

## Troubleshooting

- **Live Audio doesn't react:** Verify **Dithr** is enabled in *System Settings → Privacy & Security → Screen & System Audio Recording*, then toggle Live Audio off and back on with `L`. You can also run `./native/target/release/Dithr.app/Contents/MacOS/dithr-audiotap > /dev/null` in Terminal; when working it prints `dithr-audiotap: streaming 48000Hz mono f32`.
- **Apple Music / Spotify title or controls don't respond:** Check *System Settings → Privacy & Security → Automation → Dithr* and ensure **Music** (or **Spotify**) is enabled.
- **Video export reports missing `ffmpeg`:** Install with `brew install ffmpeg`.
