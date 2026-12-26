# liblayout

FFmpeg の映像入力を Grid や Flex で配置し、出力 PTS に合わせて動かす。HTML/CSS の限定構文と構造化 JSON を同じ Rust コンパイラで処理する。配置計算は Taffy、文字組みは Parley、グリフ描画は Swash、映像合成は libplacebo が担当する。

| 使い方 | 必要なもの | 選ぶ目安 |
|---|---|---|
| `layout compile` → `libplacebo_scene` | CLI と対応する FFmpeg | JSON を検査・配布して複数回使う |
| `layout` フィルター | 専用ビルドと liblayout DLL | crop 後の寸法や SAR を自動で使う。文字を含めて単一グラフで処理する |

どちらも合成時に Vulkan が必要。コンパイルだけなら GPU は不要。通常の FFmpeg に DLL を置くだけでは `layout` は登録されない。専用ビルドはネットワーク無効、コーデックやフィルターを限定したローカル検証版。既存の FFmpeg と PATH は変更しない。

## まず試す

プロジェクトルートの PowerShell で実行する。検証用バイナリは `dist/bin` にある。`dist` がない場合は下のビルド手順を参照。

```powershell
$native = ".\dist\bin\ffmpeg.exe"
$layout = ".\dist\bin\layout.exe"
& $native -hide_banner -filters | Select-String ' layout |libplacebo_scene'
& $native -f lavfi -i testsrc2=s=480x360:r=25:d=3 -f lavfi -i testsrc2=s=360x640:r=25:d=3 -filter_complex "[0:v][1:v]layout=w=960:h=540:fps=25:/scene=examples/title.html[v]" -map "[v]" -c:v libx264 -pix_fmt yuv420p title.mp4
```

[日本語タイトル](examples/title.html) が400 ms で現れる。`/scene=` の先頭のスラッシュは FFmpeg にファイルの内容を読み込ませる指定。`w`、`h` は整数、`fps` は整数または `30000/1001` のような分数で指定する。

### 既存ビルドを使う

`ffmpeg -hide_banner -filters` で `libplacebo_scene` の有無を確認する。検証した Gyan 版と取得時のハッシュは [実機検証記録](research/README.md) にある。この環境の PATH 上の FFmpeg 8.1.1 では利用できない。

```powershell
$ff = "$env:LOCALAPPDATA\liblayout\tools\ffmpeg-2026-12-24-git-2e805fa820-full_build\bin\ffmpeg.exe"
& $layout compile examples/resize.html --size 960x540 --fps 25 -o resize.json
& $ff -f lavfi -i color=red:s=480x360:r=25:d=1 -f lavfi -i color=blue:s=360x640:r=25:d=1 -filter_complex "[0:v][1:v]libplacebo_scene=w=960:h=540:fps=25:/scene=resize.json[v]" -map "[v]" -c:v libx264 -pix_fmt yuv420p resize.mp4
```

[列幅のアニメーション](examples/resize.html) では赤と青の境界が 640 → 560 → 480 px と移動する。CLI とフィルターの出力寸法、fps、入力順を合わせる。CLI は診断を標準エラーに書く。文字がない場合は `-o` を省くと標準出力に Scene JSON が出る。

### 実素材と音声を使う

```powershell
& $native -i slides.mp4 -i camera.mp4 -filter_complex "[0:v]crop=480:360[a];[1:v]hflip[b];[a][b]layout=w=960:h=540:fps=25:/scene=examples/grid.html[c];[c]scale=480:270[out]" -map "[out]" -map "0:a?" -c:v libx264 -c:a aac output.mp4
```

入力の宣言順が映像パッド順になる。`input="slide"` は文書内の識別子。FFmpeg のラベルとの対応はグラフを組む人が決める。`aspect-ratio:auto` は上流の実効寸法を参照する。CLI では `--input slide=480x360@4/3` のように同じ処理後の値を渡す。音声は個別にマップする。

### 文字付き JSON を渡す

```powershell
& $layout compile examples/title.html --size 960x540 --fps 25 -o title.json
& $ff -f lavfi -i color=red:s=480x360:r=25:d=1 -f lavfi -i color=blue:s=360x640:r=25:d=1 -loop 1 -framerate 25 -t 1 -i title.text0.png -filter_complex "[0:v][1:v][2:v]libplacebo_scene=w=960:h=540:fps=25:/scene=title.json[v]" -map "[v]" -c:v libx264 -pix_fmt yuv420p labels.mp4
```

文字は透過 PNG を映像の後に宣言順で追加する。JSON と一緒に配布し、ループ画像は必ず `-t` 等で終端を指定する。PNG は上書きしないため、再生成時には別の出力名を選ぶ。ネイティブ版は文字を初回にアップロードし、実映像の終了に合わせて出力を止める。文字の形と行送りはインストール済みフォントに依存する。

### 表示中に配置を変える

```powershell
"0.4 layout@stage order 1|0;`n0.8 layout@stage order 0|1;" | Set-Content -Encoding ascii order.txt
& $native -f lavfi -i color=red:s=480x360:r=25:d=2 -f lavfi -i color=blue:s=360x640:r=25:d=2 -filter_complex "[0:v][1:v]layout@stage=w=960:h=540:fps=25:/scene=examples/resize.html,sendcmd=f=order.txt[v]" -map "[v]" -c:v libx264 order.mp4
```

`order` は各映像入力に割り当てる枠番号を0始まりで指定する。全番号を1回ずつ含める。入力の時刻、fit、重なり順、文字はそのまま。後段の `sendcmd` が発行した変更は次の合成から有効。動的なパッド追加や任意の文書の再読み込みには対応していない。

## 文書の書き方

- [Grid](examples/grid.html)、[同等の構造化 JSON](examples/grid.json)、[Flex](examples/flex.html)、[キーフレーム](examples/resize.html)、[文字](examples/title.html) を参照。構造化 JSON はコンパイラの入力形式で、出力の Scene JSON とはスキーマが異なる。
- UTF-8、整形式の XML 断片。`style` とルート要素1つ。`main`、`section`、`div` に `video` や `h1`、`h2`、`p`、`span`、`text` を入れる。映像には一意の `input` 属性を付ける。タグは閉じる。スクリプト、外部メディア取得、任意の HTML には対応しない。
- セレクターは単一のタグ、`.class`、`#id`、`*`、そのカンマ区切り。インライン指定と `@media (orientation: portrait)` / `landscape` に対応。正方形は portrait。親からの文字スタイル継承はない。ブラウザと完全な互換性はない。
- `display:grid` / `flex` / `block`、行列、整数 repeat、gap、padding、margin、配置、寸法、`aspect-ratio`、`object-fit`、`z-index`、`opacity`、translate を扱う。`flex` の省略形は数値一つ。文字は `font-family`、`font-size`、`color`。詳細は [プロパティ実装](src/style.rs)。キャンバス外、面積ゼロ、アニメーション中の文字枠のサイズ変更はエラー。
- `animation: 名前 400ms ease-out`。0〜100% の整数キーフレーム、先頭・末尾必須。複数要素では時間、イージング、キー位置をそろえる。各キーで配置を計算して矩形の端点を補間する。静的な配置計算は1回。文字画像は1層1枚。`start` と `stop` は出力時刻、映像の `seek` は素材内時刻。秒、ms、フレーム番号（例 `12f`）、分数を指定できる。入力ごとの PTS が0から始まる単一グラフを推奨する。

## ビルドと検証

Windows x64、Visual Studio C++ Build Tools、Rust MSVC（実測 1.101）、システムの日本語フォントを使用。CLI と DLL は PowerShell で `cargo build --release --locked`。ネイティブ版は続けて MSYS2 UCRT64 のプロジェクトルートで実行する。

```bash
pacman -S --needed make patch diffutils nasm curl tar mingw-w64-ucrt-x86_64-{gcc,pkgconf,libplacebo,vulkan-headers,vulkan-loader,libx264,zlib}
bash native/build.sh
bash native/build.sh disabled
bash native/package.sh
```

[ビルドスクリプト](native/build.sh) は FFmpeg `2e805fa820` のアーカイブを SHA-256 で検証し、[パッチ](native/ffmpeg.patch) と [フィルター本体](native/layout.inc) を組み込む。`--enable-liblayout` と `libplacebo_scene` が必要。DLL のみ入れ替えても新規フィルターは増えない。MSYS2 パッケージのバージョンは固定していない。

### Linux x86_64 での準備

glibc 環境で rustup の既定ツールチェーンを stable にして実行する。Debian 系では次の手順で通常テスト、ASan、Miri、TSan、ファジングを実行できる。FFmpeg と GPU は不要。通常テストのみなら nightly、Clang、libclang-rt-dev は省略できる。

```sh
sudo apt-get update
sudo apt-get install -y build-essential fontconfig fonts-dejavu-core fonts-noto-cjk clang libclang-rt-dev
rustup toolchain install stable --profile minimal --component clippy,rustfmt
rustup toolchain install nightly --profile minimal --component miri,rust-src
cargo layout-check --sanitize --miri --tsan
cargo layout-fuzz --asan --runs 10000
```

[CI](.github/workflows/tests.yml) は Linux で Rust の検査を行い、Linux と Windows の両方で FFmpeg をビルドして統合テストを実行する。Windows では `cargo layout-check --sanitize --miri` を使う。既存の nightly には `rustup component add --toolchain nightly miri rust-src` で追加できる。Windows の ASan には Visual Studio Installer の C++ AddressSanitizer と Rust nightly が必要。ファジングには C++ の libFuzzer も追加する。

### テスト

テストは Rust と Cargo で実行する。リポジトリのルートで `cargo test --locked` を実行すれば、GPU や FFmpeg がない環境でも通常テスト、CLI、共有ライブラリ（DLL / .so）の C ABI、PBT、DST を確認できる。文字のテストには日本語フォントが必要。この PC では `.\dist\bin\layout-check.exe` でローカルの Rust を使って一括検証できる。

| コマンド | 内容 |
|---|---|
| `cargo test --locked` | 通常30件。外部の映像環境が必要な7件は既定で除外 |
| `cargo layout-check` | fmt、Clippy、デバッグとリリースの通常テスト |
| `cargo layout-sanitize` | [ASan](SECURITY.md#サニタイザー) 付きで通常30件を再実行。Linux はリークも検査 |
| `cargo layout-check --sanitize` | fmt、Clippy、デバッグ、リリース、ASan の一括実行 |
| `cargo layout-miri` | FFI、並行処理、[Taffy の寸法表現](vendor/README.md) を含む6件を Miri の厳格モードで検査（Windows / Linux） |
| `cargo layout-tsan` | 標準ライブラリも含めて ThreadSanitizer で再ビルドし、実スレッドのテストを実行（Linux） |
| `cargo layout-native` | FFmpeg の C 側を ASan で計装してビルドし、機能無効版も使って統合4件・参照3件を実行 |
| `cargo gpu-test` | FFmpeg 統合テスト4件。直近の共有ライブラリを一時ディレクトリに置いて実行 |
| `cargo reference-test` | 手書きグラフと画素の参照テスト3件 |
| `cargo layout-check --gpu --audit` | 通常チェック、FFmpeg 関連7件と RustSec 監査。監査には `cargo install cargo-audit --locked` が必要 |
| `cargo layout-fuzz --runs 25000` | [文書と配置変更のファジング](SECURITY.md#ファジング)。通常テストとは独立 |
| `cargo layout-fuzz --asan --runs 10000` | 文書、配置変更を ASan 付きで各1万回 |
| `cargo layout-bench` | [計測](tools/bench.rs)。2・4・9入力で比較。Windows はピーク working set、Linux は /proc の VmHWM を10 ms 間隔で観測 |

- [PBT](tests/properties.rs) は proptest で Grid の境界、HTML と JSON の一致、有理数時刻、等価な SAR を検査する。試行数は `PROPTEST_CASES`、乱数シードは `PROPTEST_RNG_SEED` で設定する。縮小されたケースのシードは [回帰用ファイル](tests/properties.regressions) に残る。
- [DST](src/ffi/simulation.rs) は3つの独立した文書を仮想時計上で交互に操作する。既定の32シードで各90イベントを実行し、各操作後に全ハンドルの状態を照合する。失敗時は表示された整数を環境変数 `LAYOUT_DST_SEED` に指定し、`cargo test --locked --lib ffi::simulation` で再現する。別の `concurrent_clients` テストでは4スレッドが各16回、独立したハンドルで生成・コンパイル・失敗・復旧・破棄を繰り返す。GPU の同期は検証範囲外。
- `LAYOUT_FFMPEG` は `libplacebo_scene` 対応版（Windows では Gyan 版）、`LAYOUT_NATIVE` は専用版、`LAYOUT_DISABLED` は機能無効版、`LAYOUT_REFERENCE` は比較用 FFmpeg の実行ファイルを指定する。無効版の依存 DLL の場所は `LAYOUT_UCRT_BIN`。この PC では既定値で動作する。新規ビルドの場合は `LAYOUT_DISABLED` を `build/disabled/ffmpeg.exe` に設定する。ネイティブ C コード変更後は先に FFmpeg を再ビルドする。

#### ネイティブフィルターと AddressSanitizer

[専用ランナー](tools/native.rs) は `cargo layout-native` で起動する。FFmpeg のソースを SHA-256 で照合し、`build/asan` に Clang ASan 付きの `layout` 有効版、`build/control` に無効版を作成する。後者は既存フィルターの比較にも使う。どちらもテスト用の最小構成で、配布用の `dist` を使わない。

Clang と compiler-rt、Vulkan、libplacebo（compositor API 付き 7.386.0 以上）、zlib、make、patch、pkg-config、curl、tar と日本語フォントが必要。Linux では物理 GPU または Mesa Lavapipe を利用できる。[CI 設定](.github/workflows/tests.yml) に両 OS の依存パッケージを記載している。

```sh
# Linux + Lavapipe
export LAYOUT_VULKAN_DEVICE=0
export VK_DRIVER_FILES="$(find /usr/share/vulkan/icd.d -name 'lvp_icd*.json' -print -quit)"
cargo layout-native
```

Windows は MSYS2 **CLANG64** のシェルで Rust MSVC の Cargo を PATH に含めて実行する。通常配布用の UCRT64 とはコンパイラと ASan ランタイムが異なる。

```sh
export LAYOUT_BASH="$(cygpath -am /usr/bin/bash.exe)"
export VK_DRIVER_FILES="$(cygpath -am /clang64/share/vulkan/icd.d/lvp_icd.x86_64.json)"
export LAYOUT_VULKAN_DEVICE=0
cargo layout-native
```

実機 GPU を自動選択する場合は `VK_DRIVER_FILES` と `LAYOUT_VULKAN_DEVICE` を省略する。並列ビルド数は `JOBS` で指定できる。

#### Linux での FFmpeg 統合テスト（任意）

`native/build.sh` で専用版と機能無効版をビルドする。Vulkan ヘッダーとローダー、libplacebo 7.386.0 以上で compositor API を備えた開発パッケージ、x264、zlib、pkg-config、nasm、patch、curl が必要。Debian 13 標準の libplacebo 7.349.0 は条件を満たさない。ビルド前に `pkg-config --modversion libplacebo` で確認する。

```sh
cargo build --release --locked
bash native/build.sh
bash native/build.sh disabled
export LAYOUT_FFMPEG="$PWD/build/disabled/ffmpeg"
cargo gpu-test
cargo reference-test
LD_LIBRARY_PATH="$PWD/build/sdk/lib${LD_LIBRARY_PATH:+:$LD_LIBRARY_PATH}" cargo layout-bench
```

上の最小構成は機能無効版を Scene の比較にも使う。独立した比較には `LAYOUT_FFMPEG` に別の `libplacebo_scene` 対応版を指定する。`cargo reference-test` の従来グラフ用には `scale=...:reset_sar=1`、`xstack`、`libplacebo` を使えるフルビルドを PATH 上に用意するか、`LAYOUT_REFERENCE` に指定する。ヘッドレス環境では Mesa の Lavapipe などを用意し、各コマンドの前に `export LAYOUT_VULKAN_DEVICE=0` でデバイス番号を指定できる。通常の自動選択では変数を設定しない。

[安全性と入力制限](SECURITY.md)・[計画と合格条件](PLAN.md)・[測定結果](research/RESULTS.md)

## 配布について

`dist` はローカルテスト用。Python 3 で実行する `native/licenses.py` が Rust 依存の申告ライセンスと同梱通知を、`native/package.sh` が MSYS2 パッケージ情報と取得可能な通知を `dist/licenses` に保存する。専用 FFmpeg は `--enable-gpl --enable-libx264` を含む。liblayout は [MIT](LICENSE)。FFmpeg と各依存のライセンスは個別に確認する。外部配布の前に、各依存の条件と著作権表示、x264 を含む対応ソースの提供方法を確認する。
