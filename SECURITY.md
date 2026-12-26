# liblayout の安全性と検証範囲

この版はローカル検証用。文書はデータとして扱う。FFmpeg の引数、ファイル名、出力先、書き込み可能なディレクトリの管理、インストール済みフォント、DLL、映像素材、GPU ドライバーは呼び出し側の管理範囲に置く。

## 入力の境界

- [パーサー](src/document.rs) は UTF-8 の XML 断片と型付き JSON を読む。外部リソースの取得、スクリプト実行、ファイル名の解決、CSS からの FFmpeg 式の生成は行わない。DTD を無効にし、利用する要素、属性、CSS プロパティを限定する。文書の値をシェルコマンドやフィルター文字列へ連結しない。
- [制限](src/limits.rs) は処理段階ごとに適用する。入力 1 MiB、深さ12、要素256、映像と文字の合計64層。XML のパーサーノード数は1024。CSS はセレクター512個、展開後のルール約1 MiB、1ブロック48属性、値2048バイト、Grid の明示的な各軸128トラックまで。
- キーフレームは1組64点まで。ノード数と時点数の積は2048まで。文字は1層4096バイト、全体8192バイト、時点数との積32768まで。フォントは1〜192 px、生成画像は合計8,388,608画素まで。キャンバスは各辺16384以下、合計67,108,864画素以下。出力は1〜240 fps。時刻は0〜86400秒。先頭に少なくとも1つの映像が必要。
- CLI は上限を1バイト超えた時点で読み取りを止める。JSON は同じディレクトリの一時ファイルから置換する。文字画像は既存ファイルを上書きしない。複数画像の保存途中で入出力エラーが起きると、新規画像が残る場合がある。ジョブごとに専用の空ディレクトリを用意する。
- ネイティブ版の `/scene=` は FFmpeg が先にファイルを読み込む。フィルターはバイト数と UTF-8 を検証し、途中の NUL も拒否する。FFmpeg が読み込む前の確保量は制御できない。外部から受け付ける場合は先に受信サイズを制限し、検証済みバイト列を専用のローカルファイルに保存する。パスや URL をそのまま渡さない。

## C と Rust の境界

[公開ヘッダー](include/liblayout.h) と [実装](src/ffi.rs) を対にして更新する。ABI は開発中で互換性を保証しない。ABI 番号の相違、NULL、個数不一致、不正な寸法・SAR をエラーにする。エラーの出力先があれば UTF-8 の文字境界で切り、終端 NUL を書く。解析とコンパイル中の Rust panic は境界で捕捉する。メモリ枯渇、スタック枯渇、プロセスの abort、無効な C ポインターからの回復は保証できない。

- 同じハンドルを同時に操作しない。呼び出し元が読み書き可能な長さ、アラインメント、有効期間、非重複を保証する。`ll_destroy(NULL)` は何もしない。有効なハンドルの破棄は一度だけ。
- JSON と RGBA の所有者は Rust。次の `ll_compile` の呼び出し開始時点で成功・失敗にかかわらず古いビューは失効する。C 側で解放せず、必要ならコピーする。
- [フィルター](native/layout.inc) が文字画像を AVFrame にコピーし、合成用のテクスチャを保持する。入力数の変更は受け付けない。`order` は全番号を検証してからロック内で入れ替え、失敗時は従来の対応を維持する。

## サニタイザー

`cargo layout-sanitize` は [Rust ランナー](tools/sanitize.rs) から rustup の nightly を起動し、`-Zsanitizer=address` で Rust 本体、依存クレート、CLI、C ABI 用の共有ライブラリ、テストをビルドする。`cargo layout-check --sanitize` では通常のデバッグ・リリース試験にこの検査を追加する。対象は x86_64 Windows MSVC と x86_64 Linux GNU。`rustup toolchain install nightly --profile minimal` で準備する。

- [共通設定](tools/asan.rs) は子プロセスのみに渡し、生成物は `target/sanitize` に分離する。ABI テスト内の Cargo にも同じターゲットと計装設定を渡す。Linux ではテスト実行ファイルから ASan シンボルを公開し、動的ロードする .so と共有する。
- エラー検出時は異常終了する。Linux では `detect_leaks=1` も設定する。Windows では Visual Studio C++ AddressSanitizer の DLL を自動探索する。Windows のリーク検査は含まない。
- `cargo layout-sanitize` では FFmpeg の C コード、外部のシステムライブラリ、ビルド済み Rust 標準ライブラリ、GPU ドライバーの再計装は行わない。`--gpu` を併用した場合も、FFmpeg 統合テストは通常ビルドで別途動く。

### FFmpeg の C コード

`cargo layout-native` は `--toolchain=clang-asan` で FFmpeg をビルドし、`layout.inc` を取り込んだ `vf_libplacebo.o` が実際に ASan で計装されたかを検査する。アセンブリは無効にし、C の処理経路を検査する。Rust の共有ライブラリは通常のリリース版を読み込み、Rust 側の ASan 検査は別プロセスで行う。libplacebo や GPU ドライバーは計装対象外。

メモリエラー発生時は終了コード86で停止する。異常入力の拒否を期待するテストもサニタイザーの診断があれば失敗する。Linux ではリーク検出も有効にする。CI は Mesa Lavapipe を明示的に選択する。

### Miri と ThreadSanitizer

`rustup component add --toolchain nightly miri rust-src` で準備する。両方とも [FFI 実装](src/ffi.rs) と [寸法表現の回帰テスト](src/style.rs) を含むライブラリ内の6件を実行する。外部 FFmpeg や動的ロードの検査は含まない。

- `cargo layout-miri` は Windows と Linux で全6件を `-Zmiri-strict-provenance` 付きで実行する。[シミュレーションと並行テスト](src/ffi/simulation.rs) も同じ設定で実行する。Miri の実行量は DST 1シードと2スレッド各1回に絞る。
- [修正版の Taffy 0.17.0（`370b0c9`）](https://github.com/yashikota/taffy/commit/370b0c9d5ae62f074364fcb2b237c3a39f44f65c) の64ビット版は、数値・タグと実ポインタを区別する。整数で表した寸法には [`without_provenance`](https://doc.rust-lang.org/std/ptr/fn.without_provenance.html) を使い、実ポインタを受け取る `calc()` の経路では元の割り当てとの関連を保つ。
- `cargo layout-tsan` は Linux x86_64 GNU で `-Zsanitizer=thread -Zbuild-std` を使う。実スレッドごとに異なるハンドルを所有し、各操作後に他の文書の状態が混入していないか調べる。同じハンドルの同時操作は ABI の対象外。
- 一部のコンテナでは TSan の予約領域とランダムなメモリ配置が衝突する。テスト開始前にこの専用の致命的エラーで停止した場合のみ最大32回再起動する。ASLR 設定は変更しない。競合の報告やテスト失敗はその場で失敗扱いにする。

## ファジング

プロジェクトルートで [Rust ランナー](fuzz/runner.rs) を使う。[検査本体](fuzz/target.rs) は Rust で実装し、カバレッジを使った入力生成には libFuzzer をリンクする。Windows x64 は Rust stable MSVC、Visual Studio C++ の libFuzzer と Windows SDK、Linux x86_64 は Clang と同じ版の compiler-rt（libclang-rt-dev）が必要。

```sh
cargo layout-fuzz
cargo layout-fuzz --asan --runs 10000
cargo layout-fuzz document --runs 25000 --seed 42
cargo layout-fuzz order --replay fuzz/seeds/order/swap
```

- 既定は各10,000回。`document` は HTML・CSS と JSON の解析、配置計算、C ABI の診断領域、画像、再コンパイル、解放を検査する。生成文書は最大8 KiB。ファジング用のビルドは panic で停止する。
- `order` は1バイト目で入力数を表し、残りのバイト列を [フィルターと共通の処理](src/ffi.rs) に渡す。独立した参照パーサーと比較し、成功時の全スロットと失敗時のバッファ不変性を確認する。
- 生成入力は `target/fuzz/corpus/<対象>` に保存して再利用する。`target/fuzz/artifacts/<対象>` に保存された入力は `--replay` に渡す。既存のコーパスが変われば、同じシードでも探索順は変わり得る。
- `--asan` は両ターゲットと `--replay` で利用できる。省略時は stable でカバレッジのみ計装する。MSVC では起動時に任意の `__sanitizer_*` フックが見つからない旨の警告が出る場合がある。実行件数と終了コードを確認する。

## リリース前の確認

[実行手順](README.md) に従い、警告をエラーにした Clippy、デバッグとリリースの Rust テスト、DLL の C ABI テスト、FFmpeg の有効・無効ビルド、GPU 回帰テスト、`cargo audit --deny warnings` を実行する。監査の対象は Rust のロックファイル。MSYS2 の DLL、FFmpeg、GPU ドライバーは対象外。

不特定ユーザー向けサービスでは別プロセス・最小権限、ネットワークとファイルアクセスの制限、実時間・メモリ・出力フレーム数の上限をホストで設定する。文書の制限だけでプロセス全体を隔離することはできない。各 OS・GPU での長時間試験、第三者による監査は公開前の課題として残る。
