#!/usr/bin/env bash
set -euo pipefail

build_dir="$(mktemp -d)"
trap 'rm -rf -- "$build_dir"' EXIT
cargo_bin="${CARGO_HOME:-$HOME/.cargo}/bin"
mkdir -p "$cargo_bin"
export PATH="$cargo_bin:$PATH"

download() {
  curl --proto '=https' --tlsv1.2 --fail --silent --show-error --location --retry 2 \
    "$1" --output "$2"
}

install_release() {
  local url="$1" checksum="$2" member="$3" binary="$4"
  local archive="$build_dir/$binary.tar.gz"
  download "$url" "$archive"
  printf '%s  %s\n' "$checksum" "$archive" | sha256sum --check
  tar -xOzf "$archive" "$member" > "$build_dir/$binary"
  install -m 0755 "$build_dir/$binary" "$cargo_bin/$binary"
}

if ! command -v rustup >/dev/null 2>&1; then
  download https://sh.rustup.rs "$build_dir/rustup-init.sh"
  sh "$build_dir/rustup-init.sh" -y --profile minimal --default-toolchain none --no-modify-path
fi
# Resolve and install the Rust toolchain and WASM target declared by the workspace.
RUSTUP_AUTO_INSTALL=1 rustup show active-toolchain

platform="$(uname -s)/$(uname -m)"
dx_version="$(dx --version 2>/dev/null || true)"
if [[ "$dx_version" != 'dioxus 0.7.10' && "$dx_version" != 'dioxus 0.7.10 '* ]]; then
  if [[ "$platform" == Linux/x86_64 ]]; then
    install_release \
      https://github.com/DioxusLabs/dioxus/releases/download/v0.7.10/dx-x86_64-unknown-linux-gnu.tar.gz \
      4363e4ed2a3f1eb7f4d38d2d59aed59ce43271c44c16b425e92c89a64761fbe7 dx dx
  else
    cargo install --locked --version 0.7.10 dioxus-cli
  fi
fi

if [[ "$(wasm-bindgen --version 2>/dev/null || true)" != 'wasm-bindgen 0.2.130' ]]; then
  if [[ "$platform" == Linux/x86_64 ]]; then
    install_release \
      https://github.com/wasm-bindgen/wasm-bindgen/releases/download/0.2.130/wasm-bindgen-0.2.130-x86_64-unknown-linux-musl.tar.gz \
      9687f3bb551b9f66f37ed32a40d7913a00f7962db653054e56857bc306c3227f \
      wasm-bindgen-0.2.130-x86_64-unknown-linux-musl/wasm-bindgen wasm-bindgen
  else
    cargo install --locked --version 0.2.130 wasm-bindgen-cli
  fi
fi

if [[ "$(worker-build --version 2>/dev/null || true)" != '0.9.0' ]]; then
  cargo install --locked --debug --version 0.9.0 worker-build
fi

npm ci --no-audit --no-fund
cargo xtask build
