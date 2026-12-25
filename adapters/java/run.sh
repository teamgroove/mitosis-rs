#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")"
shopt -s globstar nullglob
mkdir -p build
javac --enable-preview --source 21 -d build src/**/*.java
exec java --enable-preview --enable-native-access=ALL-UNNAMED -cp build Main
