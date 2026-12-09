# GridCraft（ikotera フォーク）計画書（PLAN）

- 作成日: 2026-12-09（作業の開始は 2026-11-15。経緯は [ikotera/handover.md](ikotera/handover.md)）
- 状態: S0 完了。S1（R-009: 行の高さと Wrap Text の表示を Excel に合わせる）に着手（2026-12-10）
- 現在の版: ikotera-v0.1.0（§10。本家の版 `Cargo.toml`（2026-12-09 時点で 0.20.0）は触らない）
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
| R-009 | 同じファイルを Excel と GridCraft で開いたときの表示の違い（行間の空白など）を Excel に合わせる。特に Wrap Text で、セル B20・D9 などが2行になるべきところ1行しか表示されない不具合 | 高 | 計画済 | S1 | 2026-12-10 に原文が更新された（「行間の空白」、B20 が追加、比較の画面が2枚に）。対象のブックと画面は §8.5。本家の規則でコードを書くエージェントは Excel を操作しない（AGENTS.md 23。§9.2 Q5） |

---

## 8. 実装ステップ

設計日: 2026-12-09。

### 8.1 構成

```text
GridCraft/                       本家のワークスペースそのまま（Cargo.toml の版は本家のもの）
├── crates/ui-egui/src/fonts.rs  フォントの走査・太さ・一覧（独自の修正の中心）
├── crates/ui-egui/src/app/fonts.rs     走査の開始
├── crates/ui-egui/src/ribbon/home.rs   Font 欄の一覧
├── PLAN.md・WISHLIST.md         このフォークの計画と要望
└── ikotera/                     フォーク固有のファイル（update.sh・handover.md）
```

独自のコミットの一覧: `git log --oneline --no-merges main..ikotera/main`。

### 8.2 ステップ一覧

| Step | 内容 | 主な要望 | 完了条件 | 版 |
|---|---|---|---|---|
| S0 | フォーク化（ブランチ＋merge）、更新スクリプト、フォントの修正3件、PLAN・引継書 | R-001〜R-008 | 単体テスト・clippy が通り、`GridCraft Dev.app` で日本語フォントの表示・一覧・太さを確かめた【完了】 | ikotera-v0.1.0 |
| S1 | 行の高さの自動の見積もりと Wrap Text の描画を Excel に合わせる（§8.5） | R-009 | 対象のブックで、B20・D9 が2行で全部読め、1行の行が Excel 並みに詰まる | ikotera-v0.2.0（予定） |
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

---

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

---

## 12. 気づきの台帳（distill 待ち）

| 日付 | 気づき | 出自（Step・R） | 状態 |
|---|---|---|---|
| 2026-11-15 | macOS のダウンロード型フォント（游ゴシック・游明朝・Osaka・クレー等）は `/System/Library/AssetsV2/com_apple_MobileAsset_Font*` にあり、`/System/Library/Fonts`・`/Library/Fonts`・`~/Library/Fonts` だけを走査するアプリからは見えない | S0・R-005 | 候補 |
| 2026-11-15 | 日本語フォントは太さを `W0`〜`W9`（Hiragino Sans）やファイルごとの `Regular`（YuGothic Medium/Bold）で表し、スタイル名からは太さが分からない。OS/2 の `usWeightClass` を使わないと、全部が 400 とみなされ、走査の順で太い書体が標準に選ばれる | S0・R-006 | 候補 |
| 2026-11-15 | ビルド時だけ当てるパッチファイルの方式は、本家の変更で黙って当たらなくなり、修正が抜けたままビルド・入れ替えされる（実際に起きた）。中断で当たったまま残ることもある。ブランチ＋merge にして、衝突したら止める方が安全 | S0・R-008 | 候補 |
| 2026-11-15 | macOS の `ls` は日本語のファイル名を NFD で出すので、NFC の文字列で `grep` すると一致しない（`ヒラギノ` が見つからない）。`iconv -f UTF-8-MAC -t UTF-8` を通すか `find -iname` を使う | S0 | 候補 |
| 2026-12-09 | 本家 0.20.0 から、control channel の `ui.screenshot` などの保存先は automation の書き込み先（既定 `~/Documents/ArtCraft/Agents/GridCraft`）の中に限られる。外のパスは `automation path rejected` で拒まれる | S0 | 対象外（GridCraft 固有。引継書 §5.3 に反映） |
| 2026-11-15 | egui のアプリは、本家の control channel（`gridcraft-cli send <port> engine.execute …`・`ui.screenshot`）でセルに文字と書体を入れて撮れば、利用者の画面を使わずにフォントの描画を比べられる | S0 | 対象外（GridCraft 固有） |

---

## 13. 変更履歴

| 日付 | 内容 |
|---|---|
| 2026-12-09 | 初版作成（パッチファイル方式から、非公開リポジトリ＋ブランチ＋merge の方式へ移行） |
| 2026-12-09 | R-009 を転記。本家 0.20.0 での確認と計測を追記 |
| 2026-12-10 | R-009 の原文の更新を転記。原因を調べ S1 を計画（§8.5） |
