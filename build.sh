#!/bin/sh
set -eu
cd "$(dirname "$0")"

mkdir -p target/engine
for file in upstream/src/engine.cpp upstream/src/compat.cpp upstream/src/program.cpp upstream/src/wavebank.cpp upstream/src/banks.cpp bridge.cpp; do
 ./zigcc -c -std=gnu++17 -I. -Iupstream/src -DP5_DEFAULT_QUALITY=0 -DP8_DEFAULT_OS=1 -O3 -fno-math-errno -fPIC -fvisibility=hidden "$file" -o "target/engine/$(basename "$file").o"
done
zig ar rcs target/engine/libjupe.a target/engine/*.o
export CARGO_TARGET_X86_64_UNKNOWN_LINUX_GNU_LINKER="$PWD/zigcc"
cargo build --locked --release --target x86_64-unknown-linux-gnu --lib --example probe
dest="SD/Native Instruments/VST/SQ80.vst3/Contents/x86_64-linux"
mkdir -p "$dest"
cp target/x86_64-unknown-linux-gnu/release/libsq80.so "$dest/SQ80.so"
