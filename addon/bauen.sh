#!/usr/bin/env bash
# Builds addon/calciom-tv.addon64. RESHADE = a checkout of ReShade 6.8 (its include folder is all that is used).
set -euo pipefail
cd "$(dirname "$0")"
: "${RESHADE:?path of a ReShade 6.8 source folder}"
# ReShade includes <Windows.h>; mingw on a case-sensitive disk has <windows.h>
T=$(mktemp -d); trap 'rm -rf "$T"' EXIT; echo "#include <windows.h>" > "$T/Windows.h"
x86_64-w64-mingw32-g++ -std=c++20 -O2 -s -shared -static -fpermissive -w -I"$T" -I"$RESHADE/include" calciom-tv.cpp -o calciom-tv.addon64 -ld3d11 -ldxgi -ld3dcompiler_47 -ldxguid
