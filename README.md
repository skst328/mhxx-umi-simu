# mhxx-umi-simu

MHXX のスキルシミュレータ。skill-simu の移植予定地。

## 構成

- `src/` - 画面 (React + TypeScript)
- `solver/` - 探索エンジン (Rust)
- `data/` - 防具・装飾品・護石・スキルのデータ (JSON)
- `data/preview.html` - データの確認用ページ

## コマンド

| コマンド | 内容 |
|---|---|
| `pnpm install` | 依存関係のインストール |
| `pnpm dev` | 開発サーバーの起動 |
| `pnpm build` | 型チェックとビルド |
| `pnpm lint` | TypeScript の lint |
| `cargo test -p solver` | Rust のテスト |
| `cargo fmt` | Rust の整形 |
| `cargo clippy` | Rust の lint |
| `cargo doc --no-deps -p solver --open` | Rustdoc の表示 |

## その他

コミットやコメントのルールは [docs/dev_rules.md](docs/dev_rules.md) にまとめています。
