#!/usr/bin/env bash
set -euo pipefail

ROOT_DIR="$(cd "$(dirname "$0")/../.." && pwd)"
NATIVE_DIR="$ROOT_DIR/native"
OUT_APP="$NATIVE_DIR/target/release/Dithr.app"
MACOS_DIR="$OUT_APP/Contents/MacOS"
RES_DIR="$OUT_APP/Contents/Resources"
ARCH="$(uname -m)"
DEPLOY_TARGET="${MACOSX_DEPLOYMENT_TARGET:-13.0}"
MAKE_ZIP=0

for arg in "$@"; do
  case "$arg" in
    --zip) MAKE_ZIP=1 ;;
    -h|--help)
      echo "Usage: $0 [--zip]"
      echo "  --zip   Also archive Dithr.app into native/target/release/Dithr-macos-${ARCH}.zip for sharing"
      exit 0
      ;;
    *)
      echo "Unknown option: $arg" >&2
      exit 1
      ;;
  esac
done

CARGO_FLAGS=(--release --locked --manifest-path "$NATIVE_DIR/Cargo.toml")
if [[ "${CARGO_OFFLINE:-0}" == "1" ]]; then
  CARGO_FLAGS+=(--offline)
fi

echo "[1/4] Building dithr-native (release, macOS ${DEPLOY_TARGET}+, ${ARCH})..."
MACOSX_DEPLOYMENT_TARGET="$DEPLOY_TARGET" cargo build "${CARGO_FLAGS[@]}"

echo "[2/4] Building dithr-audiotap (ScreenCaptureKit helper, macOS ${DEPLOY_TARGET}+)..."
swiftc -O -target "${ARCH}-apple-macosx${DEPLOY_TARGET}" \
  -module-cache-path /tmp/swift_modcache \
  "$NATIVE_DIR/src/swift/dithr_audiotap.swift" \
  -framework ScreenCaptureKit \
  -framework CoreMedia \
  -framework AVFoundation \
  -o "$NATIVE_DIR/target/release/dithr-audiotap"

echo "[3/4] Generating crisp-pixel Dithr AppIcon.icns..."
rm -rf "$OUT_APP"
mkdir -p "$MACOS_DIR" "$RES_DIR"

python3 - "$RES_DIR/AppIcon.icns" <<'PY'
import math, struct, sys, zlib

out_icns = sys.argv[1]

def encode_png(w, h, rgba):
    def chunk(tag, data):
        return struct.pack(">I", len(data)) + tag + data + struct.pack(">I", zlib.crc32(tag + data) & 0xffffffff)
    raw = bytearray()
    for y in range(h):
        raw.append(0)
        raw.extend(rgba[y*w*4:(y+1)*w*4])
    png = b"\x89PNG\r\n\x1a\n"
    png += chunk(b"IHDR", struct.pack(">IIBBBBB", w, h, 8, 6, 0, 0, 0))
    png += chunk(b"IDAT", zlib.compress(bytes(raw), 6))
    png += chunk(b"IEND", b"")
    return png

BAYER4 = [
    [0, 8, 2, 10],
    [12, 4, 14, 6],
    [3, 11, 1, 9],
    [15, 7, 13, 5],
]

# Crisp brutalist Bayer-dithered organic spill icon on macOS squircle
def render_icon(size):
    buf = bytearray(size * size * 4)
    cell = max(1, size // 32)
    pal = [
        (16, 18, 24),
        (56, 62, 74),
        (244, 92, 66),
        (246, 244, 238),
    ]
    for y in range(size):
        ny = (y / (size - 1)) * 2.0 - 1.0
        for x in range(size):
            nx = (x / (size - 1)) * 2.0 - 1.0
            ax, ay = abs(nx), abs(ny)
            sq = (ax**4.6 + ay**4.6) ** (1.0 / 4.6)
            if sq > 0.88:
                continue
            aa = max(0.0, min(1.0, (0.88 - sq) * size * 0.25))
            gx, gy = x // cell, y // cell
            cx = (gx * cell / size) * 2.0 - 1.0
            cy = (gy * cell / size) * 2.0 - 1.0
            r = math.hypot(cx, cy)
            ang = math.atan2(cy, cx)
            wobble = 0.56 + 0.14 * math.sin(ang * 3.0 + 0.6) + 0.08 * math.cos(ang * 5.0 - 0.9)
            val = max(0.0, min(1.0, (wobble - r) * 2.1 + 0.35))
            if abs(cx + cy * 0.35) < 0.16 and r < wobble * 0.95:
                val = min(1.0, val + 0.38)
            th = (BAYER4[gy & 3][gx & 3] + 0.5) / 16.0
            scaled = val * 3.0
            lo = int(math.floor(scaled))
            idx = min(3, lo + (1 if (scaled - lo) > th else 0))
            cr, cg, cb = pal[idx]
            if sq > 0.83:
                cr = min(255, cr + 28)
                cg = min(255, cg + 28)
                cb = min(255, cb + 32)
            off = (y * size + x) * 4
            buf[off] = cr
            buf[off + 1] = cg
            buf[off + 2] = cb
            buf[off + 3] = int(255 * aa)
    return buf

chunks = bytearray()
for tag, sz in [(b"icp4", 16), (b"icp5", 32), (b"icp6", 64), (b"ic07", 128), (b"ic08", 256), (b"ic09", 512)]:
    png = encode_png(sz, sz, render_icon(sz))
    chunks.extend(tag + struct.pack(">I", 8 + len(png)) + png)

with open(out_icns, "wb") as f:
    f.write(b"icns" + struct.pack(">I", 8 + len(chunks)) + bytes(chunks))
PY

echo "[4/4] Assembling & signing $OUT_APP..."
cp "$NATIVE_DIR/target/release/dithr-native" "$MACOS_DIR/dithr-native"
cp "$NATIVE_DIR/target/release/dithr-audiotap" "$MACOS_DIR/dithr-audiotap"
chmod +x "$MACOS_DIR/dithr-native" "$MACOS_DIR/dithr-audiotap"

cat > "$OUT_APP/Contents/Info.plist" <<'PLIST'
<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">
<plist version="1.0">
<dict>
  <key>CFBundleName</key>
  <string>Dithr</string>
  <key>CFBundleDisplayName</key>
  <string>Dithr</string>
  <key>CFBundleIdentifier</key>
  <string>studio.dithr.native</string>
  <key>CFBundleVersion</key>
  <string>0.4.0</string>
  <key>CFBundleShortVersionString</key>
  <string>0.4.0</string>
  <key>CFBundleExecutable</key>
  <string>dithr-native</string>
  <key>CFBundleIconFile</key>
  <string>AppIcon</string>
  <key>CFBundlePackageType</key>
  <string>APPL</string>
  <key>LSMinimumSystemVersion</key>
  <string>13.0</string>
  <key>NSHighResolutionCapable</key>
  <true/>
  <key>NSMicrophoneUsageDescription</key>
  <string>Dithr uses live audio input so shaders dance to your music in real time.</string>
  <key>NSScreenCaptureUsageDescription</key>
  <string>Dithr uses ScreenCaptureKit audio-only capture to react to Spotify, Apple Music, and system audio.</string>
  <key>NSAppleEventsUsageDescription</key>
  <string>Dithr reads Now Playing track titles and controls playback in Apple Music and Spotify.</string>
  <key>CFBundleDocumentTypes</key>
  <array>
    <dict>
      <key>CFBundleTypeName</key>
      <string>Audio File</string>
      <key>CFBundleTypeRole</key>
      <string>Viewer</string>
      <key>LSItemContentTypes</key>
      <array>
        <string>public.audio</string>
      </array>
    </dict>
  </array>
</dict>
</plist>
PLIST

# Ad-hoc sign the helper and app bundle so Info.plist (NSAppleEventsUsageDescription,
# NSScreenCaptureUsageDescription) is bound to studio.dithr.native for macOS TCC prompts.
codesign --force --sign - "$MACOS_DIR/dithr-audiotap"
codesign --force --deep --sign - "$OUT_APP"

echo "Built $OUT_APP"

if [[ "$MAKE_ZIP" == "1" ]]; then
  OUT_ZIP="$NATIVE_DIR/target/release/Dithr-macos-${ARCH}.zip"
  rm -f "$OUT_ZIP"
  ditto -c -k --sequesterRsrc --keepParent "$OUT_APP" "$OUT_ZIP"
  echo "Packaged shareable archive: $OUT_ZIP"
fi
