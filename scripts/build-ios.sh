#!/usr/bin/env bash
# Builds handwriting_core for iOS devices and the simulator, into the xcframework package/Package.swift links: arm64
# for both. Simulators on Intel Macs are left out, as the demo leaves them out (EXCLUDED_ARCHS), for half the build.
# The framework carries include/, with the C header and a module map, so Swift imports the library as HandwritingCore.
#
# The library is built on its own, as a staticlib: built alongside the rlib the tests use, it would skip link-time
# optimisation. The debug information Rust's standard library comes with is stripped.
#
# With --simulator, only the simulator is built, for working on a Mac without a phone.
#
#   scripts/build-ios.sh [--simulator]
set -euo pipefail
cd "$(dirname "$0")/.."
command -v cargo > /dev/null || source "$HOME/.cargo/env"
library=libhandwriting_core.a
output=package/Frameworks/HandwritingCore.xcframework
targets=(aarch64-apple-ios aarch64-apple-ios-sim)
if [ "${1:-}" = "--simulator" ]; then
  targets=(aarch64-apple-ios-sim)
fi
libraries=()
for target in "${targets[@]}"; do
  IPHONEOS_DEPLOYMENT_TARGET=16.0 cargo rustc --release --quiet --lib --crate-type staticlib --target "$target"
  xcrun strip -S "target/$target/release/$library"
  libraries+=(-library "target/$target/release/$library" -headers include)
done
rm -rf "$output"
xcodebuild -create-xcframework "${libraries[@]}" -output "$output" > /dev/null
du -sh "$output"/*/
