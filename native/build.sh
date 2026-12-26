#!/usr/bin/env bash
# Linux x86_64 or MSYS2 (CLANG64 for ASan), after cargo build --release --locked.
set -euo pipefail
mode=${1:-native}
case "$mode" in native|disabled|asan|control) ;; *) exit 2 ;; esac
case "$(uname -s)" in
    Linux) ffmpeg=ffmpeg; library=liblayout.so; artifact=libliblayout.so ;;
    *) [[ ${MSYSTEM:-} == UCRT64 || ${MSYSTEM:-} == CLANG64 ]]
       ffmpeg=ffmpeg.exe; library=liblayout.dll; artifact=$library ;;
esac
work=$(cd "$(dirname "$0")/.." && pwd)
base="$work/build"
mkdir -p "$base"
cd "$base"
archive=ffmpeg-2e805fa820.tar.gz
if ! test -f "$archive"; then
    curl --fail --location --proto '=https' --proto-redir '=https' -o "$archive" https://codeload.github.com/FFmpeg/FFmpeg/tar.gz/2e805fa820
fi
echo "f69e046d04ca9f35d219818be58025ff5566d91aa994a9a34e6a05396303f8e6  $archive" | sha256sum -c -
if ! test -e src-layout; then
    staging=$(mktemp -d)
    tar -xzf "$archive" --strip-components=1 -C "$staging"
    (cd "$staging"; patch --batch -p1 < "$work/native/ffmpeg.patch")
    mv "$staging" src-layout
    cp "$work/native/ffmpeg.patch" applied.patch
fi
cmp applied.patch "$work/native/ffmpeg.patch" || { echo "Patch changed. Use a fresh build directory." >&2; exit 1; }
cp "$work/native/layout.inc" src-layout/libavfilter/
mkdir -p "$base/$mode" "$base/sdk/lib/pkgconfig" "$base/sdk/include"
prefix="$base/sdk"
if [[ "$ffmpeg" == ffmpeg.exe ]]; then
    prefix=$(cygpath -m "$prefix")
else
    export LD_LIBRARY_PATH="$prefix/lib${LD_LIBRARY_PATH:+:$LD_LIBRARY_PATH}"
fi
cp "$work/include/liblayout.h" "$base/sdk/include/"
cp "$work/target/release/$artifact" "$base/sdk/lib/$library"
export PKG_CONFIG_PATH="$base/sdk/lib/pkgconfig${PKG_CONFIG_PATH:+:$PKG_CONFIG_PATH}"
cat > "$base/sdk/lib/pkgconfig/liblayout.pc" <<EOF
Name: liblayout
Description: Video layout compiler
Version: 0.1.0
Cflags: -I$prefix/include
Libs: -L$prefix/lib -llayout
EOF
cd "$base/$mode"
pkg-config --libs --cflags liblayout
flags=(--disable-autodetect
    --disable-doc
    --disable-ffplay
    --disable-ffprobe
    --disable-network
    --disable-everything
    --enable-ffmpeg
    --enable-vulkan
    --enable-libplacebo
    --enable-protocol=file,pipe,fd
    --enable-indev=lavfi
    --enable-muxer=framecrc,null,rawvideo
    --enable-demuxer=image2,rawvideo,png_pipe
    --enable-decoder=rawvideo,wrapped_avframe,png,pcm_s16le
    --enable-encoder=rawvideo,wrapped_avframe,png,pcm_s16le
    --enable-parser=png
    --enable-filter=libplacebo_scene,libplacebo,crop,hflip,scale,null,color,drawbox,format,split,asplit,aresample,aformat,anull,sine,testsrc2,testsrc,setpts,setsar,settb,trim,fps,showinfo,sendcmd,hwupload,hwdownload
    --enable-zlib)
case "$mode" in
    native|disabled)
        flags+=(--disable-debug
            --enable-muxer=framemd5,mp4,matroska,image2,wav
            --enable-demuxer=mov,matroska,wav
            --enable-decoder=h264,hevc,mpeg4,mjpeg,aac,ffv1,opus
            --enable-encoder=mpeg4,aac,ffv1
            --enable-parser=h264,hevc,mpeg4video,aac) ;;
    asan|control)
        # Exercise the C paths, including the historical reference graphs.
        flags+=(--disable-asm --enable-filter=pad,xstack,hstack)
        if [[ "$mode" == asan ]]; then
            flags+=(--toolchain=clang-asan --disable-stripping --enable-debug=1)
        else
            flags+=(--cc=clang --disable-debug)
        fi ;;
esac
if [[ "$mode" == native ]]; then
    flags+=(--enable-libx264 --enable-encoder=libx264 --enable-gpl)
fi
if [[ "$mode" == native || "$mode" == asan ]]; then
    flags+=(--enable-liblayout --enable-filter=layout)
fi
"$base/src-layout/configure" "${flags[@]}"
grep -qx '#define CONFIG_LIBPLACEBO_SCENE_FILTER 1' config_components.h
if [[ "$mode" == native || "$mode" == asan ]]; then
    grep -qx '#define CONFIG_LAYOUT_FILTER 1' config_components.h
    cp "$base/sdk/lib/$library" .
else
    grep -qx '#define CONFIG_LAYOUT_FILTER 0' config_components.h
fi
make -j"${JOBS:-6}" "$ffmpeg"
if [[ "$mode" == asan ]]; then
    # layout.inc is compiled into this object. Check the actual instrumentation.
    nm=nm
    if [[ ${MSYSTEM:-} == CLANG64 ]]; then nm=llvm-nm; fi
    "$nm" -u libavfilter/vf_libplacebo.o > asan-symbols.txt
    grep -Eq '__asan_report_(load|store)' asan-symbols.txt || {
        echo "Missing ASan instrumentation in vf_libplacebo.o" >&2; exit 1;
    }
fi
"./$ffmpeg" -hide_banner -filters | grep -E ' layout |libplacebo_scene'
