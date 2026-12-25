#!/bin/zsh
# Installe les outils. Relançable : ce qui est déjà là est gardé.
set -euo pipefail
source "${0:A:h}/env.sh"
mkdir -p "$SDK"
for f in llvm cocoapods gnu-sed autoconf autoconf-archive automake libtool; do brew list $f >/dev/null 2>&1 || brew install $f; done
if [[ ! -x $SDK/nasm/nasm ]]; then
  # NASM 2.x exigé (le 3.x de Homebrew est incompatible) ; même archive que la recette officielle.
  z="$SDK/nasm-2.16.03-macosx.zip"
  curl -fsSL -o "$z" https://www.nasm.us/pub/nasm/releasebuilds/2.16.03/macosx/nasm-2.16.03-macosx.zip
  echo "0d29bcd8a5fc617333f4549c7c1f93d1866a4a0915c40359e0a8585bb1a5aa75  $z" | shasum -a 256 -c -
  unzip -oqj "$z" nasm-2.16.03/nasm -d "$SDK/nasm"
fi
[[ -d $SDK/flutter ]] || git clone -q --depth 1 --branch 3.44.9 https://github.com/flutter/flutter.git "$SDK/flutter"
flutter config --no-analytics --no-enable-swift-package-manager >/dev/null
flutter precache --macos
[[ -d $VCPKG_ROOT ]] || git clone -q https://github.com/microsoft/vcpkg.git "$VCPKG_ROOT"
git -C "$VCPKG_ROOT" checkout -q 9e593bb18ea69cc5095e012465dcd675a822ed0d
[[ -x $VCPKG_ROOT/vcpkg ]] || "$VCPKG_ROOT/bootstrap-vcpkg.sh" -disableMetrics
rustup toolchain install 1.81 1.75 --profile minimal -c rustfmt
cargo +1.75 install cargo-expand --version 1.0.95 --locked
cargo +1.75 install flutter_rust_bridge_codegen --version 1.80.1 --features uuid --locked
