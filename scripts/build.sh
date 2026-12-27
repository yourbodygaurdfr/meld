#!/usr/bin/env bash
set -euo pipefail

ROOT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"

echo "==> [1/3] Building Meld Studio UI (React 19 + Vite + Tailwind v4)..."
cd "$ROOT_DIR/meld-preview"
npm ci --no-audit --no-fund
npm run build

echo "==> [2/3] Compressing embedded Studio assets (gzip -9)..."
cp "$ROOT_DIR/meld-preview/dist/index.html" "$ROOT_DIR/meld-app/assets/index.html"
gzip -9 -c "$ROOT_DIR/meld-preview/dist/assets/app.js" > "$ROOT_DIR/meld-app/assets/app.js.gz"
gzip -9 -c "$ROOT_DIR/meld-preview/dist/assets/app.css" > "$ROOT_DIR/meld-app/assets/app.css.gz"

echo "==> [3/3] Compiling standalone Windows x64 Meld.exe..."
cd "$ROOT_DIR/meld-app"
cargo build --release --target x86_64-pc-windows-gnu

mkdir -p "$ROOT_DIR/release"
cp "$ROOT_DIR/meld-app/target/x86_64-pc-windows-gnu/release/meld.exe" "$ROOT_DIR/release/Meld.exe"
(cd "$ROOT_DIR/release" && sha256sum Meld.exe > SHA256SUMS.txt)

echo "==> Done! Output: $ROOT_DIR/release/Meld.exe ($(stat -c '%s' "$ROOT_DIR/release/Meld.exe") bytes)"
