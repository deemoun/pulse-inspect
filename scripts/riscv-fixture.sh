#!/bin/sh
# Local unsigned RISC-V library fixture. Expects macOS, Android SDK, clang and Rust.
set -eu
out=$(mktemp -d)
cd "$out"
sdk=${ANDROID_HOME:-"$HOME/Library/Android/sdk"}
mkdir -p lib/riscv64
echo '<manifest xmlns:android="http://schemas.android.com/apk/res/android" package="org.example.pulse.riscv"><application android:hasCode="false"/></manifest>' > AndroidManifest.xml
echo 'int add(int x,int y){return x+y;} int average(int x,int y){return add(x,y)/2;}' > sample.c
if [ -n "${ZIG:-}" ]; then
"$ZIG" cc -target riscv64-linux-musl -ffreestanding -g -O1 -fPIC -c sample.c -o sample.o
else
clang -target riscv64-linux-android35 -g -O1 -fPIC -c sample.c -o sample.o
fi
host=$(rustc -vV | sed -n 's/^host: //p')
"$(rustc --print sysroot)/lib/rustlib/$host/bin/rust-lld" -flavor gnu -shared -o lib/riscv64/libfixture.so sample.o
"$sdk/build-tools/36.0.0/aapt" package -M AndroidManifest.xml -I "$sdk/platforms/android-36.1/android.jar" -F fixture.apk
zip -q fixture.apk lib/riscv64/libfixture.so
echo "$out/fixture.apk"
