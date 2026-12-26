# 実装と検証の記録

2026-12-26、Windows x64、NVIDIA GeForce RTX 3060 Ti。Gyan git full `2e805fa820` と、同じコミットから MSYS2 UCRT64、GCC 16.2、libplacebo 7.387.0 で生成したネイティブ有効版・無効版を使用した。Rust は 1.101.0 MSVC。再現方法は [README](../README.md) を参照。

## 合格条件の確認

| 検査 | 観測した結果 |
|---|---|
| [Rust](../tests/compiler.rs) | HTML と構造化 JSON の両方から基準 JSON を生成。横・縦・正方形、ネスト、端数の共有境界、SAR、時間、CSS の優先順、日本語の折り返しを確認 |
| [入力制限](../tests/security.rs) | サイズ、深さ、展開量、数値、禁止要素、既存ファイル保護、259種類の Grid 寸法を検証。Rust は [FFI 内部の panic 捕捉と UTF-8 境界テスト](../src/ffi.rs) を含めて[CLI](../tests/cli.rs)、[PBT](../tests/properties.rs)、[DST](../src/ffi/simulation.rs)、DLL 境界を合わせて計27件がデバッグ、リリースの両方で成功。fmt と Clippy も合格 |
| [C ABI](../tests/abi.rs) | Rust の libloading から MSVC 版 DLL を使用。500回の生成・再コンパイル・破棄、失敗後のビュー無効化、NULL、幅・SAR のゼロ値、ABI 番号、短いエラー領域、画像の範囲を検査 |
| [GPU 統合](../tests/e2e.rs) | 3ビルドで手書きと生成した Grid の framecrc が一致。960×540、SAR 1:1、時間基準 1/25、PTS 0〜24。専用ビルド内で JSON とネイティブの2・3・4入力を比較。crop、hflip、scale と音声のチェックサムも一致 |
| 時刻と動き | 400 ms の線形補間で境界が 640 → 560 → 480 px。25 fps でフレーム 0、5、10、30000/1001 で 0、6、12。ease-out では中間の移動量が増えた |
| 終端 | 25 fps、主映像1秒、カメラ0.6秒を200 ms 遅延。カメラ表示前と終了後の非表示を確認し、全体は25枚。主映像の PTS を5枚ごとに1目盛りずらした場合は30枚。どちらも2方式の framecrc が一致 |
| 実効寸法と文字 | 640×360 を 480×360 に crop、SAR を4:3にして高さ180の枠が幅320に。PNG とネイティブそれぞれで、冒頭は文字が透明、12枚目以降の検査位置では明るい文字を検出。フォントや色変換の差を許すため文字の判定は画素の閾値 |
| 動的変更と失敗処理 | `order` の入れ替え・重複拒否・復元を色で検査。FFmpeg の解析段階・配置段階の失敗、NUL、不正 UTF-8 と 1 MiB 超過を診断と終了コードで検査。無効版では `layout` が未登録で既存フィルターは動作 |
| 実ファイル | `dist/demo.mp4` は H.264、960×540、25 fps、75枚、3秒。FFprobe でメタデータと、先頭から1秒の静止画で文字を確認 |

静的なグラフで確認した結果。複数のフィルターグラフに分けた場合の終端差は [工程0](README.md) に残した。異なるドライバー間のビット一致や無制限の VFR 素材には一般化しない。

## Rust のテストへの移行

通常27件、FFmpeg 統合4件、[参照テスト](../tests/probes.rs) 3件が成功。PBT を各4,096件、乱数シード42で実行したところ、幅491 px、12列、padding 31 px、gap 22 px の中央境界で丸めにより隙間が1 px 広がった。軸ごとに半画素の丸め誤差を補正し、行と列の両方に固定の回帰テストを追加した。修正後に同じ16,384ケースが通った。DST は32通りの操作順に加え、シード17の個別再現を確認した。Rust 版 libFuzzer は文書と配置コマンドを各25,000回実行した。

## Windows と Linux での検証

Windows x64 MSVC と Docker 上の Debian x86_64 GNU で実行した。Rust は Windows が 1.101.0、Linux が 1.100.1。サニタイザーには両方とも nightly `6f5af70d5` を使った。

- 配置変更バッファと並行クライアントのテストを追加し、通常テストは27件から29件になった。両 OS でデバッグ、リリース、ASan の各29件、fmt、Clippy を通過した。
- 初回は Taffy の `CompactLength` の整数からポインタへのキャストで Miri が停止した。下記のローカル修正で対応した。
- Linux で Rust 標準ライブラリも計装した TSan の5件が成功。実スレッドのテストでは4つの独立したクライアントが各16回文書を作成・破棄した。コンテナでは TSan の起動前にメモリ配置の衝突があり、最終試行では5回の再起動後に実行できた。ASLR の変更や競合報告の抑制は行っていない。
- ASan 付き libFuzzer で文書と配置変更を各10,000回、stable で各1,000回実行した。Windows の DLL と CLI、ABI テスト、ファザーで ASan ランタイムのロードを確認。Linux では ABI テスト内のランタイムから .so の ASan シンボルを解決した。
- Linux でテストごとに .so をアンロードすると、Fontconfig の確保分282バイトが LeakSanitizer に報告された。FFmpeg と同じくプロセス中に共有ライブラリを一度だけロードし、文書単位の生成と破棄を反復した。リーク検出は有効のまま。動的ライブラリを何度もアンロードする使い方は確認対象外。
- 両 OS で FFmpeg 統合4件、参照3件が成功。Linux では FFmpeg `2e805fa820` の未改変版、専用版、機能無効版、libplacebo 7.387.0 を使用。従来グラフは Debian の FFmpeg 9.1。Vulkan は Mesa の Lavapipe（`LAYOUT_VULKAN_DEVICE=0`）で、物理 GPU のベンチマークとは分けて扱う。Linux のベンチマークも2・4・9入力の両方式で完走した。

### Taffy と Miri の厳格モード

Taffy 0.17.0 の64ビット版では `CompactLengthInner::from_val` が数値とタグを整数からポインタに変換していた。元の配布物を独立したビルド先で試すと、タグだけを格納する `from_tag` でも `-Zmiri-strict-provenance` による停止を再現できた。この警告だけから不正なメモリアクセスが起きたとは判断できない。

[ローカル修正](../vendor/README.md) 後、Windows で Taffy の `style::compact_length` テスト10件が同じ厳格モードで成功した。serde の復元、実ポインタの取り出しと読み出しも含む。liblayout には [寸法とポインタの回帰テスト](../src/style.rs) を追加。`cargo layout-miri` は Windows と Linux で全6件を一度に厳格モードで実行し、警告・除外・失敗はいずれも0件だった。通常テストは30件になり、Windows でデバッグ・リリース・ASan、Linux でデバッグの全件が成功した。

## 計測

[Rust ベンチマーク](../tools/bench.rs) と [生の値](bench.csv)。専用ビルド内で各条件1回。入力は各320×180、30 fps、6秒の単色 YUV420P。出力は960×540、180枚の framecrc。静的 Grid の配置計算は各1回。JSON のコンパイルは事前に行い、ネイティブは起動時間に含む。

| 入力 | フィルター | 初回出力 ms | 初回後 fps | ピーク MiB | 上り / 下り MB |
|---:|---|---:|---:|---:|---:|
| 2 | libplacebo_scene | 1039.2 | 643.6 | 279.9 | 31.104 / 139.968 |
| 2 | layout | 1005.0 | 696.4 | 280.3 | 31.104 / 139.968 |
| 4 | libplacebo_scene | 1196.4 | 405.9 | 282.0 | 62.208 / 139.968 |
| 4 | layout | 1051.3 | 418.7 | 280.9 | 62.208 / 139.968 |
| 9 | libplacebo_scene | 1115.4 | 287.9 | 286.8 | 139.968 / 139.968 |
| 9 | layout | 1092.0 | 305.5 | 287.0 | 139.968 / 139.968 |

初回出力はプロセス開始から最初のフレーム行を受信するまで。初回後は残り179フレームの経過時間から算出した。ピークは Windows のプロセス working set。転送量はソフトウェアフレームのマップとダウンロードが成功した時点で、画素形式と寸法からパディングを除いたバイト数を集計した。PCIe バスの実測値や VRAM 使用量は含まない。単色入力かつエンコードを含まないので、実素材の処理速度や方式間の優劣はこの表から判断できない。

## 依存関係

`cargo audit --deny warnings` と同じ警告基準で、取得した RustSec の勧告1691件に対し、最終の Cargo.lock に含まれる依存141件の検査は警告なし。移行前の rustybuzz と ttf-parser の保守終了警告を受け、文字処理を Parley 0.14 と Swash 0.2 に変更した。ローカルの `dist/licenses/cargo.tsv` は Windows ターゲットに絞った127件。Taffy の通知は [該当コミット](https://github.com/DioxusLabs/taffy/blob/c74da34971bf2dceb597dedb937e7dbbf83a96dc/LICENSE) から補完した。MSYS2 の依存は `dist/licenses/native.txt` に記録。外部配布前の確認事項と未検証範囲は [README](../README.md) と [SECURITY.md](../SECURITY.md) を参照。
