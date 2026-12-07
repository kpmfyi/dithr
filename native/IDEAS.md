# Dithr Native — Approved Ideas & Future Paths

> **For future sessions:** If you are resuming work on `native/` after a break, read this document alongside [native/README.md](README.md) and **proactively suggest 2–3 concrete next steps** drawn from the approved paths below (tailored to what the user wants to build or fork next—ambient OS companion vs. camera/silhouette fork vs. deeper Now Playing integration). Every path here was explicitly selected because it builds directly on the existing `dithr_native` Metal core (`native/src/lib.rs`), `NativeRecipe` JSON format, ScreenCaptureKit loopback, and crisp-pixel SDF compositor.

---

## Core Theme

Two high-synergy directions built on the same decoupled `dithr_native` Metal engine:

1. **Ambient macOS Living Music Surface (`1A` + `1B` + `1C` + `5N`)** — Turn Dithr into a zero-friction, ultra-low-energy macOS companion that reacts to *anything* playing on the Mac, dresses itself in the playing track's album colors, lives anywhere on the OS (floating sculpture, notch/corner mini-pill, wallpaper layer, or native `.saver` ScreenSaver), and controls playback seamlessly.
2. **Camera & Silhouette Instrument (`4L`)** — Fork or extend the SDF mask pipeline so live webcam / Continuity Camera + macOS Vision person segmentation becomes a crisp-pixel risograph mirror, interactive silhouette mask, or fluid advection field.

---

## Approved Paths

### 1A. Album-Art Palette Sync (OKLCH Color Extraction)
**Idea:** Whenever the playing track changes in Live Audio mode, pull the track's album artwork, extract 2–5 dominant colors in OKLCH, and either forge a clean editorial palette directly or snap to the highest-scoring match in the 1,000-palette catalog (`palette.rs` + online Taste Rubric) so the visual automatically inhabits the album's color story.

- **Existing seams:**
  - `native/src/live_audio.rs` (`NowPlayingInfo`, `NowPlayingMonitor`) — already polls track changes on a dedicated macOS `NSAppleScript` thread.
  - `native/src/palette.rs` (`srgb_to_oklch`, `PaletteMetrics`, `TasteRubric`, `load_catalog`) — already scores palettes for contrast span, deep ink anchors, and anti-muddy-olive discipline.
  - `native/src/signal_bus.rs` (`palette_colors`, smooth palette crossfading).
- **Implementation notes:**
  - Apple Music exposes `raw data of artwork 1 of current track` (or fallback via iTunes Search API / Spotify `artwork url` when streaming tracks omit local artwork bytes).
  - Downsample artwork to ~32×32 on the background thread (using the `image` crate already in `Cargo.toml`), k-means or median-cut in OKLCH, sort by luminance, and pass through `PaletteMetrics` so washed-out covers still yield crisp high-contrast Dithr ink ramps.
  - Add a toggle in the `K` HUD (`Album Palette`) so users can switch freely between Album-Art Sync and manual/taste-shuffled palettes.
- **Suggested MVP:** Extract artwork from Apple Music + iTunes Search API fallback on track change, match nearest high-contrast catalog palette, crossfade smoothly over 1.2s.

---

### 1B. Notch / Mini-Widget Companion Mode
**Idea:** Add a third ultra-compact shell posture (alongside Studio and Player) that hugs the MacBook Pro camera notch—or tucks cleanly into a screen corner—as a living, audio-reactive micro-pill showing Artist/Track, a tiny crisp-pixel dither strip, and hover-revealed playback transport controls.

- **Existing seams:**
  - `native/src/ui.rs` (`ShellMode`, compact corner dock layout already at `screen.width() < 360.0`, two-line Now Playing pill).
  - `native/src/main.rs` (`sync_shell_window`, `WindowLevel::AlwaysOnTop`, borderless transparent `winit` window, hover auto-hide `dock_alpha`).
  - `native/src/mac_menu.rs` (`objc_ffi` for native AppKit `NSWindow` collection behaviors).
- **Implementation notes:**
  - On macOS, setting `NSWindowCollectionBehaviorCanJoinAllSpaces | NSWindowCollectionBehaviorFullScreenAuxiliary` and `NSStatusWindowLevel` (or floating level) lets a notch pill persist gracefully across Spaces and fullscreen apps.
  - Read `NSScreen.mainScreen.safeAreaInsets` / `auxiliaryTopLeftArea` / `auxiliaryTopRightArea` to detect notched displays and snap exact notch geometry automatically, with a clean floating top-center fallback on external monitors.
  - Expand smoothly on hover (Dynamic Island style) to reveal Prev / Play-Pause / Next, scrubber, and visual/palette shuffle, then collapse back to a minimal 28–36pt audio-reactive lip when idle.
- **Suggested MVP:** Add `ShellMode::MiniPill` (shortcut or menu item) with hover-expand transport + micro shader preview + join-all-Spaces macOS window behavior.

---

### 1C. Native macOS ScreenSaver (`.saver`) & Live Wallpaper Daemon
**Idea:** Reuse the decoupled `dithr_native` Metal library (`native/src/lib.rs`) to ship two ambient OS-level form factors:
1. **Live Wallpaper Mode / Daemon:** Places the frameless crisp-pixel canvas behind macOS desktop icons (`kCGDesktopWindowLevel`), drifting gently on a calm ambient clock when silent and waking up organically when music plays.
2. **macOS ScreenSaver Bundle (`Dithr.saver`):** A thin Swift `ScreenSaverView` + `CAMetalLayer` host calling into `dithr_native` via a small C ABI (`dithr_render_frame`), loading the user's saved `NativeRecipe` from `~/Library/Application Support/Dithr/state.json`.

- **Existing seams:**
  - `native/src/lib.rs` (`dithr_native` headless core—already 100% decoupled from `winit`/`egui`).
  - `native/src/recipe.rs` (`NativeRecipe` + `AppPreferences::state_path()`).
  - `native/src/main.rs` (60 FPS pacing + `WindowEvent::Occluded` sleep—critical for wallpaper battery life; wallpaper mode can drop to 30 FPS when on battery or silent).
- **Implementation notes:**
  - **Live Wallpaper** is the fastest path first: it can be a mode/flag right inside `Dithr.app` (`NSWindowLevel` = `CGWindowLevelForKey(.desktopWindow)`, `ignoresMouseEvents = true`, menu-bar icon to toggle/configure), requiring zero separate Xcode target!
  - **`.saver` ScreenSaver** is best as a small fork/workspace crate (`crate-type = ["staticlib"]`) linked into a Swift `ScreenSaverView` bundle, keeping Sonoma/Sequoia/Tahoe `legacyScreenSaver` sandbox constraints in mind (read-only access to embedded presets + optional user recipe).
- **Suggested MVP:** Start with an experimental `--wallpaper` / menu-bar desktop-layer mode inside `Dithr.app` (with automatic pause when occluded or on Low Power Mode), then spin out `Dithr.saver` as a dedicated fork target once the wallpaper ergonomics feel dialed in.

---

### 4L. Camera & Apple Vision Silhouette Mask Input (Fork / Companion Mode)
**Idea:** Pipe live webcam or iPhone Continuity Camera frames—processed through macOS Vision (`VNGeneratePersonSegmentationRequest`) or luminance/edge thresholding—directly into `compositor.wgsl` and `sim.wgsl` as a live texture input. Turn any Dithr shader into:
- A **real-time crisp-pixel silhouette mask** (your body/hand floats on the desktop or exports to ProRes 4444 alpha filled with living reaction-diffusion / fractal / op-art pixels!).
- A **motion-reactive fluid/advection driver** (waving your hand stirs the compute simulation like an interactive gallery installation or music-video mirror).

- **Existing seams:**
  - `native/src/swift/dithr_audiotap.swift` — proven pattern for a lightweight native Swift helper streaming frames/data via macOS frameworks (or in-process `AVFoundation` + `Vision` + `IOSurface`/Metal texture!).
  - `native/src/shaders/compositor.wgsl` — `eval_player_mask` already blends SDF masks with rim lighting, contact drop shadow, and ProRes 4444 transparent alpha output.
  - `native/src/engine.rs` — easy to add a single `camera_mask_tex: texture_2d<f32>` binding (128×128 or 256×256 single-channel `R8Unorm` mask + optical-flow/frame-diff channel) to both `sim_layout` and `display_layout`.
- **Implementation notes:**
  - macOS `VNGeneratePersonSegmentationRequest` (`.balanced` or `.fast` quality level) runs on the Apple Neural Engine at 30–60fps with tiny CPU/GPU overhead and outputs a clean matte buffer.
  - Convert the matte to an approximate signed distance field (or smooth threshold + Sobel edge gradient in WGSL) so the existing rim-light, outer hairline, drop shadow, and transparent alpha compositing work seamlessly on a human silhouette!
  - Great candidate for either a dedicated fork ("Dithr Mirror / Booth") or a `Mask Mode 11: Live Camera Silhouette` inside `Dithr.app` (requires adding `NSCameraUsageDescription` to `Info.plist`).
- **Suggested MVP:** Small Swift helper (`dithr-camtap` using `AVCaptureSession` + `VNGeneratePersonSegmentationRequest`) piping 256×144 `R8` matte + frame-delta to `dithr_native` → new `Camera Silhouette` mask mode + optional advection force in `sim.wgsl`.

---

### 5N. Universal macOS Now Playing (Beyond Apple Music & Spotify)
**Idea:** Extend Live Audio metadata, lyrics sync, and transport controls so Dithr works seamlessly with **YouTube, SoundCloud, Bandcamp, Safari/Chrome/Arc tabs, Podcasts, VLC, and system-wide media**—not just Apple Music and Spotify.

- **Existing seams:**
  - `native/src/live_audio.rs` (`NowPlayingMonitor`, `NowPlayingInfo`, `LiveTransportCommand`).
  - `native/src/main.rs` (`dispatch_live_cmd`, `live_lyrics_slot` background LRCLIB fetcher).
- **Implementation notes:**
  - **Layer 1 (Keep existing direct AppleScript for Apple Music & Spotify):** Gives exact position, duration, volume, seeking, and artwork cleanly with standard Automation permission.
  - **Layer 2 (Browser tab fallback):** When neither Music nor Spotify is playing (and ScreenCaptureKit detects active audio!), inspect the active/audible tab title of running browsers (`Safari`, `Google Chrome`, `Arc`, `Brave Browser`) to extract `"Artist - Track"` for YouTube / SoundCloud / Bandcamp (stripping `" - YouTube"`, `" | Bandcamp"`, etc.) so the Now Playing pill and auto-lyrics light up for browser streams too!
  - **Layer 3 (System-wide transport fallback):** When no AppleScript-controllable player is active, fall back to sending macOS system media key events (`NX_KEYTYPE_PLAY`, `NX_KEYTYPE_NEXT`, `NX_KEYTYPE_PREVIOUS`) so the Liquid Glass dock Play/Pause/Prev/Next buttons control YouTube, Podcasts, or any system media player. (Note: check macOS Sequoia/Tahoe `MediaRemote` private framework restrictions—macOS 15.4+ restricted unentitled `MediaRemote` reads, so Browser AppleScript + Media Keys or a tiny opt-in browser extension / NowPlaying bridge is far more durable than private `MediaRemote` APIs.)
- **Suggested MVP:** Add Safari/Chrome/Arc playing-tab title detection as fallback in `NowPlayingMonitor` + clean `"Artist - Track"` title parser for YouTube/SoundCloud + system media key fallback for transport buttons.

---

## Suggested Picking Order for Future Sessions

| Priority | Track | Effort | Payoff |
| --- | --- | --- | --- |
| 1 | **1A (Album-Art Palette Sync)** + **5N (Browser Now Playing Fallback)** | Small–Medium | Makes the existing Apple Music / Live Audio Player feel magical immediately |
| 2 | **1B (Notch / Mini-Widget Companion)** | Medium | Turns Dithr into an all-day ambient macOS utility |
| 3 | **1C (Wallpaper Mode → `.saver` Fork)** | Medium | Validates `dithr_native` (`lib.rs`) as a reusable OS-surface engine |
| 4 | **4L (Camera / Vision Silhouette Fork)** | Medium–Large | Opens a completely new visual-instrument / live-video-booth product line |
