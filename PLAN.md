# liblayout 開発計画

2026-12-26 更新。**映像合成は libplacebo に統一し、提供方法は Scene JSON 出力と FFmpeg ネイティブフィルターの2つに絞る。** 最初の配布物は Scene JSON を生成するコンパイラ。次に同じコンパイラを FFmpeg の `layout` フィルターから呼び出す。

工程0〜7を Windows 向けの初版として実装・検証した。[使い方とビルド](README.md)、[検証結果と測定値](research/RESULTS.md)、[安全性と残る課題](SECURITY.md) を参照。FFmpeg 本家への提出は未実施。ABI は開発中とし、互換性の維持より入力検証と失敗時の安全性を優先する。

## 1. 提供する機能

| 項目 | Scene JSON 出力 | ネイティブ `layout` フィルター |
|---|---|---|
| 利用方法 | 事前にコンパイルし、FFmpeg の `libplacebo_scene` に渡す | `-filter_complex` 内でレイアウト文書を直接指定する |
| 配布条件 | `libplacebo_scene` 対応 FFmpeg。描画環境への liblayout の導入は不要 | liblayout をリンクした専用 FFmpeg ビルド |
| 入力の寸法 | 固定枠は事前計算。固有寸法が必要なら呼び出し側が指定 | フィルター接続後に上流の実効寸法・SAR を取得 |
| シーンの受け渡し | ファイルに保存し、検査・再利用できる | メモリ上で同じ JSON を渡す。中間ファイル不要 |
| 主な用途 | テンプレートの事前生成、バッチ処理、配布 | 既存グラフへの直接挿入、上流処理に応じた配置 |

標準 FFmpeg フィルターグラフの生成と通常の `libplacebo` 向け座標式の生成は開発対象から外す。CPU 合成の代替実装も設けない。非対応環境では必要なフィルターとビルド条件を案内する。既存の [grid.ffgraph](research/grid.ffgraph) と [resize.ffgraph](research/resize.ffgraph) は比較資料として保存する。

### 利用例

同じ2入力を同じ順で渡す。前処理と後処理、音声の選択、エンコーダー設定は利用者の FFmpeg コマンドに残す。以下は [grid.html](examples/grid.html) を scene.html として使用する例。

**Scene JSON を配布する場合**

```powershell
layout compile scene.html --size 960x540 --fps 25 -o scene.json
ffmpeg -i slides.mp4 -i camera.mp4 -filter_complex "[0:v]crop=480:360[slide];[1:v]hflip[cam];[slide][cam]libplacebo_scene=w=960:h=540:fps=25:/scene=scene.json[composed];[composed]scale=480:270[out]" -map "[out]" -map "0:a?" output.mp4
```

**ネイティブフィルターを使う場合**

```powershell
ffmpeg -i slides.mp4 -i camera.mp4 -filter_complex "[0:v]crop=480:360[slide];[1:v]hflip[cam];[slide][cam]layout=w=960:h=540:fps=25:/scene=scene.html[composed];[composed]scale=480:270[out]" -map "[out]" -map "0:a?" output.mp4
```

[FFmpeg の既存フィルター](https://ffmpeg.org/ffmpeg-filters.html#libplacebo_005fscene) は `w`、`h`、`fps` をシーンと別に受け取る。コンパイル時の値と必ず一致させる。CLI は入力順と必要なキャンバス設定を診断出力に表示し、生成ファイルは libplacebo がそのまま読める JSON に限定する。

## 2. 共通設計

```text
検証用の構造化入力 / HTML・CSS
        ↓ parse
SceneSpec ── 入力宣言・スタイル・階層・キーフレーム
        ↓ resolve（キャンバス、必要な入力寸法、Taffy）
LayoutPlan ── 入力順・表示矩形・fit・重なり順・時間変化
        ↓ serialize
libplacebo Scene JSON
        ├─ ファイル → FFmpeg libplacebo_scene ─┐
        └─ C ABI でメモリ渡し → FFmpeg layout ─┴─→ libplacebo Compositor
```

まず Rust ライブラリと薄い CLI を同じ Cargo パッケージに置く。コンパイラは映像を開かない。フレームの所有、デコード、同期、GPU への転送、合成、エンコードは FFmpeg と libplacebo に任せる。描画用の Vulkan 環境はコンパイル単体には要求しない。

### 最初のテストシーン

工程0で [手書きの scene.json](research/scene.json) を実機で読み込み、下記の配置を確認した。工程1〜2では検証用の構造化入力から同じ [libplacebo Scene JSON](https://libplacebo.org/json/) を生成する。

| 条件 | 値 |
|---|---|
| キャンバス | 960×540、SAR 1:1、25 fps、開始 PTS 0、等長の2入力 |
| 配置 | Grid、列 `2fr 1fr`、行 `1fr`、padding 24 px、gap 24 px |
| 入力0 | slide、左上 (24, 24)、592×492、contain |
| 入力1 | cam、左上 (640, 24)、296×492、cover |

```json
{
  "inputs": [
    {
      "fit": "contain",
      "dst_rect": { "x0": "24/960", "y0": "24/540", "x1": "616/960", "y1": "516/540" }
    },
    {
      "fit": "cover",
      "dst_rect": { "x0": "640/960", "y0": "24/540", "x1": "936/960", "y1": "516/540" }
    }
  ]
}
```

### コンパイラの契約

- **入力の対応**　文書の入力宣言順を `inputs[]` と FFmpeg のパッド順に固定する。上の例では `[slide][cam]` の順。ラベル名は FFmpeg 側で解決し、JSON に書き込まない。重なり順は `z_index` で表す。初期は1入力1要素とし、重複や未定義の参照を拒否する。シーン生成後の入力数変更は扱わない。
- **枠と映像の分離**　[Taffy](https://docs.rs/taffy/latest/taffy/) が枠を計算し、libplacebo が入力ごとの `fit` を処理する。固定枠では最小サイズをゼロ、既定を stretch とする。固有寸法に依存する場合は crop 等の後の幅・高さ・SAR を使う。不明なら要素を示して停止し、元ファイルの寸法で代用しない。
- **座標**　ネストした要素は親の座標を累積してキャンバス基準にする。[Taffy の既定丸め](https://docs.rs/taffy/latest/taffy/tree/struct.TaffyTree.html#method.disable_rounding) を無効化し、必要な丸めは共有境界に一度だけ適用する。端点を幅・高さで正規化する。初期はゼロ面積、範囲外、未対応のクリッピングを診断する。
- **時刻**　出力 PTS を基準にし、fps と時刻を有理数で保持する。`start_pts`・`stop_pts` は出力時刻、`seek_pts` は素材時刻。連続補間では [easing](https://libplacebo.org/json/#animations) を明示する。省略時は値が保持される。異なる長さ、遅延開始、間隔が変わる入力 PTS の実測範囲は[検証記録](research/RESULTS.md)に示す。
- **診断**　解釈できない CSS、未対応のアニメーション、必須メタデータ不足は要素名と位置を付けて報告する。失敗時に壊れた JSON を残さない。入力サイズ、要素数、階層の深さ、キーフレーム数を制限する。初期の HTML ではスクリプト実行と外部リソース取得を許可しない。

## 3. ネイティブフィルターの実装方針

[既存の scene_init](https://github.com/FFmpeg/FFmpeg/blob/5545e6cd2054927c0e8d2c91860907c42902fac8/libavfilter/vf_libplacebo.c#L2026-L2074) は JSON から入力数と色情報を決めてパッドを作る。上流の実効寸法はそれより後に確定するため、入力宣言の読み取りと配置計算を分ける。最初の試作では出力形式・色の交渉に必要な情報を初期化時に確定し、後段で生成する JSON と矛盾しないことを検証する。

| 段階 | 処理 |
|---|---|
| `init` | C が AVOptions を受領。Rust が文書を解析して入力一覧を返し、C が入力パッドを追加 |
| `config_props` | 全入力の実効寸法・SAR が揃った時点で、共通コンパイラが Scene JSON を生成。C が `pl_scene_create_json` でシーンを構築 |
| `activate` | [既存の更新処理](https://github.com/FFmpeg/FFmpeg/blob/5545e6cd2054927c0e8d2c91860907c42902fac8/libavfilter/vf_libplacebo.c#L2194-L2243) を参考に、出力 PTS で `pl_scene_update`、入力要求、合成、EOF を処理。毎フレームの JSON 解析や FFFrameSync による二重同期を避ける |
| `uninit` | 部分初期化や失敗を含め、シーン、Rust の文書ハンドル、文字列、デバイス参照を各所有者が解放 |

C ABI は不透明ハンドル、長さ付き UTF-8、固定幅型を用いる。Rust が確保したバッファは対応する解放関数に戻す。panic を C 境界に伝播させず、FFmpeg 内部型を公開 ABI に含めない。静的シーンは構成ごとに一度だけコンパイルする。

FFmpeg 側は [configure](https://github.com/FFmpeg/FFmpeg/blob/5545e6cd2054927c0e8d2c91860907c42902fac8/configure#L7418-L7429)、[Makefile](https://github.com/FFmpeg/FFmpeg/blob/5545e6cd2054927c0e8d2c91860907c42902fac8/libavfilter/Makefile#L381-L384)、[allfilters.c](https://github.com/FFmpeg/FFmpeg/blob/5545e6cd2054927c0e8d2c91860907c42902fac8/libavfilter/allfilters.c#L349-L355) に任意依存とフィルターを追加する。[実装パッチ](native/ffmpeg.patch) は `2e805fa820` 向け。ビルド時に `--enable-liblayout` を指定する。既存のシーン描画処理を共有し、無効時のビルドも検査する。

動的再配置が事前生成したキーフレームで表せない場合、または JSON の処理コストが計測上の問題になった場合に限り、ネイティブ版内部で [Compositor API](https://github.com/haasn/libplacebo/blob/master/src/include/libplacebo/compositor.h) を直接使う案を比較する。提供方法は2つのまま維持する。

## 4. ロードマップと合格条件

| 工程 | 成果物 | 次へ進む条件 |
|---|---|---|
| 0　完了 | 対応済み配布版での実機検証 | 単一グラフで2入力の合成、境界、fit、SAR、PTS 0〜24 を確認。グラフ分割時の終端差は継続調査 |
| 1　完了 | Rust + Taffy の配置計算 | テストシーンの矩形が一致。2〜4入力、横・縦・正方形、ネスト、端数、重複入力をテスト |
| 2　完了 | Scene JSON 生成と CLI | 生成 JSON が実際に読み込める。手書き版と同じ PTS 列と配置になり、前後のフィルターと音声マッピングを維持できる |
| 3　完了 | HTML/CSS 入力 | Grid・Flex・画面の向きに応じた規則を限定サポート。同じ文書から 1920×1080、1080×1920、1080×1080 の配置を生成 |
| 4　完了 | CSS キーフレーム | 400 ms で2:1から1:1に移動。開始・中間・終了の境界を確認。30000/1001、イージング、入力長差、遅延開始を検証 |
| 5　完了 | C ABI と FFmpeg `layout` フィルター | 2入力から N 入力へ拡張。同じ寸法・文書で JSON 版と描画結果および PTS 列が一致。クロップ後の実効寸法、初期化失敗、解放、機能無効ビルドを検査 |
| 6　完了 | テキスト組版・描画 | 日本語折り返しと兄弟要素の再配置を確認。グリフ画像等をコンポジターへ供給する方法を設計し、JSON 配布時に必要な素材と入力順を明記 |
| 7　完了 | 動的更新・最適化・配布 | 再配置回数、初回フレーム、定常 fps、ピークメモリ、CPU↔GPU 転送を測定。依存ライセンス、対応環境、回帰テストを整備 |

### 初版での決定事項

- HTML は整形式の断片、CSS は配置と補間に必要な範囲に限定する。文字は Parley で組版し、Swash で透過画像にする。JSON 版は PNG を追加の入力にし、ネイティブ版は画像をメモリで受け渡す。
- 動的な変更はキーフレームと `order` コマンドによる枠の入れ替えに対応する。入力数の変更や任意の文書の差し替えは対象外。
- ネイティブ版の `/scene=` はファイルの長さを保持するバイナリ AVOption として実装した。初期化時にパッド数を決め、配置は上流の寸法確定後に解決する。
- [自動検証](tools/check.rs) は Rust、C ABI、GPU での比較を含む。Windows と Linux で [libFuzzer](SECURITY.md#ファジング)、[Rust の ASan と Miri](SECURITY.md#サニタイザー) を実行できる。Linux は TSan とリーク検査にも対応。Windows と Linux の CI で FFmpeg の C 側にも ASan を適用し、実際に映像を合成して比較する。バイナリ配布前に他の GPU 環境と同梱物を検証する。

### 工程0の確認手順

[FFmpeg 9.1 の登録一覧](https://github.com/FFmpeg/FFmpeg/blob/n9.1/libavfilter/allfilters.c) には `libplacebo_scene` が含まれていない。対象コミットの [依存検出](https://github.com/FFmpeg/FFmpeg/blob/5545e6cd2054927c0e8d2c91860907c42902fac8/configure#L7424-L7425) を確認し、Vulkan と対応する libplacebo（調査時点では 7.386.0 以上と必要な API）を使えるビルドを用意する。バージョン番号だけで判定せず、`ffmpeg -hide_banner -filters` に `libplacebo_scene` があることを確認する。

プロジェクトルートから PowerShell で実行する。この環境の PATH 上の FFmpeg 8.1.1 は未対応のため、展開先の実行ファイルを直接指定する。2入力とも25 fps、1秒。実測値は 960×540、SAR 1:1、PTS 0〜24（時間基準 1/25）の25枚。

```powershell
$ff = "$env:LOCALAPPDATA\liblayout\tools\ffmpeg-2026-12-24-git-2e805fa820-full_build\bin\ffmpeg.exe"
& $ff -v error -f lavfi -i color=red:s=480x360:r=25:d=1 -f lavfi -i color=blue:s=360x640:r=25:d=1 -filter_complex "[0:v][1:v]libplacebo_scene=w=960:h=540:fps=25:/scene=research/scene.json[v]" -map "[v]" -fps_mode passthrough -enc_time_base filter -f framecrc -
$env:LAYOUT_FFMPEG = $ff
cargo test --locked --test probes scene_crosshairs -- --ignored --nocapture
```

白い十字の目盛りでも配置を検査した。前・中・後を別グラフに分割すると等長入力で24枚、カメラが0.6秒の場合は14枚に減った。原因は未確定のため、初期は単一の `-filter_complex` にまとめる。詳細は [検証記録](research/README.md) を参照。
