# GridCraft（ikotera フォーク）計画書（PLAN）

- 作成日: 2026-12-09（作業の開始は 2026-11-15。経緯は [ikotera/handover.md](ikotera/handover.md)）
- 状態: S2 完了（2026-12-26。R-010: BOM の無い Shift_JIS(CP932) の CSV・テキストの文字化けを直した）。S1 は完了（2026-12-10。R-009）。次は未計画（§8.2 の候補）
- 現在の版: ikotera-v0.3.0（§10。本家の版 `Cargo.toml`（2026-12-09 時点で 0.20.0）は触らない）
- 参照アプリ: macOS の書体の扱い（Font Book・Pages・Numbers のフォントメニュー）。表計算としての参照は本家の方針どおり Microsoft Excel
- 参考実装: 本家 [storytold/gridcraft](https://github.com/storytold/gridcraft)（MIT OR Apache-2.0）

本書は、GridCraft の非公開フォーク [ikotera/gridcraft](https://github.com/ikotera/gridcraft) で、本家に入っていない修正（主に日本語・macOS のフォント）を持ち続けるための単一の計画書（唯一の正本）である。要望の原文は [WISHLIST.md](WISHLIST.md)、引継ぎに要る経緯・手順は [ikotera/handover.md](ikotera/handover.md) に置く。進め方は dotfiles の `shared-references/dev/workflow.md` に従い、フォーク固有の違いは §9.1 に書く。

関係する文書（索引）:

| 文書 | 内容 |
|---|---|
| [ikotera/handover.md](ikotera/handover.md) | 引継書。経緯・現状・日々の手順・衝突の直し方・確認の仕方・注意点 |
| [ikotera/update.sh](ikotera/update.sh) | 本家の取り込み → ビルド → `/Applications/GridCraft Dev.app` への入れ替え |
| [AGENTS.md](AGENTS.md) | 本家のエージェント規則（本家の写し。編集しない） |
| `ROADMAP.md`・`docs/` | 本家の計画と設計（読むだけ） |

---

## 1. 目的と基本方針

### 1.1 目的

本家 GridCraft を、利用者の macOS 環境（日本語）で日常的に使えるようにする。本家の頻繁な更新（数日で100コミット以上）に追従しながら、本家にまだ無い修正をこのフォークで持ち、`/Applications/GridCraft Dev.app` として使う。

### 1.2 基本方針

| 方針 | 内容 |
|---|---|
| 本家との差分を小さく保つ | 独自の修正は機能ごとのコミットにし、本家のファイルに触れる量を抑える。本家に取り込まれた修正は外す（[[下流フォークの差分最小化]]・[[パッチスタック]]） |
| 本家へ戻せるものは戻す | 汎用的な修正は本家への PR の候補にする（[[Upstream first]]）。出すかは利用者が決める（§9.2 Q3） |
| 省資源 | フォントの走査など起動時の処理を計測し、§11 に記録する |
| 堅牢・安全 | 本家の取り込みで衝突したら止め、ビルド・入れ替えをしない（前の版が残る）。公式配布版 `GridCraft.app` は置き換えない |
| 技術 | 本家のまま（Rust・egui/eframe）。本家の規則（[AGENTS.md](AGENTS.md)）に従う |

### 1.3 技術選定と理由

本家の技術をそのまま使うので選定は無い。フォークの運用の形だけを選んだ。

| 候補 | 判定 | 理由 |
|---|---|---|
| ブランチ＋merge（`main` は本家の写し、作業は `ikotera/main`） | 採用 | 衝突を git の3方向マージで直せ、直した結果がコミットに残る。force push が要らない |
| パッチファイル（`dotfiles/bin/patches/*.patch` をビルド時だけ当てる） | 廃止（〜2026-12-09） | 本家の変更で黙って当たらなくなり、修正が抜けたままビルドされた（§12） |
| ブランチ＋rebase | 不採用 | knowledge-base の [[パッチスタック]] は個人用フォークには rebase を勧める（意見）が、自動の更新スクリプトで毎回 force push・途中の衝突の再開が要るため、merge にした |

### 1.4 前提知識（knowledge-base）

- [[GitHubのフォーク運用]] — フォークの形（origin＝自分、upstream＝本家、`main` は本家の追従専用）をこの MOC に合わせた
- [[フォークとブランチの使い分け]] — `main` に直接コミットせず作業ブランチで育てる方針の根拠
- [[パッチスタック]] — 独自変更を機能ごとのコミット列で持つ。rebase と merge の比較（§1.3）
- [[下流フォークの差分最小化]]・[[Upstream first]] — 本家のファイルに触れる量を抑え、汎用の修正は本家へ戻す

---

## 2. 対象範囲

| 区分 | 内容 |
|---|---|
| 主な対象 | フォント（日本語フォント・macOS のダウンロード型フォント・太さの選択・フォントの一覧）。本家の取り込み・ビルド・インストールの自動化 |
| 対象外 | 本家の機能開発全般、Windows・Linux・Web 版の確認、署名・公証（ad-hoc 署名のまま） |
| 動作環境 | macOS 27（Apple Silicon）。ビルドは cargo 1.96 |

---

## 3. 参照アプリと UI 方針

| 項目 | 参照 | このフォーク | 状態 |
|---|---|---|---|
| 折り返しの行の間隔・行の高さ | Excel（利用者が撮った画面。§8.5） | インストール済みの書体は OS/2 の Windows の ascent＋descent を1行とし、行の高さを実際の折り返しの行数で合わせる | 完了（S1） |
| フォントの一覧 | Pages・Numbers のフォントメニュー（インストール済みの書体をすべて並べる） | リボンの Font 欄に、インストール済みのファミリーを英語名（日本語名）で並べ、日本語名でも絞り込める | 完了（S0） |
| 太さの選択 | CSS Fonts の太さの照合 | 標準＝400 に最も近い太さ、太字＝700 以上で最も近い太さ | 完了（S0） |
| 版の表示位置 | ― | `Info.plist` の `GridCraftForkVersion` だけ。画面には未表示（§9.2 Q1） | 未決 |

---

## 4. 仕様

### 4.1 ブランチとリモート

- 決定: `origin` = `ikotera/gridcraft`（非公開）、`upstream` = `storytold/gridcraft`（push 先は `DISABLED` にして誤送信を防ぐ）。`main` は `upstream/main` の写しで早送りだけ。作業は `ikotera/main`（GitHub の既定ブランチ）。本家への PR を出すときは `main` から `fix/…` を切り、PLAN などフォーク固有のファイルを含めない。
- 決定理由: §1.3。
- 受け入れる欠点と対策: merge の履歴は独自差分が見えにくい → `git log --no-merges main..ikotera/main` で独自コミットの一覧が出る。

### 4.2 フォーク固有のファイルの置き場所

- 決定: `PLAN.md`・`WISHLIST.md` はリポジトリ直下（共通規約）。それ以外のフォーク固有のファイルは `ikotera/` にまとめる。本家の `AGENTS.md` は編集しない。`CLAUDE.md`（本家は `@AGENTS.md` の1行）に、PLAN と引継書を読む指示を足す。
- 決定理由: 本家のファイルと名前がぶつからず、取り込みで衝突しない。
- 受け入れる欠点と対策: `CLAUDE.md` を本家が変えると衝突しうる → 1行の追記なので直すのは容易。Codex 等 `AGENTS.md` だけを読むエージェントには、依頼文で引継書を指定する（引継書の冒頭に記載）。

### 4.3 フォントの修正（S0）

- 決定:
  1. デスクトップ版でインストール済みフォントの走査を開始する（本家では一度も開始されず、インストール済みのフォントが一覧にも描画にも使われなかった。本家 issue #3032、未マージの PR #974）。
  2. macOS の `/System/Library/AssetsV2/com_apple_MobileAsset_Font*`（ダウンロード型）と `…/PreinstalledAssetsV2/InstallWithOs/com_apple_MobileAsset_Font*` を走査の対象に足す。
  3. 太さは、スタイル名に太さの語が無ければ OS/2 の `usWeightClass` を使い、役割ごとの書体を CSS Fonts の照合で選ぶ。
  4. リボンの Font 欄を、決まった17個から、インストール済みの全ファミリーにする。日本語名があれば「英語名（日本語名）」と表示する。名前が `.` で始まる書体は隠す。
- 決定理由: 本家の挙動を実物とコードで確かめた（[ikotera/handover.md](ikotera/handover.md) の経緯）。
- 受け入れる欠点と対策: 走査で約1 GB を読む（約2秒、裏のスレッド）→ §8.2 の候補 C3。Hiragino Sans の標準は W4（macOS の慣習は W3）→ §9.2 Q2。

### 4.4 行の高さと折り返しの表示（S1）

- 決定:
  1. インストール済みの書体（バインドされた役割）で折り返すセルは、1行の高さを書体の OS/2 の `usWinAscent`＋`usWinDescent`（egui の描く字の ascent・descent より小さければそちら）とし、行をその間隔で上から積む（`fonts::LineMetrics`・`grid::cell_paint::LineBox`）。行が見えるかは、その行の箱が行に収まるかで決める。内蔵の書体（代わりの書体で描くもの）は本家のまま。
  2. 行の高さの自動調整は、UI が `Session::text_layout`（`CellTextLayout`）で、描くときと同じ幅・書体で折り返した行数と 1. の高さを渡す。行の高さ＝行数 ×（1行の高さを切り上げた値と本家の1行の行の高さの大きい方）。UI の無い CLI・MCP は本家の見積もりのまま。
  3. インストール済みの書体はブックを開いた後にバインドされるので、書体の組が入れ替わって有効になった後に、開いている各ブックの折り返しの行を1回だけ測り直す（`Session::refit_wrapped_rows`）。高さが本家の見積もりと一致する行（GridCraft が書いた高さ、または開くときの見積もり）は上下どちらにも合わせ、それ以外（Excel が書いた高さ等）は伸ばすだけ。取り消しの段を作らず、保存済みのブックを未保存にしない。
- 決定理由: §8.5 の結果。指揮役の方針（`docProps/app.xml` の Application が GridCraft のブックだけ縮める）は、本家の試験が「他のアプリのブック」を GridCraft の書き出し（Application=GridCraft）で作っているため、`open_never_shrinks_taller_auto_rows` 等を壊す。そこで「本家の見積もりで再現できる高さか」で見分ける形にした（xlsx の読み込みは変えていない）。
- 受け入れる欠点と対策: 測り直しは取り消しの履歴の外なので、その後に「元に戻す」と前の高さの写しに戻ることがある → 書体の組が変わったときだけ起きる。見積もりと偶然同じ高さを Excel が書いていた行は、測った高さに置き換わる → 測った高さは描く行数に合うので、表示は崩れない。1回の測り直しで描画と同じ組版をする回数は 20,000 セルまで（超えた分は本家の見積もり）。

### 4.5 Shift_JIS の読み込み（S2）

- 決定:
  1. `gridcraft-xlsx` に `decode_text`（`crates/xlsx/src/decode.rs`）を置き、BOM がある・UTF-8 として正しい場合は今までどおり、それ以外は、encoding_rs の Shift_JIS（Windows-31J）で置換文字なしに読め、かつ日本語らしい根拠がある場合だけ採用し、他は外部 crate `craft-csv` の `decode_text`（Windows-1252/1256）に任せる。CSV の読み込み（`read_csv_with_report`）と、engine の HTML 判定（`io.rs`）は同じ関数を通る。ファイルのバイト列を文字にする経路はほかに無い（MCP の `from_csv` は `read_csv_with_report` を通る。JSON の判定だけ `from_utf8_lossy`）。
  2. 根拠: 2バイト文字のうち、かな・全角・CJK 記号・JIS 第1水準の漢字（先頭バイト 0x81〜0x97）が1つ以上あり、先頭バイト 0x98 以上の漢字（西欧の `ção` や `é`+ASCII 英字も作る）が強い根拠の2倍以内、日本語以外の2バイト文字が5%以下。半角カナだけのファイルは、3文字以上で、ASCII 英字に接する割合が2割以下、かつ `craft-csv` がアラビア語と読まないとき（アラビア語と読まれても、12文字以上で 0xE0 以上の文字を1つも含まないなら半角カナ）。`craft-csv` がアラビア語と読むときは、2バイト文字が強い根拠のみ2つ以上で半角カナが4分の1以下のときだけ Shift_JIS。末尾が2バイト文字の途中で切れた断片（HTML の先頭の判定）は、切れた1バイトを無視して判定する。
  3. 保存（`write_csv`）は UTF-8・BOM なしのまま変えない。CP932 で開いた CSV を保存すると UTF-8（BOM なし）になる。Excel（日本語環境）で開くと文字化けしうるので、必要なら BOM 付きの保存を別の要望にする。
- 決定理由: 外部 crate `craft-csv` には CP932 が無く（本家の依存。変えない）、Shift_JIS の CSV が Windows-1252 の文字化けになっていた。
- 受け入れる欠点と対策: 次は推測での判定の限界。① 短い（11文字以下の）半角カナだけのファイルは `craft-csv` がアラビア語と読めばアラビア語のまま（同じバイトの別の読みで区別できない）。② 先頭バイト 0x98 以上の稀な漢字だけのファイルは Shift_JIS と判定しない。③ 大文字の欧文アクセント文字だけ（ÄÖÜ 等）が3つ以上続く短い欧文は半角カナと読まれうる。④ 依存の追加: encoding_rs 0.8（`Cargo.lock` に reqwest 経由で既にある。ライセンスは `(Apache-2.0 OR MIT) AND BSD-3-Clause`。本家の standards/licences.md はこのリポジトリに無く、載っているかは未確認。AGENTS.md 26 に従い、本家へ PR を出すときに確認する）。

---

## 5. 安全策

| 対象 | 対策 |
|---|---|
| 本家の取り込み | 衝突したら `git merge --abort` して止まる。ビルド・入れ替えはしない |
| 作業中の変更 | 未コミットの変更がある、または `ikotera/main` 以外のブランチなら、更新スクリプトは何もせず止まる |
| 公式配布版 | `/Applications/GridCraft.app` は触らない。フォーク版は `GridCraft Dev.app`（ID `ai.storyteller.gridcraft.dev`） |
| 古い版 | 入れ替えの前の `GridCraft Dev.app` はゴミ箱へ移す |
| 本家への誤送信 | `upstream` の push 先を `DISABLED` にしている |
| 設定・ログ | 公式版と共通（`~/Library/Application Support/GridCraft/`） |

---

## 6. 未検証事項

| 項目 | 確認方法 |
|---|---|
| Windows で作った Excel ファイルの日本語フォント名（例: `游ゴシック`・`ＭＳ Ｐゴシック`・`メイリオ`）が macOS の書体に対応付くか（推測: Mac 側の名前が `YuGothic`／`游ゴシック体` などで一致しない） | 日本語のフォント名を持つ xlsx を開き、セルの描画と Font 欄の表示を見る |
| `Osaka` を指定すると英字が等幅になる（推測: 同名を持つ OsakaMono が選ばれている） | `fonts::faces_named` の結果を単体テストか control channel で確かめる |
| 走査を足したことによる起動直後の CPU・メモリの増え方（ファイルを読む時間だけを測った値しか無い） | `footprint`・`ps` で走査中と後を測る |
| 公式版（0.19.1）にも走査の不具合があるか（推測: ある） | 公式版で Zapfino 等を指定して描画を見る |
| S1: Excel の折り返しの行の間隔が OS/2 の Windows の ascent＋descent に合うのは、比べた1書体（UD新ゴコンデ80）だけ（他の書体は推測） | 利用者にヒラギノ・游ゴシック等の折り返しのセルを Excel で撮ってもらい、行の高さを比べる |
| S1: CLI・MCP（UI の無い経路）では、日本語の折り返しの行数を本家の見積もりが1行多く数えうる | `gridcraft-cli` で同じブックを開いて保存し、行の ht を見る |

---

## 7. ユーザー要望

### 7.1 ユーザーによる要望（WISHLIST.md）

要望の原文は [WISHLIST.md](WISHLIST.md) に書く。書式は1行に1要望で行頭にハイフンを付けず、要望の間に空白行を1行挟む。補足は空白行を挟まずに改行し、半角スペース2つで字下げした `- ` の箇条書きにする。

### 7.2 管理ルール

- WISHLIST.md を元に1行1要望。ID は `R-連番`。要望の原文は書き換えない。チャットでの依頼は WISHLIST.md に足してから 7.3 に転記する。
- 優先度: `必須`／`高`／`中`／`低`。状態: `未着手`／`検討中`／`計画済`／`完了`／`見送り`。

### 7.3 AI が管理する要望一覧

| ID | 要望 | 優先度 | 状態 | 対応ステップ | 備考 |
|---|---|---|---|---|---|
| R-001 | 最新版への同期とコンパイルをワンステップで | 必須 | 完了 | S0 | `gridcraft-update`。2026-11-15 に作成し、S0 で merge 方式に作り直した |
| R-002 | ビルド後に Applications へインストール | 高 | 完了 | S0 | 公式版を残すため `GridCraft Dev.app` として並べる（利用者の選択） |
| R-003 | macOS にインストールされている日本語フォントが使えない | 必須 | 完了 | S0 | 原因は本家の不具合（走査が開始されない）。craft-fonts の組み込みも公式と同じにした |
| R-004 | インストール済みフォントを読み込む修正を当てる | 必須 | 完了 | S0 | コミット `f9bc61e5` |
| R-005 | AssetsV2・ダウンロード型のフォントを使え、プルダウンから選べる | 高 | 完了 | S0 | コミット `d1d656d8` |
| R-006 | 意図せず太字になる不具合の修正 | 高 | 完了 | S0 | 同上。OS/2 の太さと CSS の照合 |
| R-007 | 新しいプロジェクトとして管理 | 高 | 完了 | S0 | 非公開リポジトリ `ikotera/gridcraft` |
| R-008 | お勧めの方針（ブランチ＋merge）へ移行し、引継書を作る | 高 | 完了 | S0 | [ikotera/handover.md](ikotera/handover.md) |
| R-009 | 同じファイルを Excel と GridCraft で開いたときの表示の違い（行間の空白など）を Excel に合わせる。特に Wrap Text で、セル B20・D9 などが2行になるべきところ1行しか表示されない不具合 | 高 | 完了 | S1 | ikotera-v0.2.0。対象のブックで1行の行が 18pt、D9・B20 等が 36pt に2行とも表示（§8.5 の結果）。アプリの実画面での確認は利用者に依頼（オフスクリーンの描画で確認済み）。本家の規則でコードを書くエージェントは Excel を操作しない（AGENTS.md 23。§9.2 Q5） |
| R-010 | BOM の無い Shift_JIS(CP932) の日本語 CSV・テキストが文字化けする不具合の修正（銀行の明細など） | 高 | 完了 | S2 | ikotera-v0.3.0。原文は利用者の口頭の依頼で、WISHLIST.md には未転記（利用者が追記する）。§4.5・§8.6 |

---

## 8. 実装ステップ

設計日: 2026-12-09。

### 8.1 構成

```text
GridCraft/                       本家のワークスペースそのまま（Cargo.toml の版は本家のもの）
├── crates/ui-egui/src/fonts.rs  フォントの走査・太さ・一覧（独自の修正の中心）
├── crates/ui-egui/src/app/fonts.rs     走査の開始
├── crates/ui-egui/src/ribbon/home.rs   Font 欄の一覧
├── crates/ui-egui/src/grid/cell_paint.rs・quadrant.rs  折り返しの行の間隔（S1）
├── crates/engine/src/cmd.rs・io.rs     行の高さの自動調整と書体のバインド後の測り直し（S1）
├── PLAN.md・WISHLIST.md         このフォークの計画と要望
└── ikotera/                     フォーク固有のファイル（update.sh・handover.md）
```

独自のコミットの一覧: `git log --oneline --no-merges main..ikotera/main`。

### 8.2 ステップ一覧

| Step | 内容 | 主な要望 | 完了条件 | 版 |
|---|---|---|---|---|
| S0 | フォーク化（ブランチ＋merge）、更新スクリプト、フォントの修正3件、PLAN・引継書 | R-001〜R-008 | 単体テスト・clippy が通り、`GridCraft Dev.app` で日本語フォントの表示・一覧・太さを確かめた【完了】 | ikotera-v0.1.0 |
| S1 | 行の高さの自動の見積もりと Wrap Text の描画を Excel に合わせる（§4.4・§8.5） | R-009 | 対象のブックで、B20・D9 が2行で全部読め、1行の行が Excel 並みに詰まる【完了。オフスクリーンの描画で確認】 | ikotera-v0.2.0 |
| S2 | BOM の無い Shift_JIS(CP932) の CSV・テキストを日本語として読む（§4.5・§8.6） | R-010 | 日本語の CP932 の CSV が文字化けなく開く。西欧語・アラビア語・UTF-8 の既存の読みが変わらない【完了。実データの照合と単体テストで確認】 | ikotera-v0.3.0 |
| C1（候補） | Windows の日本語フォント名（游ゴシック・ＭＳ Ｐゴシック・メイリオ等）を macOS の書体に対応付ける | ― | 日本語名を持つ xlsx が意図した書体で描画される | 未計画 |
| C2（候補） | `Osaka` が等幅の書体で描画される件の確認と修正 | ― | §6 | 未計画 |
| C3（候補） | 走査の省資源化（name・OS/2 の表だけを読む。今は1ファイルを丸ごと読み、AssetsV2 だけで約1 GB） | ― | 走査の時間と読み込み量を §11 で比べる | 未計画 |
| C4（候補） | フォークの版を画面に表示する | ― | §9.2 Q1 | 未計画 |
| C5（候補） | 修正を本家へ PR として送る | ― | §9.2 Q3 | 未計画 |

### 8.3 順序の根拠

- 候補はいずれも利用者の要望がまだ無い。C1 は日本語の xlsx を使うと最初に当たる可能性が高い（推測）ので、要望があれば先に置く。

### 8.4 S0 の詳細

- 経緯と確かめたことは [ikotera/handover.md](ikotera/handover.md) の「経緯」に時系列で書いた。
- 確認（2026-11-15 に本家 0.19.1 の上で、2026-12-09 に移行後の 0.20.0 の上で再確認。`GridCraft Dev.app`、control channel で入力してスクリーンショットで比較）: Hiragino Sans は標準の太さで表示、太字指定で太字。Hiragino Mincho ProN・YuMincho・YuGothic・Klee・Osaka が各書体で表示。Font 欄で「ヒラギノ」「游明朝」で絞り込んで選べる。
- 単体テスト: `cargo test -p gridcraft-ui-egui --lib fonts::`（足した3件を含む）。clippy: `cargo clippy -p gridcraft-ui-egui --all-targets --no-deps -- -D warnings`。`--no-deps` を付けるのは、手元の clippy 1.96 で本家の `gridcraft-xlsx` に既存の指摘（`nonminimal_bool`）があり、依存を含めると落ちるため（本家の問題。フォークでは直さない）。
- 制限: 本家の全チェック（`cargo xtask ci`: wasm・layers・assets 等）はまだ流していない。

### 8.5 S1 の調査（2026-12-10、指揮役）

- 対象: リポジトリ直下の `医薬品台帳{ht}.xlsx` のシート「薬理学的療法 (2)」。比較の画面は直下の `image.png`（Excel）・`image_1.png`（GridCraft）。どれも個人のデータなので `.git/info/exclude` で commit から外している（本家の `.gitignore` は変えない）。
- ブックは GridCraft で保存されたもの（`docProps/app.xml` の Application が GridCraft）。行 2〜8 等は `ht="33.75"`、行 4・9・16・20 は `ht="48"` で、どれも `customHeight` が無い。これらは GridCraft が保存時に自動の見積もりで書いた高さ（推測ではなく式から逆算: 12pt の折り返しセルで 2 行＝45px＝33.75pt、3 行＝64px＝48pt）。
- 違い1（行間の空白）: Excel は `customHeight` の無い行を開くときに計算し直し、1行の行を既定の高さ近くまで縮める（画面の比較から。行 2〜8 と既定の行 18 が同じ高さ）。GridCraft は開くときの自動調整が「伸ばすだけ」（`open_never_shrinks_taller_auto_rows` 等の本家の試験）で、保存した高さが残る。さらに見積もり（`crates/engine/src/cmd.rs` の `wrapped_line_count` と `cmd/format/sizes.rs` の `approx_text_width`）が日本語の行を Excel より1行多く数えている（推測: 全角を 1em とし、列の幅から 6px しか引かない等）。
- 違い2（2行目が見えない）: 上詰めの折り返しは、セルに収まりきる行だけを描く（`crates/ui-egui/src/grid/quadrant.rs` の `wrapped_text_clip`）。D9 は行の高さ 64px に対して、書体（A-OTF UD Shin Go Con80 Pr6）の1行の高さと上の余白の合計が大きく、2行目がわずかに収まらず描かれない（画面では2行目の字の上端が点のように見える）。Excel は同じ書体で、それより低い行に2行を描いている。

#### 結果（2026-12-10、S1 の実装）

原因（実測・計算。推測は明記）:

| 項目 | 値 | 出所 |
|---|---|---|
| 書体（Con80 Pr6 R）の hhea | ascent 880・descent −120・lineGap 1000（1000 単位/em） | フォントの表を読んだ |
| 同じ書体の OS/2 | usWinAscent 1168・usWinDescent 324（計 1.492 em）。全角の字幅 800（0.8 em） | 同上 |
| egui の1行（12pt＝16px） | ascent＋descent＋lineGap＝2.0 em＝32px。行間の空き 16px が各行の下に付く | epaint の `font_face.rs`（`row_height`） |
| D9 の2行に要る高さ（直す前） | 上の余白 1.5px＋32px×2＝65.5px ＞ 行 64px → 2行目は描かれない | 計算と画像（before） |
| 本家の見積もり | 全角を 1 em、行の高さ＝⌈16×1.22×行数＋5⌉。0.8 em の書体で1行に収まる文を2行と数え、1行の行を 45px、2行の行を 64px にした（保存された ht の 33.75pt・48pt と一致） | `cmd.rs` の式 |
| 開くときの調整 | 伸ばすだけなので、保存された 45px・64px が残った | `io.rs` |
| Excel の画面 | 1行の行 ≈ 50 物理px、2行の行（9・16・20）≈ 98〜102 物理px（比 2.0）。1行の行は既定の 18pt の行と同じ。12pt の行の間隔が 18pt＝1.5 em で、Windows の ascent＋descent（1.492 em）に合う | `image.png` の帯の境目を数えた。Excel の式そのものは未確認（推測） |

変えたこと（§4.4）:

- `crates/ui-egui/src/fonts.rs`: バインドした書体ごとに OS/2 の Windows の ascent・descent（`LineMetrics`）を記録。
- `crates/ui-egui/src/grid/cell_paint.rs`・`quadrant.rs`: インストール済みの書体の折り返しを、その高さの行箱（`LineBox`、物理画素に切り下げ）で上から積み、収まる行箱だけを描く（`place_wrapped`）。内蔵の書体は本家のまま。
- `crates/engine/src/lib.rs`・`cmd.rs`: `CellTextLayout`（UI が折り返しの行数と1行の高さを答える）と `Session::text_layout`。行の自動調整は答えがあればそれを使う（1回の調整で 20,000 セルまで）。
- `crates/engine/src/io.rs`・`lib.rs`: `Session::refit_wrapped_rows`（書体のバインド後の測り直し。見積もりどおりの高さの行は上下に、他は伸ばすだけ。取り消しの段なし・未保存にしない）。`crates/ui-egui/src/app/fonts.rs` が書体の組が有効になった後に各ブックへ1回呼ぶ。
- 本家の `wrapped_line_count`・`approx_text_width` は変えていない。変えると、以前の GridCraft が保存した高さ（今回のブックの 45px・64px）が「見積もりどおりの高さ」と見分けられなくなり、縮められないため。CLI・MCP では本家の見積もりのまま（日本語の行を1行多く数える問題は残る。§6）。

確かめた数値（オフスクリーンの描画 `snapshot --scale 2`、シートの拡大 120%×表示の倍率 0.8＝0.96。物理px は 2 倍）:

| 行 | 直す前 | 直した後 | Excel（`image.png`） |
|---|---|---|---|
| 1行の行（2〜8・10〜15・17〜19） | 45px（帯 86 物理px） | 24px＝18pt（帯 44〜49 物理px） | 18pt（既定の行と同じ高さ） |
| 行 4 | 64px（帯 124 物理px） | 24px | 1行 |
| 行 9・16・20 | 64px | 48px＝36pt（帯 92〜94 物理px）。D9・B20・G16 は2行とも表示 | 2行。1行の行の2倍 |
| D9 の2行目 | 描かれない | 描かれる | 描かれる |

確認（2026-12-10）: `cargo test -p gridcraft-engine` は lib 1295 passed・1 ignored ほか全部 ok、`cargo test -p gridcraft-ui-egui --lib` は 439 passed、`cargo clippy -p gridcraft-ui-egui --all-targets --no-deps -- -D warnings` は通過、`cargo xtask layers` は「OK: 19 crates, no layering violations」。`cargo clippy -p gridcraft-engine …` は本家の `crates/engine/src/cmd/sheet.rs:809` の既存の指摘（`nonminimal_bool`、このフォークは触っていない）1件で止まる（§8.4 の xlsx と同じ種類。直さない）。`cargo xtask ci` の他の検査（wasm・assets 等）は流していない。

試験（足したもの。どれも直す前のコードでは API が無く通らない）: engine `wrapped_rows_fit_the_lines_the_front_end_lays_out`・`refitting_lays_out_rows_that_hold_only_the_estimate_and_only_grows_others`、ui-egui `grid::tests::wrapped_lines_spaced_by_a_line_box_all_show_in_a_row_of_that_many_boxes`・`fonts::tests::bound_faces_carry_their_excel_line_box`。本家の試験は変えていない。

未確認: `GridCraft Dev.app` の実画面での確認（オフスクリーンの描画は同じ `SheetApp` の処理を通るが、利用者の画面での確認はしていない）。他の書体（ヒラギノ・游ゴシック等）で Excel の行の間隔と合うか。

---

### 8.6 S2 の調査と結果（2026-12-26）

- 原因（事実）: `craft-csv`（storytold/craft-libs `crates/csv/src/decode.rs`）の `decode_text` が、BOM → UTF-8/16、UTF-8 として正しければそのまま、それ以外は Windows-1256（アラビア判定）か Windows-1252 で、CP932 が無い。GridCraft は `crates/xlsx/src/csv.rs` でこれを再公開し、CSV と HTML の読みが使っていた。
- 実データでの確認: 利用者の銀行の明細（CP932、CRLF、12,988 バイト、178 行）を新しい `decode_text` で読み、Python の cp932 の復号結果と全文が一致（9,667 文字、置換文字 0）。`craft-csv` はこのファイルをアラビア語とは読まない。CSV として開くと、セル 712 個（文字 181・数値 531）。内容は PLAN・試験・報告に書かない（原本は変更しない・commit しない）。
- 列の幅（未解決。報告のみ）: 利用者の画面で 8 桁の日付（20260101 の形）が `2E+07` と出る。CSV の読み込みは列幅を設定せず、既定の幅（64px）で描く。General の数値は幅に合わせて（`format_general_fit`、`cell_paint.rs`）桁を減らし、入らなければ指数表記になる。8 桁が入る幅は文字幅（`char_w`）に依るので、日本語の環境で既定の書体の1文字が 7.5px を超えるために指数表記になると推測する（推測。画面では未確認）。CSV に限らず全ての数値に起きうる話で、直すなら描画側（既定の列幅・文字幅の見積もり）を触るため、小さく安全とは言えず今回は直していない。Excel が CSV を開くとき列幅を広げるかは、本家の規則で Excel を操作できないので未確認。


## 9. 未決事項

### 9.1 決定済み

| ID | 論点 | 決定 |
|---|---|---|
| D1 | 公開範囲 | 非公開リポジトリ（利用者の選択、2026-12-09）。GitHub の「フォーク」機能ではなく新規の非公開リポジトリに push したので、GitHub 上で本家とはつながっていない |
| D2 | 共通規約との違い: push 先 | 共通規約の「`main` へ直接 push」は、このリポジトリでは `ikotera/main` に読み替える。`main` は本家の写し |
| D3 | 共通規約との違い: 版 | 本家の `Cargo.toml` の版は変えない（取り込みのたびに衝突するため）。フォークの版は PLAN §10 と接頭辞付きのタグ `ikotera-vX.Y.Z` で管理し、`bump_version.sh` は使わない |
| D4 | 本家の取り込み方 | merge（§1.3）。更新スクリプトが毎回自動で行い、衝突したら止まる |
| D5 | インストール先 | `/Applications/GridCraft Dev.app`（公式版と並べる。利用者の選択、2026-11-15） |
| D6 | フォントの組み込み | 公式リリースと同じ版の craft-fonts を組み込む（`release.yml` の `craft-fonts-ref`、`CRAFT_FONTS_REQUIRED=1`）。利用者の選択、2026-11-15 |

### 9.2 未決

| ID | 論点 | 選択肢 | AI の推奨 |
|---|---|---|---|
| Q1 | フォークの版を画面に常に表示するか（共通規約は常時表示を求める） | ウィンドウのタイトルに付ける／About だけ／表示しない | タイトルの末尾に付ける（本家のファイルを1か所だけ変える）。それまでは `GridCraftForkVersion` と更新スクリプトの出力で確かめる |
| Q2 | Hiragino Sans の標準の太さ | W4（CSS の照合どおり、今の実装）／W3（macOS の慣習） | W4 のまま。違和感があれば W3 にする |
| Q3 | 修正を本家へ送るか | 送る（PR #974 へのコメント・新しい PR）／送らない | 送る。差分が減り、取り込みの衝突も減る。送るときは本家の AGENTS.md（claim・テスト・PR の書式）に従う |
| Q4 | R-009 の対象のファイル | ― | 解決（2026-12-10）: 利用者がリポジトリ直下に置いた（§8.5）。以前の画面は `plan/excel/screenshots/` |
| Q5 | Excel との比べ方（本家の規則 23: コードを書くエージェントは Excel を操作しない・その中身を読まない） | 利用者が Excel の画面を撮って渡す／Excel を操作する別のエージェントが振る舞いの仕様だけを書く | 利用者が撮った画面を使う（Q4 の画像を受け取り済み）。追加の比較が要るときも利用者に撮ってもらう |

---

## 10. 版の履歴

版はフォーク独自（D3）。ステップごとに MINOR、修正だけなら PATCH を上げ、タグ `ikotera-v<版>` を付けて `git push origin ikotera/main --follow-tags` する。

| 版 | 日付 | 内容 |
|---|---|---|
| ikotera-v0.1.0 | 2026-12-09 | S0: フォーク化、更新スクリプト、フォントの修正3件（本家 `4d18aaad`＝0.20.0 の上） |
| ikotera-v0.2.0 | 2026-12-10 | S1（R-009）: インストール済みの書体の折り返しを Excel の行の間隔で描き、行の高さを実際の折り返しで合わせる・書体のバインド後に測り直す |
| ikotera-v0.3.0 | 2026-12-26 | S2（R-010）: BOM の無い Shift_JIS(CP932) の CSV・テキストを日本語として読む（`gridcraft-xlsx` の `decode_text`、encoding_rs を依存に追加） |

---

## 11. 性能の上限と計測記録

### 11.1 上限

| 項目 | 上限 | 計測方法 |
|---|---|---|
| 起動時のフォントの走査（裏のスレッド） | 3 秒以下 | ファイルの読み込みの時間、またはログ |
| 更新スクリプト（本家の変更が少ないとき） | 5 分以下 | `time gridcraft-update` |

### 11.2 計測記録

| 日付 | 項目 | 条件 | 結果 |
|---|---|---|---|
| 2026-11-15 | 初回のフルビルド（`cargo build --release`） | M 系 Mac、空の target | 6分41秒 |
| 2026-11-15 | craft-fonts 付きの初回のパッケージ化＋入れ替え | aarch64、空の target/aarch64 | 5分36秒 |
| 2026-11-15 | UI のクレートだけ変えたときの更新 | 同上、差分ビルド | 2分32秒〜2分38秒 |
| 2026-11-15 | AssetsV2 のフォントを全部読む時間 | 約140ファイル・約1 GB（64 MiB 超は除外）、`cat` で読み捨て | 1.8〜2.0 秒（ファイルを読む時間だけ。走査そのものは未計測） |
| 2026-12-09 | `GridCraft Dev.app` の大きさ | craft-fonts を組み込んだ aarch64 版 | 133 MB（公式の Universal 版は 172 MB） |
| 2026-12-09 | 本家の版が上がった後の更新（0.19.1 → 0.20.0、ほぼ全体の再ビルド） | `gridcraft-update` の全工程 | 10分46秒（release のビルドは 10分16秒）。上限 5 分は本家の変更が少ないときの目安で、版の更新を含む回は超える |
| 2026-12-10 | オフスクリーンの描画 `snapshot`（release） | 初回（examples の release は未ビルド）／engine と ui-egui を変えた後 | 25分07秒／8分00秒 |
| 2026-12-10 | 試験のビルドと実行 | `cargo test -p gridcraft-engine --lib`（絞り込み）／`cargo test -p gridcraft-ui-egui --lib`（絞り込み）、dev のほぼ初回 | 10分42秒／23分21秒（実行はどちらも 1 秒未満） |

---

## 12. 気づきの台帳（distill 待ち）

| 日付 | 気づき | 出自（Step・R） | 状態 |
|---|---|---|---|
| 2026-11-15 | macOS のダウンロード型フォント（游ゴシック・游明朝・Osaka・クレー等）は `/System/Library/AssetsV2/com_apple_MobileAsset_Font*` にあり、`/System/Library/Fonts`・`/Library/Fonts`・`~/Library/Fonts` だけを走査するアプリからは見えない | S0・R-005 | 候補 |
| 2026-11-15 | 日本語フォントは太さを `W0`〜`W9`（Hiragino Sans）やファイルごとの `Regular`（YuGothic Medium/Bold）で表し、スタイル名からは太さが分からない。OS/2 の `usWeightClass` を使わないと、全部が 400 とみなされ、走査の順で太い書体が標準に選ばれる | S0・R-006 | 候補 |
| 2026-11-15 | ビルド時だけ当てるパッチファイルの方式は、本家の変更で黙って当たらなくなり、修正が抜けたままビルド・入れ替えされる（実際に起きた）。中断で当たったまま残ることもある。ブランチ＋merge にして、衝突したら止める方が安全 | S0・R-008 | 候補 |
| 2026-11-15 | macOS の `ls` は日本語のファイル名を NFD で出すので、NFC の文字列で `grep` すると一致しない（`ヒラギノ` が見つからない）。`iconv -f UTF-8-MAC -t UTF-8` を通すか `find -iname` を使う | S0 | 候補 |
| 2026-12-09 | 本家 0.20.0 から、control channel の `ui.screenshot` などの保存先は automation の書き込み先（既定 `~/Documents/ArtCraft/Agents/GridCraft`）の中に限られる。外のパスは `automation path rejected` で拒まれる | S0 | 対象外（GridCraft 固有。引継書 §5.3 に反映） |
| 2026-12-10 | egui（CSS と同じ）の1行は ascent＋descent＋lineGap。モリサワの A-OTF 等の日本語書体は hhea の lineGap が 1 em あり、1行が 2 em になる。Excel の行の間隔は OS/2 の Windows の ascent＋descent（この書体で 1.49 em）に合う（比べたのは1書体） | S1・R-009 | 候補 |
| 2026-12-10 | 書体を後から読み込むアプリでは、ファイルを開いた時点の行の高さの見積もりが書体を知らない。書体が有効になった後に1回測り直す。保存された高さが「自分の見積もり」か否かは、ファイルの作成アプリ名ではなく、自分の見積もりで再現できるかで見分ける（作成アプリ名は試験用の他社ファイルも自前の書き出しで作るため当てにならない） | S1・R-009 | 候補 |
| 2026-12-26 | 文字コードの推測は、実データの有無でなく「他の読みで同じバイトが何になるか」で根拠を選ぶ。Shift_JIS は é+ASCII 英字・ção が漢字の2バイト文字になり、アラビア語（1256）の連続バイトは半角カナになる。先頭バイトが 0x81〜0x97（かな・全角・第1水準の漢字）の文字を強い根拠にし、0x98 以上は弱い根拠にすると、西欧語を誤判定しにくい | S2・R-010 | 候補 |
| 2026-11-15 | egui のアプリは、本家の control channel（`gridcraft-cli send <port> engine.execute …`・`ui.screenshot`）でセルに文字と書体を入れて撮れば、利用者の画面を使わずにフォントの描画を比べられる | S0 | 対象外（GridCraft 固有） |

---

## 13. 変更履歴

| 日付 | 内容 |
|---|---|
| 2026-12-09 | 初版作成（パッチファイル方式から、非公開リポジトリ＋ブランチ＋merge の方式へ移行） |
| 2026-12-09 | R-009 を転記。本家 0.20.0 での確認と計測を追記 |
| 2026-12-10 | R-009 の原文の更新を転記。原因を調べ S1 を計画（§8.5） |
| 2026-12-10 | S1 を実装（§4.4・§8.5 の結果）。ikotera-v0.2.0 |
| 2026-12-26 | R-010 を転記。原因を調べ S2 を実装（§4.5・§8.6）。ikotera-v0.3.0 |
