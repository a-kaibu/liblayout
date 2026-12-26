# liblayout C SDK

Each release archive includes the `layout` CLI, `include/liblayout.h`, a C client in `examples/sdk.c`, and both library variants. Choose the archive matching your OS and CPU (x86_64 or ARM64). The C API compiles scenes. Rendering still requires FFmpeg.

| Platform | Shared library | Static library |
| --- | --- | --- |
| Linux (glibc) | `lib/liblayout.so` | `lib/liblayout.a` |
| macOS | `lib/liblayout.dylib` | `lib/liblayout.a` |
| Windows (MSVC) | `bin/liblayout.dll` with `lib/liblayout.lib` | `lib/liblayout_static.lib` |

## Link the example

Run these commands from the extracted directory. Static linking bundles liblayout and its Rust dependencies. System libraries and fonts are still required. The target-specific linker arguments in `lib/native-static-libs.txt` come from `rustc`. Keep their order and repetitions.

On Linux and macOS, use a POSIX shell with a C compiler. On Linux, install Fontconfig development files for static linking.

```sh
cc -Iinclude examples/sdk.c -Llib -llayout -Wl,-rpath,"$PWD/lib" -o shared-client
cc -Iinclude examples/sdk.c lib/liblayout.a $(cat lib/native-static-libs.txt) -o static-client
./shared-client
./static-client
```

On Windows, use a Visual Studio Developer Command Prompt for the target architecture. Place the shared client next to the DLL.

```bat
cl /MD /Iinclude examples\sdk.c /Fe:bin\shared-client.exe /link lib\liblayout.lib
cl /MD /Iinclude examples\sdk.c /Fe:static-client.exe /link lib\liblayout_static.lib @lib\native-static-libs.txt
bin\shared-client.exe
static-client.exe
```

Both commands should print a scene with one video input. Follow the lifetime and buffer rules documented in `liblayout.h`.

## Rebuild from source

Check out the commit in `REVISION`. Match the host, Rust toolchain, system tools and compression versions recorded in `BUILD-INFO.json`. Use a native Rust toolchain, Git, Python 3 and a C toolchain. Linux also needs pkg-config and Fontconfig development files. For example, from the source root on x86_64 Linux run the following commands.

```sh
rustup toolchain install 1.101.0 --profile minimal
RUSTUP_TOOLCHAIN=1.101.0 python3 native/release.py x86_64-unknown-linux-gnu --verify
```

Release CI checks the extracted CLI and both C link modes. It builds again in an empty Cargo target directory and requires identical SHA-256 hashes of the complete archives. This checks reproducibility on one runner. Hosted runner images, system SDKs and compilers may change between runs. Verify downloaded archives against `SHA256SUMS`.
