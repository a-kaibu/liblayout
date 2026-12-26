# Taffy 0.17.0 のローカル修正

[crates.io の配布物](https://crates.io/crates/taffy/0.17.0) を展開し、[元のコミット](https://github.com/DioxusLabs/taffy/tree/c74da34971bf2dceb597dedb937e7dbbf83a96dc) の [MIT ライセンス](taffy-0.17.0/LICENSE) を同梱した。元の `.crate` の SHA-256 は `53d148f24fdaab91dc43a46c92c0f7e5723ed36d5a6b1f3c7bda93203420a574`。

変更したソースは [compact_length.rs](taffy-0.17.0/src/style/compact_length.rs) の64ビット実装のみ。通常ビルド、テスト、Miri で同じコードを使う。

- 数値とタグ、タグ単体、serde による復元は `core::ptr::without_provenance` で構築し、値の読み出しには `addr()` を使う。これらのビット列はメモリを参照しない。
- 本物のポインタを渡せる `calc()` と `fit-content(calc())` は既存の `map_addr` を維持する。元の割り当てへのアクセス権を保持する必要がある。
- [プロジェクトの回帰テスト](../src/style.rs) は数値・タグの保持と、ポインタに戻した後の実際の読み出しを検査する。`cargo layout-miri` で実行できる。

上流で修正版が公開されたらルートの `Cargo.toml` をレジストリ依存に戻し、`Cargo.lock` を更新する。`cargo tree -i taffy` で解決先を確認し、Windows と Linux で `cargo layout-miri` と `cargo layout-check --sanitize` を実行してからローカル版を取り除く。新しい版のライセンス通知も確認する。
