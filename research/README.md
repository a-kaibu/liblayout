# FFmpeg の既存フィルターから学ぶ実装上の境界

2026-12-26 調査。実装方針は [PLAN.md](../PLAN.md) にまとめた。ソース調査は [FFmpeg 5545e6c](https://github.com/FFmpeg/FFmpeg/blob/5545e6cd2054927c0e8d2c91860907c42902fac8/libavfilter/) に固定した。実機検証には工程0と旧方式の比較でそれぞれ別のビルドを使用した。

## 工程0　libplacebo_scene の実機検証

2026-12-26 に [Gyan.dev の git master full build](https://www.gyan.dev/ffmpeg/builds/) で確認した。既存の FFmpeg 8.1.1 と PATH はそのまま維持した。コンパイラ実装前のため、[scene.json](scene.json) は [計画書](../PLAN.md) の期待値をそのまま使った。

| 項目 | 検証した環境 |
|---|---|
| 配布ファイル | [ffmpeg-2026-12-24-git-2e805fa820-full_build.7z](https://www.gyan.dev/ffmpeg/builds/packages/ffmpeg-2026-12-24-git-2e805fa820-full_build.7z) |
| アーカイブの SHA-256 | `1B191C8007A0E7613867774D8A245F74DACA0FBF2E5450F7A7AF464E06ADCF08`（取得時の配布元の値と一致） |
| フィルター | `libplacebo_scene`、libplacebo 7.420.0（API 420） |
| 実行環境 | Windows、NVIDIA GeForce RTX 3060 Ti、Vulkan API 1.4.357 |

[参照テスト](../tests/probes.rs) は Rust と上記の FFmpeg を使う。再取得時は版指定のアーカイブを展開し、`$ff` に実際のパスを指定する。`ffmpeg-git-full.7z` は更新されるため、上記ハッシュの適用先は表の版に限る。

プロジェクトルートから PowerShell で実行する。

```powershell
$ff = "$env:LOCALAPPDATA\liblayout\tools\ffmpeg-2026-12-24-git-2e805fa820-full_build\bin\ffmpeg.exe"
& $ff -hide_banner -h filter=libplacebo_scene
$env:LAYOUT_FFMPEG = $ff
cargo test --locked --test probes scene_crosshairs -- --ignored --nocapture
```

**単一グラフで合格。** 25 fps、1秒の赤と青の映像で、960×540、SAR 1:1、時間基準 1/25、PTS 0〜24 の25枚を確認した。別途、白い十字の目盛りを描き、カメラの左右反転後の位置も確認した。左の赤の範囲は x=[24,616)、y=[48,492)、右の青は x=[640,936)、y=[24,516)。左は上下に各24 px の帯を含む。列間は24 px。検査時の端点許容差は1 px。

### 終端の比較

前段は crop・hflip、中段は `libplacebo_scene`、後段は null。単一の `-filter_complex` にまとめる構成と、ラベルで結ぶ3本に分割した構成を比較した。スライドは常に1秒。最終 PTS の単位は 1/25 秒。

| カメラ | 単一グラフ | 3グラフ |
|---|---|---|
| 1秒 | 25枚、最終 PTS 24 | 24枚、最終 PTS 23 |
| 0.6秒 | 25枚、最終 PTS 24 | 14枚、最終 PTS 13 |

分割時の差は再調査用の観測値で、`DIFFER` と表示する。原因は未特定。初期は単一グラフを推奨し、入力長差のある場合の出力内容や別ビルドでの挙動は別途検証する。

## 旧方式の比較実験（FFmpeg 8.1.1）

以下は通常の `libplacebo` と `xstack` の比較記録。工程0とは別の実験である。

プロジェクトのルートで以下を実行する。Rust と FFmpeg を使い、合成した素材を一時ファイル経由で検査する。

```powershell
cargo test --locked --test probes legacy_grid -- --ignored --nocapture
cargo test --locked --test probes legacy_resize -- --ignored --nocapture
```

2行目は Vulkan と libplacebo を使える環境用。`LAYOUT_REFERENCE` で実行ファイルを指定できる。`scale` の `reset_sar`、`-/filter_complex`、`-enc_time_base filter` などが必要。手書きの [grid.ffgraph](grid.ffgraph) と [resize.ffgraph](resize.ffgraph) は比較用の資料として保存する。現在の開発計画では両形式の生成を対象外とする。この実験は `libplacebo_scene` およびネイティブ `layout` の動作を検証していない。

### 実験の設計

1. 25 fps、1 秒、640×360 の赤い映像を 480×360 にクロップして `[slide]` とする。青い映像は 360×640 で左右反転して `[cam]` とする。前処理後の寸法とファイル寸法を区別するためのケース。
2. CPU 版は 960×540、外側 24 px、列間 24 px、列幅 592 / 296 px。左は contain、右は cover。左の元映像を SAR 4:3 に変更した時にも帯の位置を検査する。libplacebo 版は両方 cover で余白なし。境界を出力時刻 0〜400 ms に x=640 から 480 へ移動する。
3. `[composed]` を 480×270 に縮小する。出力は yuv420p。単一の `-filter_complex` に全部つなぐ場合と、前・中・後を3本の複合グラフとして接続する場合で比較する。後者は前処理2系統が1本のグラフに入る。
4. `-fps_mode passthrough -enc_time_base filter` で時刻を採取する。`framecrc` の PTS とタイムベースで比較し、単一グラフでは色・余白・SAR・動く境界も検査する。CPU の基準は配置部分だけを `pad + hstack` に差し替えた同値グラフ。色を変えない入力なので、保持中の映像更新や動きの滑らかさの検証には別素材が必要。

### 実測値

環境は `8.1.1-full_build-www.gyan.dev`、Python 3.14.5。値は出力枚数と最終フレームの開始 PTS（秒）。右の欄は終了時刻ではない。

| ケース | 青の長さ・fps | 単一グラフ | 3グラフ |
|---|---|---|---|
| xstack、shortest=1 | 0.6 s・25 | 15 枚、14/25 | 15 枚、14/25 |
| xstack、shortest=0 | 0.6 s・25 | 25 枚、24/25 | 15 枚、14/25 |
| xstack、shortest=1 | 1 s・30 | 49 枚、24/25 | 49 枚、24/25 |
| libplacebo、fps=25 | 1 s・25 | 25 枚、24/25 | 24 枚、23/25 |
| libplacebo、fps=25 | 0.6 s・25 | 25 枚、24/25 | 14 枚、13/25 |

`PASS` は単一グラフの明示的な検査が成功したことを表す。`DIFFER` はビルド間の比較に残す観測値で、失敗扱いにはしていない。実際に `shortest=0` と libplacebo で差が出た。追加の切り分けでは後段だけ分離しても25枚、前段だけ分離するとそれぞれ15枚と14枚（青0.6秒）になった。原因は未確定。FFmpeg 全体の仕様や不具合とは断定しない。

旧方式の終端差を追加調査する場合は、同じ入力を用いて、各入力の前処理を独立グラフに分けた場合、開始 PTS をずらした場合、および 9.1・開発版を比較する。`-debug_ts` と `showinfo` で前段の終端、[CLI の EOF 送信](https://github.com/FFmpeg/FFmpeg/blob/5545e6cd2054927c0e8d2c91860907c42902fac8/fftools/ffmpeg_filter.c#L3231-L3249)、[libplacebo の入力終了処理](https://github.com/FFmpeg/FFmpeg/blob/5545e6cd2054927c0e8d2c91860907c42902fac8/libavfilter/vf_libplacebo.c#L1327-L1404) を追う。GPU の全画素ハッシュはドライバーをまたぐ合否基準にしない。

## フィルターごとの設計判断

### 1. xstack と overlay は時間の決め方が違う

- [vf_stack.c の初期化](https://github.com/FFmpeg/FFmpeg/blob/5545e6cd2054927c0e8d2c91860907c42902fac8/libavfilter/vf_stack.c#L95-L145) は grid と layout を排他にし、入力数を確定させて入力パッドを追加する。[出力設定](https://github.com/FFmpeg/FFmpeg/blob/5545e6cd2054927c0e8d2c91860907c42902fac8/libavfilter/vf_stack.c#L391-L427) では全入力が同じ同期優先度になり、fps が異なると VFR とする。`shortest` が各入力の終端処理を変える。25 fps の入力があっても出力が25 fps になる保証はない。
- [コピー処理](https://github.com/FFmpeg/FFmpeg/blob/5545e6cd2054927c0e8d2c91860907c42902fac8/libavfilter/vf_stack.c#L149-L202) は平面の並列コピー。サイズ合わせは前段の責務。重なりや不透明度をこの処理に持ち込まず、隙間には `fill` を明記する。
- [overlay](https://github.com/FFmpeg/FFmpeg/blob/5545e6cd2054927c0e8d2c91860907c42902fac8/libavfilter/vf_overlay.c#L847-L895) は主映像と副映像のモデル。[dualinput の既定値](https://github.com/FFmpeg/FFmpeg/blob/5545e6cd2054927c0e8d2c91860907c42902fac8/libavfilter/framesync.c#L380-L397) では副映像の登場前を空にできる。[座標評価](https://github.com/FFmpeg/FFmpeg/blob/5545e6cd2054927c0e8d2c91860907c42902fac8/libavfilter/vf_overlay.c#L89-L106) では色差サブサンプリングに合わせて位置を丸める。自動的に xstack から overlay に置き換えると時刻や位置が変わり得る。
- [FFFrameSync](https://github.com/FFmpeg/FFmpeg/blob/5545e6cd2054927c0e8d2c91860907c42902fac8/libavfilter/framesync.h#L146-L163) は FFmpeg 内部の仕組み。アプリから公開 ABI として使わない。将来のネイティブ版は [フレームの借用と所有権](https://github.com/FFmpeg/FFmpeg/blob/5545e6cd2054927c0e8d2c91860907c42902fac8/libavfilter/framesync.h#L266-L316) を明示する。

### 2. libplacebo の2経路を分ける

| 項目 | 通常の libplacebo | libplacebo_scene |
|---|---|---|
| 配置 | [入力番号と出力時刻を式へ渡す](https://github.com/FFmpeg/FFmpeg/blob/5545e6cd2054927c0e8d2c91860907c42902fac8/libavfilter/vf_libplacebo.c#L916-L951) | [JSON の inputs 順と dst_rect](https://libplacebo.org/json/#inputs) |
| fit | [インスタンス共通の列挙値](https://github.com/FFmpeg/FFmpeg/blob/5545e6cd2054927c0e8d2c91860907c42902fac8/libavfilter/vf_libplacebo.c#L1836-L1843) | 入力ごとに指定可能 |
| 時計 | [fps 指定時と未指定時で出力 PTS の決め方が異なる](https://github.com/FFmpeg/FFmpeg/blob/5545e6cd2054927c0e8d2c91860907c42902fac8/libavfilter/vf_libplacebo.c#L1327-L1346) | [固定 fps と出力フレーム番号から求める](https://github.com/FFmpeg/FFmpeg/blob/5545e6cd2054927c0e8d2c91860907c42902fac8/libavfilter/vf_libplacebo.c#L2194-L2207) |
| 同期 | 独自の入力キュー | [pl_compositor_update の要求から必要な入力を取得](https://github.com/FFmpeg/FFmpeg/blob/5545e6cd2054927c0e8d2c91860907c42902fac8/libavfilter/vf_libplacebo.c#L2203-L2243) |

[scene_init](https://github.com/FFmpeg/FFmpeg/blob/5545e6cd2054927c0e8d2c91860907c42902fac8/libavfilter/vf_libplacebo.c#L2026-L2074) は JSON を読み、入力数と色プロパティを決めてからパッドを作る。[出力設定](https://github.com/FFmpeg/FFmpeg/blob/5545e6cd2054927c0e8d2c91860907c42902fac8/libavfilter/vf_libplacebo.c#L2100-L2115) でサイズとタイムベースが決まる。入力の固有サイズが必要な構文を追加するなら、初期化前にソース寸法を読めるという想定は危険。`pl_scene_create_json` 直前の文字列置換だけで対応できるのは、上流の寸法が不要な場合に限られる。

[libplacebo の公開ヘッダー](https://github.com/haasn/libplacebo/blob/master/src/include/libplacebo/compositor.h) にはシーン読み込みとコンポジターの別 API がある。事前生成したシーンで動的再配置を表せない場合や、JSON 処理の負荷が実測で問題になった場合に、直接操作を検討する。両経路とも [出力のマップとダウンロード](https://github.com/FFmpeg/FFmpeg/blob/5545e6cd2054927c0e8d2c91860907c42902fac8/libavfilter/vf_libplacebo.c#L1005-L1031) があり、GPU 合成だけでゼロコピーとは言えない。

### 3. 外部ライブラリとの境界

| 実装と観察 | liblayout に採用する方針 |
|---|---|
| [libass](https://github.com/libass/libass/blob/master/libass/ass.h) が画像リストと変更情報を返し、[vf_subtitles](https://github.com/FFmpeg/FFmpeg/blob/5545e6cd2054927c0e8d2c91860907c42902fac8/libavfilter/vf_subtitles.c#L197-L250) が時刻変換・合成を担当 | Rust から配置結果を返す。FFmpeg 側がフレームを所有。将来の文字レイヤーは配置と画素内容の変更を分ける |
| [drawtext](https://github.com/FFmpeg/FFmpeg/blob/5545e6cd2054927c0e8d2c91860907c42902fac8/libavfilter/vf_drawtext.c#L1386-L1414) は HarfBuzz でシェーピングする | 単純な固定文字は既存フィルターで十分。日本語折り返しが兄弟の位置に影響する場合は計測と描画で同じフォントと組版結果を使う |
| [zscale と zimg](https://github.com/FFmpeg/FFmpeg/blob/5545e6cd2054927c0e8d2c91860907c42902fac8/libavfilter/vf_zscale.c#L707-L750) は入出力形式とパラメーターを比較してグラフを再構築 | 静的な木は一度解決。入力寸法・SAR・出力寸法・スタイルが変わったら該当する計算結果を破棄。毎フレーム JSON を読まない |
| [libvmaf](https://github.com/Netflix/vmaf/blob/master/libvmaf/include/libvmaf/libvmaf.h) は入力の所有権を受け取り、[vf_libvmaf](https://github.com/FFmpeg/FFmpeg/blob/5545e6cd2054927c0e8d2c91860907c42902fac8/libavfilter/vf_libvmaf.c#L637-L658) が終了時にフラッシュ | 所有権と終了処理を API 契約に含める。配置コンパイラには映像のキューを持たせない |
| [xstack_vaapi](https://github.com/FFmpeg/FFmpeg/blob/5545e6cd2054927c0e8d2c91860907c42902fac8/libavfilter/vf_stack_vaapi.c#L143-L190) は [共通の配置処理](https://github.com/FFmpeg/FFmpeg/blob/5545e6cd2054927c0e8d2c91860907c42902fac8/libavfilter/stack_internal.c#L54-L118) を使い、デバイスとサーフェスの処理は専用化 | 共通化するのは矩形と時間の意味。色変換・メモリ管理・描画は実行先に任せる |
| [overlay_vulkan](https://github.com/FFmpeg/FFmpeg/blob/5545e6cd2054927c0e8d2c91860907c42902fac8/libavfilter/vf_overlay_vulkan.c#L126-L221) は入力同期に加えシェーダー・実行プール・デバイスを管理 | Vulkan のリソース管理は既存の libplacebo 統合に任せる |
| [frei0r](https://github.com/FFmpeg/FFmpeg/blob/5545e6cd2054927c0e8d2c91860907c42902fac8/libavfilter/vf_frei0r.c#L267-L313) は動的ロードするが、FFmpeg のこのアダプターはプラグイン種別を検査し通常フィルターには FILTER を要求 | 外部 DLL のロードだけで任意個の入力パッドを公開する用途には使えない |

### 4. グラフを渡す方法とテスト

以下は標準グラフ生成を検討した時点の調査記録。採用する2つの提供方法と工程0の検証手順は [開発計画](../PLAN.md) を参照。

[CLI のラベル解決](https://github.com/FFmpeg/FFmpeg/blob/5545e6cd2054927c0e8d2c91860907c42902fac8/fftools/ffmpeg_filter.c#L1448-L1483) では別グラフの空き出力を接続できる。一方、ライブラリ利用者には [avfilter_graph_parse2](https://github.com/FFmpeg/FFmpeg/blob/5545e6cd2054927c0e8d2c91860907c42902fac8/libavfilter/avfilter.h#L822-L846) が未接続の入出力を返す。既存ノードへの自動接続はしない。`avfilter_link` で明示的に接続し、グラフ全体を構成してから `avfilter_graph_config` を呼ぶ。CLI が行うファイル読み込みやデバイス設定は [グラフ生成時の追加処理](https://github.com/FFmpeg/FFmpeg/blob/5545e6cd2054927c0e8d2c91860907c42902fac8/fftools/ffmpeg_filter.c#L601-L636) なので、C から同じ文字列を渡す場合は区別する。

[FFmpeg の xstack テスト](https://github.com/FFmpeg/FFmpeg/blob/5545e6cd2054927c0e8d2c91860907c42902fac8/tests/fate/filter-video.mak#L441-L463) は、別のフィルター構成で同じ配置を作り、共通の参照結果で検査する。本調査の [参照テスト](../tests/probes.rs) でもこの方法を採用した。FFmpeg にパッチを出す段階では [FATE](https://ffmpeg.org/fate.html) に合成素材で再現できるケースを追加する。
