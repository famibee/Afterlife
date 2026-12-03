# Afterlife

ノベルゲーム制作まわりの小さなデスクトップアプリ（Tauri v2 + Rust）をまとめたリポジトリです。アプリは3つあり、互いに独立しています。

| アプリ | 場所 | 内容 | 状態 |
|---|---|---|---|
| **Lockstep** | [`lockstep/`](lockstep/README.md) | 複数の機器（macOS / Windows 11）で同じノベルゲームを動かし、親機の1操作を全機器へ同時に入れて画面を見比べる治具 | 開発中 |
| **Shelf** | [`shelf/`](shelf/README.md) | SKYNovel / BlueSNovel 製ゲーム（同一サークルの複数作品）をまとめて管理するランチャーと、その生成ツール | 開発中 |
| **Afterlife** | リポジトリ直下（`src/`・`src-tauri/`・`static/`） | 汎用リモート操作ツール。Lockstep への作り直しに伴い開発を停止 | 凍結 |

使い方と開発手順は、各アプリの README を参照してください。Shelf の利用マニュアルは [`shelf/docs/manual.md`](shelf/docs/manual.md) にあります。

## ビルド

Node.js と、rustup で入れた Rust が必要です。初回は、ビルドするアプリのフォルダで依存パッケージを入れます。

```sh
(cd lockstep && npm install)
(cd shelf && npm install)
```

以下はリポジトリ直下で実行します。

| コマンド | 実行する環境 | 内容 |
|---|---|---|
| `npm run build:mac` | macOS | Lockstep の universal（Intel / Apple Silicon）版 dmg |
| `npm run build:win` | Windows | Lockstep の Windows 版 |
| `npm run build:shelf` | macOS / Windows | Shelf ランチャー |

成果物の場所:

- `build:mac` — `lockstep/src-tauri/target/universal-apple-darwin/release/bundle/dmg/`
- `build:win` — `lockstep/src-tauri/target/release/bundle/`
- `build:shelf` — `shelf/dist-local/`

macOS の universal 版には、両アーキテクチャのターゲット追加が必要です。

```sh
rustup target add aarch64-apple-darwin x86_64-apple-darwin
```

直下の `package.json` にある `dev`・`start`・`build`・`tauri` などは、凍結中の Afterlife 用です。

## ライセンス

[MIT](LICENSE)
