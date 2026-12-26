#!/usr/bin/env bash
# Create a local test installation. No publication or external uploads.
set -euo pipefail
cd "$(dirname "$0")/.."
base=${1:-build}
out=dist/bin
mkdir -p "$out" dist/licenses
cp "$base/native/ffmpeg.exe" target/release/{layout.exe,liblayout.dll} "$out/"
cp "$base/src-layout/COPYING.GPLv2" dist/licenses/FFmpeg-GPLv2.txt
cp -R include examples dist/
declare -A copied
collect() {
    local file=$1 name pkg license
    while read -r name; do
        [[ $name =~ ^[a-zA-Z0-9_.+-]+\.dll$ && -f "/ucrt64/bin/$name" ]] || continue
        if [[ -z ${copied[$name]:-} ]]; then
            copied[$name]=1
            cp "/ucrt64/bin/$name" "$out/"
            pkg=$(pacman -Qqo "/ucrt64/bin/$name")
            LC_ALL=C pacman -Qi "$pkg" | grep -E '^(Name|Version|Licenses) ' >> dist/licenses/native.txt
            license="/ucrt64/share/licenses/${pkg#mingw-w64-ucrt-x86_64-}"
            if [[ -d "$license" ]]; then cp -R "$license" dist/licenses/; fi
            collect "$out/$name"
        fi
    done < <(objdump -p "$file" | awk '/DLL Name:/ {print $3}' | tr -d '\r')
}
: >dist/licenses/native.txt
collect "$out/ffmpeg.exe"
"$out/ffmpeg.exe" -hide_banner -filters | grep ' layout '
