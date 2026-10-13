#!/usr/bin/env bash
# Build what the Windows workstation launcher needs into .workstation/ (SPIKE-005):
#   .workstation/bin/pattern-kernel.exe   (cross-compiled: x86_64-pc-windows-gnu + mingw-w64)
#   .workstation/web/                     (production web build)
# Needs: rustup target x86_64-pc-windows-gnu, x86_64-w64-mingw32-gcc, pnpm.
set -euo pipefail
root="$(cd "$(dirname "$0")/../.." && pwd)"
cd "$root"
CARGO_TARGET_X86_64_PC_WINDOWS_GNU_LINKER="${CARGO_TARGET_X86_64_PC_WINDOWS_GNU_LINKER:-x86_64-w64-mingw32-gcc}" \
  cargo build --release --locked ${CARGO_FLAGS:-} -p pattern_cli --target x86_64-pc-windows-gnu
pnpm --filter @pattern-cad/web build
rm -rf .workstation/bin .workstation/web
mkdir -p .workstation/bin
cp target/x86_64-pc-windows-gnu/release/pattern-kernel.exe .workstation/bin/
cp -r apps/web/dist .workstation/web
( cd .workstation && find bin web -type f | sort | xargs sha256sum > MANIFEST.sha256 )
echo "packaged into $root/.workstation"
