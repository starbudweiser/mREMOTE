#!/bin/zsh
# Compile l'appli Mac (recette officielle arm64). Lancer avec : calcul-lourd dev/tools/mac/compiler.sh
set -euo pipefail
source "${0:A:h}/env.sh"
cd "${0:A:h}/../../.."
grep -q "extended_text: 15.0.2" flutter/pubspec.yaml || PATH="/opt/homebrew/opt/gnu-sed/libexec/gnubin:$PATH" bash .github/patches/apply_flutter_3.44_source_patches.sh
(cd flutter && flutter pub get --enforce-lockfile)
"$VCPKG_ROOT/vcpkg" install --x-install-root="$VCPKG_ROOT/installed"
# libsodium-sys 0.2.7 échoue sur un autotest (sodium_utils2) avec ce macOS : on fournit la bibliothèque de vcpkg.
(cd "$VCPKG_ROOT" && ./vcpkg install libsodium:arm64-osx --x-install-root="$SDK/sodium")
export SODIUM_LIB_DIR="$SDK/sodium/arm64-osx/lib"
LIBCLANG_PATH=/opt/homebrew/opt/llvm/lib RUSTUP_TOOLCHAIN=1.75 flutter_rust_bridge_codegen --rust-input ./src/flutter_ffi.rs --dart-output ./flutter/lib/generated_bridge.dart --c-output ./flutter/macos/Runner/bridge_generated.h
cp flutter/macos/Runner/bridge_generated.h flutter/ios/Runner/bridge_generated.h
export RUSTUP_TOOLCHAIN=1.81 MACOSX_DEPLOYMENT_TARGET=12.3
gsed -i -e "s/MACOSX_DEPLOYMENT_TARGET\=[0-9]*.[0-9]*/MACOSX_DEPLOYMENT_TARGET=12.3/" build.py
gsed -i -e "s/platform :osx, '.*'/platform :osx, '12.3'/" flutter/macos/Podfile
gsed -i -e "s/MACOSX_DEPLOYMENT_TARGET = [0-9]*.[0-9]*;/MACOSX_DEPLOYMENT_TARGET = 12.3;/" flutter/macos/Runner.xcodeproj/project.pbxproj
python3 build.py --flutter --hwcodec --unix-file-copy-paste --screencapturekit
# Le catalogue garde le fond orange quand macOS affiche les icônes en sombre (l'icns seul passe au noir).
[ -f flutter/macos/catalogue/compile/Assets.car ] || flutter/macos/catalogue/make_car.sh
cp flutter/macos/catalogue/compile/Assets.car flutter/build/macos/Build/Products/Release/mREMOTE.app/Contents/Resources/
# Signature Developer ID : sans elle, les bibliothèques sont refusées au lancement.
"/Volumes/OWC 6To/TAF/DEV/_TOOLS/sign_app.sh" flutter/build/macos/Build/Products/Release/mREMOTE.app
