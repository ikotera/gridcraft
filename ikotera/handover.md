# 引継書: GridCraft の ikotera フォーク

- 更新日: 2026-12-26
- 対象: このリポジトリ（[ikotera/gridcraft](https://github.com/ikotera/gridcraft)、非公開）で作業するエージェントと利用者
- 計画の正本は [PLAN.md](../PLAN.md)、要望の原文は [WISHLIST.md](../WISHLIST.md)。本書は経緯・手順・注意点をまとめた補助の文書で、食い違ったら PLAN.md を正とする

> **作業を始める前に**: PLAN.md（とくに §8.2・§9）と本書を読む。作業は `ikotera/main` ブランチで行う。`main` にはコミットしない。本家の [AGENTS.md](../AGENTS.md) の規則（パニックしない・クリーンルーム・テスト・ライセンス等）にもそのまま従う。Codex など `CLAUDE.md` を読まないエージェントに任せるときは、依頼文で本書を読むよう指定する。

---

## 1. 一言でいうと

本家 [storytold/gridcraft](https://github.com/storytold/gridcraft)（Rust 製の表計算アプリ）を利用者の Mac で使うために、本家にまだ無い**フォントの修正**を持つ非公開フォーク。`gridcraft-update` を1回実行すると、本家の最新を取り込み、ビルドして `/Applications/GridCraft Dev.app` を入れ替える。

## 2. 現状（2026-12-10）

| 項目 | 状態 |
|---|---|
| 版 | `ikotera-v0.3.0`（本家 0.20.0 の main の上。S0 のフォントの修正、S1 の行の高さ・折り返しの修正、S2 の Shift_JIS の読み込み） |
| 独自の修正 | ① インストール済みフォントの走査を開始（`f9bc61e5`）② AssetsV2 のフォント・Font 欄の一覧・太さの照合（`d1d656d8`）③ 折り返しの行の間隔を Excel に合わせ、行の高さを実際の折り返しで合わせる（S1、PLAN §4.4）④ BOM の無い Shift_JIS(CP932) の CSV・テキストを読む（S2、PLAN §4.5。`crates/xlsx/src/decode.rs`）。一覧は `git log --oneline --no-merges main..ikotera/main` |
| 入っているアプリ | `/Applications/GridCraft Dev.app`（フォーク版、ad-hoc 署名、ID `ai.storyteller.gridcraft.dev`）と `/Applications/GridCraft.app`（公式配布版。触らない） |
| 本家の状況 | 走査の不具合は本家 issue #3032・PR #974（2026-10-13 作成、未マージ、本家の main と衝突中）。AssetsV2 と太さの問題は本家に報告が無い |
| 次の作業 | R-009 を `GridCraft Dev.app` の実画面で利用者に確かめてもらう。ほかの候補は PLAN §8.2 の C1〜C5 と §6 |

## 3. 置き場所

| もの | 場所 |
|---|---|
| フォークのクローン | `~/Github/GridCraft`（macOS は大文字小文字を区別しないので `~/Github/gridcraft` でも同じ） |
| リモート | `origin` = `https://github.com/ikotera/gridcraft.git`（push 先）、`upstream` = `https://github.com/storytold/gridcraft.git`（取得のみ。push 先は `DISABLED`） |
| 更新スクリプト本体 | [ikotera/update.sh](update.sh) |
| 入口のコマンド | `~/.local/bin/gridcraft-update` → `~/Github/dotfiles/bin/gridcraft-update.sh`（クローンが無ければ作ってから `ikotera/update.sh` を呼ぶ） |
| craft-fonts | `~/Github/_external/craft-fonts`（本家の `release.yml` の `craft-fonts-ref` の版に固定して使う。読むだけ） |
| ビルドの成果物 | `target/macos-package/GridCraft.app`、CLI は `target/aarch64-apple-darwin/release/gridcraft-cli`、DMG は `dist/release/` |
| 設定・ログ（公式版と共通） | `~/Library/Application Support/GridCraft/`（ログは `logs/gridcraft.log`） |

## 4. ブランチの役割

```mermaid
flowchart LR
  U["upstream/main<br/>（storytold/gridcraft）"] -->|早送りのみ| M["main<br/>本家の写し。コミットしない"]
  M -->|merge（自動）| W["ikotera/main<br/>独自の修正・PLAN・WISHLIST<br/>GitHub の既定ブランチ"]
  W -->|ビルド・入れ替え| A["/Applications/GridCraft Dev.app"]
  M -->|ここから切る| F["fix/…"] -.->|出すなら| P["本家への PR<br/>（PLAN 等を含めない）"]
```

- フォーク固有のファイルは `PLAN.md`・`WISHLIST.md`（直下）と `ikotera/` の中だけに置く。本家の `AGENTS.md` は編集しない。`CLAUDE.md` には PLAN と本書を読む指示を1段落足している。
- 本家の `Cargo.toml` の版（0.19.1 など）は変えない。フォークの版は PLAN §10 とタグ `ikotera-vX.Y.Z`。

## 5. 日々の手順

### 5.1 更新する（本家の取り込み → ビルド → 入れ替え）

```bash
gridcraft-update
```

- 中で行うこと: `ikotera/main` 上で未コミットの変更が無いか確認 → `upstream` と `origin` を fetch → `main` を本家に早送りして `origin` へ push → `ikotera/main` に `main` を merge して push → craft-fonts を固定の版に → `packaging/macos/package.sh --arch aarch64`（本家のパッケージ化スクリプト）→ `GridCraft Dev.app` に名前と ID を変えて ad-hoc 署名し直し → 古い Dev 版をゴミ箱へ移して入れ替え。
- 選択肢: `--no-sync`（取り込まずに今のブランチをビルド）、`--no-install`、`--run --sample sales`（最後に起動）。
- かかる時間（実測）: 差分ビルドで約2分半、空の target から約6〜7分、本家の版が上がった回は約11分（ほぼ全体の再ビルド）。
- 止まる条件: `ikotera/main` 以外のブランチ、未コミットの変更、merge の衝突、`GridCraft Dev` が起動中。

### 5.2 本家の取り込みで衝突したとき

スクリプトは `git merge --abort` して止まる（アプリは前の版のまま）。直し方:

```bash
cd ~/Github/GridCraft
git merge main
```

1. `git status` で衝突したファイルを見る。独自の修正は `crates/ui-egui/src/fonts.rs`・`crates/ui-egui/src/app/fonts.rs`・`crates/ui-egui/src/ribbon/home.rs` に集まっている。
2. 本家の変更を活かしたうえで、独自の修正の意図（本書 §6）を保つように直す。本家が同じ不具合を直していたら、独自の修正を外す（下の 5.4）。
3. テストを流す（5.3）→ `git add` → `git commit` → `git push origin ikotera/main` → もう一度 `gridcraft-update`。

### 5.3 確かめる

```bash
cargo test -p gridcraft-ui-egui --lib fonts::
```

```bash
cargo clippy -p gridcraft-ui-egui --all-targets --no-deps -- -D warnings
```

- `--no-deps` を付ける理由: 手元の clippy 1.96 では、本家の `gridcraft-xlsx` に既存の指摘（`nonminimal_bool`）があり、依存まで見ると落ちる。フォークの修正とは無関係なので、フォークでは直さない。
- 本家の規則に挙がっている他のチェック（`cargo xtask layers`・`assets`・`wasm` 等）は S0 ではまだ流していない。本家へ PR を出すときは流す。
- 画面での確認（利用者の画面を使わない方法）: control channel を付けて起動し、セルに文字と書体を入れて撮る。

```bash
"/Applications/GridCraft Dev.app/Contents/MacOS/GridCraft" --sample sales --control 7979 &
CLI=~/Github/GridCraft/target/aarch64-apple-darwin/release/gridcraft-cli
$CLI send 7979 engine.execute '{"command":"cell.set","params":{"cell":"A20","input":"Hiragino Sans: 永和の国語 あいう"}}'
$CLI send 7979 engine.execute '{"command":"home.fontName","params":{"range":"A20","name":"Hiragino Sans"}}'
$CLI send 7979 engine.execute '{"command":"home.fontSize","params":{"range":"A20","size":18}}'
$CLI send 7979 ui.screenshot "{\"path\":\"$HOME/Documents/ArtCraft/Agents/GridCraft/shot.png\"}"
```

- 本家 0.20.0 から、`ui.screenshot` の保存先は automation の書き込み先（既定 `~/Documents/ArtCraft/Agents/GridCraft`）の中に限られる。`/tmp` 等は `automation path rejected` で拒まれる。撮った画像は確かめたら消す。

- 画像は 2880×1800（Retina の2倍）。A18〜A30 あたりは標本のブックで空いていて見やすい。Font 欄はおよそ論理座標 (192, 80) で、`ui.click` で開いて `ui.text` で絞り込める。
- 使い終わったら自分が起動したプロセスだけを終わらせる（`pkill -f "GridCraft Dev.app/Contents/MacOS/GridCraft --sample sales --control 7979"`）。保存を求められる変更は保存しない。

### 5.4 本家が同じ修正を取り込んだとき

`git revert <独自のコミット>` で外すか、merge の衝突の解消で本家側を採る。外したら PLAN §7.3・§10 と本書 §2 を直す。

### 5.5 版を上げる

ステップを終えたら PLAN §8.2・§10 を更新して commit し、タグを付けて push する。

```bash
git tag -a ikotera-v0.3.0 -m "S2: …"
git push origin ikotera/main --follow-tags
```

## 6. 経緯（時系列）

確かめた事実と推測を分けて書く。

### 2026-11-15

1. **クローンと更新スクリプト**: 「GridCraft」という名前のリポジトリは複数あり、Rust 製の表計算アプリで当日も更新されていた `storytold/gridcraft` を選んだ（利用者に確認を求めたが異論は無かった）。同期（早送り）と `cargo build --release` を1回で行う `gridcraft-update` を dotfiles に作った。
2. **リリース版との違い**: 公式の v0.19.1 は `release` ブランチのタグで、main とは別の系列。main からのビルドも「0.19.1」と表示されるが、中身は約155コミット新しかった。公式版は craft-fonts を組み込み（`CRAFT_FONTS_REQUIRED=1`）、Universal Binary で署名・公証している。
3. **Applications へのインストールとフォントの組み込み**: 公式版を残すため、`GridCraft Dev.app`（別 ID）として並べる形にした。craft-fonts は公式と同じ版を組み込むことにした（BIZ UD・しっぽり明朝など。名前で選ぶ書体ではなく、文字の代わりの書体として使われる）。本家の `packaging/macos/package.sh` で .app を作る形に変えた。
4. **日本語フォントが使えない原因（事実）**: 本家のデスクトップ版は `SheetApp::setup_context`（`fonts::start_scan` を呼ぶ唯一の場所）を一度も呼ばず、インストール済みのフォントが一切使われていなかった（Zapfino・Avenir Next でも同じ）。本家 issue #3032・PR #974 で既知。走査を開始する1行の修正をパッチとして当てる方式にした。
5. **AssetsV2・一覧・太字（事実）**:
   - 游ゴシック・游明朝・Osaka・クレー・筑紫丸ゴシック・教科書体などは `/System/Library/AssetsV2/com_apple_MobileAsset_Font8/…`、OS に初めから入っている分は `…/PreinstalledAssetsV2/InstallWithOs/com_apple_MobileAsset_Font6/…` にあり、本家の走査の対象外だった。
   - リボンの Font 欄は決まった17個の名前だけだった（`ribbon/home.rs` の `FONTS`）。書式設定のダイアログは `fonts::families()` でインストール済みも並べていた。
   - Hiragino Sans は W0〜W9 の10ファイルで、スタイル名が `W3`・`Regular` のため、本家の判定ではすべて太さ 400 になり、走査の順で太い書体が標準に選ばれていた。各書体の OS/2 の太さを実測した（W0=100、W1=200、W2=250、W3=300 … W9=900。ヒラギノ明朝 ProN は W3=300・W6=600。YuMincho は Medium 500・Demibold 600・Extrabold 800）。
   - 修正後、Hiragino Sans は W4、太字は W7。ヒラギノ明朝・角ゴ ProN は W3／W6。YuMincho は Medium／Extrabold。
6. **確認**: 単体テスト（足した3件を含む17件）と clippy が通った。アプリで、各書体の描画・太字の指定・Font 欄での「ヒラギノ」「游明朝」の絞り込みと選択を確かめた。

### 2026-12-09

7. **パッチ方式の破綻（事実）**: 本家で `ribbon/home.rs` が変わり、2つ目のパッチが当たらなくなっていた。スクリプトは警告だけ出してパッチなしでビルドを続けるため、直近の `GridCraft Dev.app` には AssetsV2・一覧・太さの修正が入っていなかった可能性がある（推測。どの回のビルドからかは未確認）。1つ目のパッチがクローンに当たったまま残っていたこともあった（原因は未確認。中断の可能性）。
8. **移行**: 本家は 0.20.0 に上がっていた。利用者の選択で、非公開リポジトリ `ikotera/gridcraft` を作り、`main`（本家の写し）＋`ikotera/main`（作業）＋自動 merge の形に移した。2つのパッチは3方向マージで本家の最新（`4d18aaad`）に当て直し、それぞれ1コミットにした。`dotfiles/bin/patches/` は廃止し、更新スクリプトの本体をこのリポジトリの `ikotera/update.sh` に移した。

### 2026-12-10

9. **R-009（S1）**: 原因は2つ（事実）。① egui は1行を ascent＋descent＋lineGap で積み、UD新ゴコンデ80 は lineGap が 1 em あるため 12pt の1行が 32px になり、64px の行に2行目が収まらなかった。② 本家の行の高さの見積もりは全角を 1 em と数え（この書体は 0.8 em）、1行に収まる文を2行と数えていた。インストール済みの書体の折り返しを OS/2 の Windows の ascent＋descent で積み、行の高さを UI の実際の折り返しで合わせ、書体のバインド後に1回測り直すようにした（PLAN §4.4・§8.5）。オフスクリーンの描画で、1行の行が 18pt、D9・B20 が 36pt に2行とも表示されることを確かめた。

10. **R-010（S2）**: 原因は外部 crate `craft-csv` の `decode_text` に CP932 が無いこと（BOM → UTF-8/16、他は Windows-1252/1256）。`gridcraft-xlsx` に自前の `decode_text` を置き、Shift_JIS らしい根拠がある場合だけ encoding_rs で読み、他は `craft-csv` に任せた（PLAN §4.5）。実データの銀行明細（CP932）は Python の cp932 復号と全文一致。保存は UTF-8（BOM なし）のまま。8 桁の日付が `2E+07` になる件は、既定の列幅と文字幅の問題と推測し未修正（PLAN §8.6）。

## 7. 注意点

- **本家の規則**: [AGENTS.md](../AGENTS.md) は本家の写しで、パニックしない（`unwrap` 等を使わない）、`unsafe` 禁止、クリーンルーム（他社製品のコード・アセット・文言を写さない。GPL のコードを読まない）、フォントファイルをリポジトリに入れない、テストの書き方などを定めている。フォークの修正もこれに従う（本家へ送れる形を保つため）。
- **本家へ書き込まない**: issue・PR・コメントは利用者が決めてから（PLAN §9.2 Q3）。本家の規則では、着手前に claim のコメントを書くことになっている。
- **非公開**: このリポジトリは非公開。GitHub 上で本家とつながっていない（フォーク機能を使っていない）ので、本家へ PR を出すときは別途、公開のフォークを作るか、`fix/…` ブランチを公開のフォークへ push する必要がある。
- **ad-hoc 署名**: `GridCraft Dev.app` は ad-hoc 署名で、ビルドごとにハッシュが変わる。キーチェーンを使う機能は今のところ無い（未確認）。
- **公式版の自己更新**: 公式版には自己更新の仕組みがある。Dev 版の ID を変えたので、公式版の更新が Dev 版を上書きすることは無いと考えている（推測。未確認）。
- **計測の値**: PLAN §11.2 の走査の時間はファイルを読む時間だけを測った値で、アプリの中の走査そのものは測っていない。

## 8. 引き継ぐ未解決の事項

| 事項 | 詳細 | 参照 |
|---|---|---|
| Windows の日本語フォント名の対応付け | 日本語の xlsx の `游ゴシック`・`ＭＳ Ｐゴシック`・`メイリオ` 等が macOS の書体に対応付くか未確認（推測: 付かない） | PLAN §6・C1 |
| Osaka が等幅で描画される | 同名の OsakaMono が選ばれている可能性（推測） | PLAN §6・C2 |
| 走査の読み込み量 | 1ファイルを丸ごと読む（AssetsV2 だけで約1 GB、約2秒） | PLAN C3 |
| 版の画面表示 | 共通規約は常時表示を求めるが未実装 | PLAN §9.2 Q1 |
| 本家への還元 | PR #974 へのコメント、AssetsV2・太さの新しい PR | PLAN §9.2 Q3 |
| knowledge-base への distill | PLAN §12 の「候補」4件が未 distill | PLAN §12 |
| R-009 の実画面での確認 | オフスクリーンの描画では確認済み。`GridCraft Dev.app` で利用者が確かめる。他の書体で Excel と行の間隔が合うかは未確認 | PLAN §6・§8.5 |
