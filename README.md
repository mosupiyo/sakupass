# SakuPass

[パスワードを生成する](https://mosupiyo.github.io/sakupass/)

Rust と Leptos で作ったスマートフォン向けのパスワード生成アプリです。生成処理はブラウザ内で完結し、生成結果をサーバーに送信したり、履歴に保存したりしません。

## 使い方

初回は12文字のパスワードを表示します。文字数は4〜32文字で指定できます。

- **文字種を指定**　選んだ種類をそれぞれ1文字以上含めます。選択をすべて解除すると生成できません。
- **完全ランダム**　英大文字・英小文字・数字・記号を合わせた候補から1文字ずつ選びます。すべての種類が含まれるとは限りません。

条件を変えると表示中の結果が消えます。「パスワードを生成」を押してからコピーしてください。コピーが許可されない場合は、結果を長押しして選択できます。

## ローカル開発

Rust のビルド環境と rustup を用意し、リポジトリ直下で実行します。CI の Rust は 1.100.1、Trunk は 0.22.2 です。

```sh
rustup target add wasm32-unknown-unknown
cargo install trunk --version 0.22.2 --locked
trunk serve --open
```

開発用のURLは http://localhost:8080/ です。初回ビルドでは依存パッケージとビルド用ツールをダウンロードします。

## 検証

```sh
cargo fmt --check
cargo test --locked
cargo clippy --locked --target wasm32-unknown-unknown --all-targets -- -D warnings
trunk build --release --locked --public-url /sakupass/
```

## GitHub Pages

[公開ワークフロー](.github/workflows/pages.yml) は公開リポジトリの main 更新時に標準の Linux ランナーでテストし、成功後にリリースビルドを作成します。Pages の配信元は GitHub Actions です。公開するのは `dist/` の中身だけです。Actions の公開用成果物は1日保持します。

手動で再公開するときは Actions の「Publish SakuPass」で main を選んで実行します。リポジトリ名を変更する場合は公開URLと `--public-url` も更新してください。

## 関連ドキュメント

- [開発ルール](AGENTS.md) — 生成結果の扱い、作業の進め方、変更範囲別の検証
- [UI 設計とレビュー](docs/ui-design.md) — 画面構成、寸法、表示と操作の判断基準
- [操作の確認手順](docs/interactions.md) — 生成条件の切り替え、コピー、小さい画面での回帰確認
