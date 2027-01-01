<!-- =============================================================================
EH3D-COMPONENT-INTELLIGENCE
Copyright (C) 2026 JuanenRac (Electro Hobby 3D) <electrohobby3d@gmail.com>
GPL-3.0-or-later - see LICENSE
============================================================================= -->

<p align="center">
  <img src="images/EH3D_COMPONENT_INTELLIGENCE_BANNER.svg" alt="EH3D-COMPONENT-INTELLIGENCE banner" width="100%">
</p>

# <img src="images/brand/png/icon-64.png" alt="" width="40" height="40" align="absmiddle"> EH3D-COMPONENT-INTELLIGENCE

<p align="center"><a href="README.md">🇺🇸 English</a> | <a href="README_spa.md">🇪🇸 Español</a> | <a href="README_fra.md">🇫🇷 Français</a> | <a href="README_ita.md">🇮🇹 Italiano</a> | <a href="README_deu.md">🇩🇪 Deutsch</a> | <a href="README_zho.md">🇨🇳 中文</a> | 🇯🇵 <b>日本語</b> | <a href="README_por.md">🇵🇹 Português</a></p>

### EH3D-COMPONENT-INTELLIGENCE：すべての値がその出どころを示す、電子部品の技術データベース。初期のコードがあります。

<p align="center">
  <img src="https://img.shields.io/badge/License-GPL%203.0--or--later-blue.svg" alt="GPL 3.0 or later">
  <img src="https://img.shields.io/badge/Stack-Rust%20%2B%20Python-blue.svg" alt="Rust and Python">
  <img src="https://img.shields.io/badge/Languages-8-00E5FF.svg" alt="Languages">
  <img src="https://img.shields.io/badge/Tests-270-2EA043.svg" alt="Tests">
  <img src="https://img.shields.io/badge/Version-0.1.1-0f6cbd.svg" alt="Version">
  <img src="https://img.shields.io/badge/Maturity-scaffolding-FFB020.svg" alt="Maturity">
</p>

---

**正直さの確認 - 今日実際に動くもの：** 部品の一覧を CSV ファイルから、プロジェクトの隣にファイルとして置く JSON データベースへ取り込み（`import`、`check-csv`、`list`）、データベースの問題を見つける Rust のライブラリとコマンドラインがあります。見つけるのは、重複した識別情報、出典のない観測値、食い違う出典、未了の項目があるのに検証済みとされた記録、出どころやライセンスの記録がない記録です。ライセンスのないデータの書き出しは拒否し、明示的な指示なしに既存のファイルを置き換えることはありません。すべて自身のテストが作ったデータと `examples/` の小さなファイルでしか試していません。レコードは、`phoenix libindex` が書き出す索引を通じて、既存の EAGLE・KiCad ライブラリのシンボルとフットプリントを指せます（`link`、`check-links`、8 言語）。失われた項目、変更された項目、パッドより多いピンを示します。存在しないもの：他の取り込み形式（`docs/CSV_FORMAT.md` の CSV のみ）と、どのピンがどのパッドにつながるかの確認。知らないキーを含むデータベースは拒否されます。データが一つもないのに検証済みとされたレコードは報告され、エクスポートされません。 `import --merge` は、検証済みのレコードを一切変更せずに、既存のデータベースへインポート内容を追加します。

---

> **安全性とセキュリティの現状：** このリポジトリは最初の段階で、安全装置ではありません。ここに書かれたことが、機械とそのコントローラーの上限、インターロック、非常停止の代わりになることはありません。

## 📋 ひと目で

| | |
|---|---|
| バージョン | `0.1.1` |
| 成熟度 | 足場 |
| テスト | 270 |
| 技術スタック | Rust, Python 3.10+ |
| 実機での動作 | まだハードウェアでは実行していません |

**移動先：** [概要](#-概要) · [アーキテクチャ](#-アーキテクチャ) · [クイックスタート](#-クイックスタート) · [テスト](#-テスト) · [リポジトリの構成](#-リポジトリの構成) · [関連プロジェクト](#-関連プロジェクト)

## 🚦 プロジェクトの状況

各行はこのリポジトリの一部分で、信号は今日どこまで進んでいるかを示します。計画ではなく、リポジトリが示せるもの（テスト、ビルド、実行）に基づいて書かれています。

🟢 完了・検証済み · 🟡 動作する（既知の制限あり） · 🟠 一部のみ、または未検証 · 🔴 未実装または動作しない

| 領域 | 状態 | ここでの意味 |
|---|---|---|
| リポジトリ チェック | 🟡 | リポジトリ チェック、画像のチェック、基盤の 3 件のテストは CI で実行され、通っています。 |
| テスト | 🟡 | Rust コードの 270 件と基盤の 3 件のテストは CI が実行します。使うのはテスト自身が作ったデータと `examples/` の小さなファイルだけです。固定シードによる部品リストを出力するプログラムのシミュレーション（障害の注入と復旧を含む）も含まれます。 |
| 実機 | 🟠 | どの機械やボードでも実行していません。ここにあるものは、ハードウェア上で試していません。 |
| 計画中の機能 | 🟠 | 作成済み：正確な識別情報を持つ記録、各観測値の出どころ、矛盾、信頼状態、由来とライセンス、CSV の部品一覧から JSON ファイルへの取り込み、ライブラリ索引のシンボル・フットプリントへのリンク。未作成：他の取り込み、ピンとパッドの対応、データシート。 |
| 要件 | 🟠 | 40 件の要件のうち、33 件は実装済み、7 件はプロトタイプ、0 件は計画段階です。検証済みのものはなく、すべてテストが作ったデータでしか動かしていません。 |

## 🎯 概要

* **あるもの：** ウィンドウのないライブラリとコマンドラインで、部品の JSON データベースを読み、検査し（`check`）、1 つの部品をすべての観測値とともに表示し（`show`）、部品を一覧し（`list`）、すべての記録がデータのライセンスを記している場合だけ書き出します（`export`）。また CSV の部品一覧を新しいデータベースファイルに取り込み（`import`、ファイルの検査だけなら `check-csv`）、明示的な指示なしに既存のファイルを置き換えることはありません。 設定（`compare_values_numerically`、既定ではオフ）により、同じ値を 2 通りに書いた 2 つの情報源（`3.3 V`、`3,3 V`、`3300 mV`）を競合として数えないようにできます。 レコードは設計ツールのライブラリ索引にあるシンボルやフットプリントにリンクでき（`link`）、新しい索引に対してリンクを確認できます（`check-links`）。**計画中：** 他の取り込みと、サーバーのタスクの一種。エクスポートは、設定に `export_keeps_design = yes` がない限り、部品番号記号、ライブラリへのリンク、インポートしたファイル名を含めません。

## 🧩 EH3D での役割

EH3D-COMPONENT-INTELLIGENCE は EH3D Fabrication Suite の PHOENIX ファミリーの一部です。何をするか、まだ何をしないか、要件、他のリポジトリとの関係は `docs/` フォルダーに書かれています。

## 🏛️ アーキテクチャ

<p align="center">
  <img src="images/architecture.svg" alt="EH3D-COMPONENT-INTELLIGENCE のアーキテクチャ：誰が使い、何を持ち、何に依存するか" width="100%">
</p>

このリポジトリの各部分の関係：誰が使い、何を持ち、何に依存するか。図は `docs/architecture.json` から描かれ、コードと照合されます。

## 🚀 クイックスタート

チェックには Python 3.10 以降、コードには Rust ツールチェーンが必要です。リポジトリ EH3D-COMMON をこのリポジトリの隣にクローンしておく必要があります。共有クレートはそこからパスで取り込みます。

```bash
cargo build --release
cargo test
cargo run -- check <database.json>
python -I tools/ci_validate.py
python -I tools/make_architecture.py --check
python -I tools/make_structure.py --check --readmes
python -I -m unittest discover -s tools -p "test_*.py"
```

## 🧪 テスト

コードには 270 件のテスト（`cargo test`）、基盤には 3 件のテスト（`python -I -m unittest discover -s tools -p "test_*.py"`）があり、すべてコンピューター上で通っています。CI は、リポジトリ チェック、画像のチェック、基盤のテストに加え、Rust コードについては書式チェック、警告をエラーとする clippy、そしてテストを Linux と Windows で実行します。

## 🏗️ ビルドとリリース

バージョンは `VERSION` ファイルと `eh3d.project.json` にあり、各バージョンには [CHANGELOG.md](CHANGELOG.md) の項目があります。`cargo build --release` でライブラリと `eh3d-component-intelligence` プログラムをビルドし、リリースは GitHub で公開されます。

## 📂 リポジトリの構成

<p align="center">
  <img src="images/repository-structure.svg" alt="EH3D-COMPONENT-INTELLIGENCE のリポジトリ構成" width="100%">
</p>

<details>
<summary>ツリーのテキスト版</summary>

```text
EH3D-COMPONENT-INTELLIGENCE/
├── docs/
│   ├── architecture.json structure.json         2 つの図のデータ
│   ├── SCOPE.md REQUIREMENTS.md                 範囲と、要件一覧およびそれぞれのテスト
│   ├── DEPENDENCIES.md THREAT_MODEL.md          他のリポジトリとの関係と脅威モデル
│   ├── DECISIONS.md STATUS.md                   適用される決定事項と正直な状況
│   ├── NOT_YET.md RULES.md                      後回しにしたアイデアとコードの記述規則
│   ├── CSV_FORMAT.md DATABASE_FORMAT.md         ファイル形式：取り込む CSV と JSON データベース
│   └── adr/                                     承認された決定の記録
├── AGENTS.md                                    リポジトリを変更する人のための規則
├── src/                                         ライブラリとコマンドライン
├── tests/                                       要件一覧を正しく保つテスト
├── examples/                                    CSV・設定・ライブラリ索引の例
├── Cargo.toml Cargo.lock deny.toml              Rust パッケージと依存関係の方針
├── rust-toolchain.toml                          固定されたRustツールチェーン
├── tools/                                       リポジトリ チェック、そのテスト、画像のツール
├── images/                                      バナーとアーキテクチャ・リポジトリ構成の図
├── .github/                                     CI とダッシュボードのワークフロー、Issue と PR のテンプレート
├── eh3d.project.json                            マニフェスト：バージョン、役割、成熟度、ビルドコマンド
├── VERSION                                      リポジトリのバージョン
├── CHANGELOG.md                                 各バージョンの変更点
├── SECURITY.md SUPPORT.md                       脆弱性の報告方法と問い合わせ先
└── CONTRIBUTING.md CODE_OF_CONDUCT.md LICENSE   貢献方法、行動規範、ライセンス
```

</details>

## 🗺️ ロードマップと既知の制限

**現時点で分かっている制限**

* 初期のコード：自身のテストのデータと `examples/` の小さなファイルでしか試していません。取り込み形式は CSV の部品一覧だけで、ライブラリへのリンクは手書きの 2 ファイルの索引でしか試しておらず、索引はどのピンがどのパッドにつながるかを示しません。

**次のステップ**

* 他のインポーター、シンボルのどのピンがどのパッドに対応するか、データシート（`docs/NOT_YET.md` を参照）、そして実際のプロジェクトの部品表での実行。

## 🌍 言語

README とテキストは、英語、スペイン語、フランス語、イタリア語、ドイツ語、中国語、日本語、ヨーロッパポルトガル語で提供されています。

## 🔗 関連プロジェクト

* [EH3D-DOCS](https://github.com/JuanenRac/EH3D-DOCS)：スイートの地図、アーキテクチャ、規約、共有チェック
* 計画中の関係（未構築）（EH3D-COMMON, EH3D-PHOENIX-PCB, EH3D-DESIGN-VERIFIER, EH3D-THERMAL-LAB）：[docs/DEPENDENCIES.md](docs/DEPENDENCIES.md) を参照

## 📚 ドキュメント

* [スイートの規約](https://github.com/JuanenRac/EH3D-DOCS/blob/main/docs/CONVENTIONS.md)
* [変更履歴](CHANGELOG.md)
* [スコープ](docs/SCOPE.md)： このプログラムの目的、行わないこと、決して判断しないこと。
* [要件](docs/REQUIREMENTS.md)： 機能の一覧、それぞれの状態、それを示すテスト。
* [状況](docs/STATUS.md)： 存在するもの、足りないもの、まだ未決のこと。
* [まだ対象外](docs/NOT_YET.md)： このバージョンに含めなかった良いアイデア。
* [リポジトリ変更の規則](AGENTS.md)： リポジトリを変更する人のための規則。

## 🤝 コントリビュートとコミュニティ

* プル リクエストの前に `python -I tools/ci_validate.py` と基盤のテストを実行してください。すべて通る必要があります。[CONTRIBUTING.md](CONTRIBUTING.md) と[行動規範](CODE_OF_CONDUCT.md)を参照してください。
* README は 8 言語あります。文章を変更するときは 8 つのファイルすべてを変更し、2 つの図は `docs/architecture.json` と `docs/structure.json` から `tools/make_architecture.py` と `tools/make_structure.py` で描画します。
* 脆弱性は非公開で報告してください：[SECURITY.md](SECURITY.md)。質問、アイデア、報告：electrohobby3d@gmail.com（[SUPPORT.md](SUPPORT.md)）。

## 👤 作者

**JuanenRac (Electro Hobby 3D)** · electrohobby3d@gmail.com

## 📜 ライセンス

ソフトウェア：GPL-3.0-or-later。[LICENSE](LICENSE) を参照。スイートのハードウェア設計には CERN OHL-S を使います。
