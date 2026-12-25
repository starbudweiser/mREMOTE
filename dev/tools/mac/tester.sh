#!/bin/zsh
# Tests du chiffrement. Lancer avec : calcul-lourd dev/tools/mac/tester.sh (après une première compilation).
set -euo pipefail
source "${0:A:h}/env.sh"
cd "${0:A:h}/../../.."
export RUSTUP_TOOLCHAIN=1.81 MACOSX_DEPLOYMENT_TARGET=12.3 SODIUM_LIB_DIR="$SDK/sodium/arm64-osx/lib"
cargo test --locked --release --lib --features hwcodec,flutter,unix-file-copy-paste,screencapturekit mremote_pair
