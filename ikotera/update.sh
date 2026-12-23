#!/usr/bin/env bash
# ikotera/gridcraft（storytold/gridcraft の非公開フォーク）を本家の最新に追従させ、
# craft-fonts を組み込んで .app にビルドし、/Applications に「GridCraft Dev.app」として入れる。
# 公式配布版の GridCraft.app は残す。運用の全体は ikotera/handover.md を参照。
#
# 使い方: ikotera/update.sh [--no-sync] [--no-install] [--run [アプリへの引数...]]
#   --no-sync     本家の取り込みと push をせず、今の ikotera/main をそのままビルドする
#   --no-install  ビルドだけ行い、/Applications へは入れない
#   --run         最後にアプリを起動する（--run より後ろの引数はアプリへ渡す）
# 環境変数:
#   GRIDCRAFT_DIR    フォークのクローン先（既定: このスクリプトの1つ上のフォルダ）
#   CRAFT_FONTS_DIR  craft-fonts のクローン先（既定: ~/Github/_external/craft-fonts）
#
# ブランチの役割:
#   main          本家 upstream/main の写し。早送りでだけ更新し、コミットしない
#   ikotera/main  普段使う作業ブランチ。独自の修正・PLAN.md・WISHLIST.md を置く。本家は merge で取り込む
set -euo pipefail

HERE="$(cd "$(dirname "$(readlink "$0" || echo "$0")")" && pwd)"
DIR="${GRIDCRAFT_DIR:-$(cd "$HERE/.." && pwd)}"
FONTS_URL="https://github.com/storytold/craft-fonts.git"
FONTS="${CRAFT_FONTS_DIR:-$HOME/Github/_external/craft-fonts}"
WORK=ikotera/main
DEST="/Applications/GridCraft Dev.app"
DEV_ID="ai.storyteller.gridcraft.dev"

SYNC=1
INSTALL=1
RUN=0
while [ $# -gt 0 ]; do
  case "$1" in
    --no-sync) SYNC=0; shift ;;
    --no-install) INSTALL=0; shift ;;
    --run) RUN=1; shift; break ;;
    -h | --help) sed -n '2,16p' "$0"; exit 0 ;;
    *) echo "unknown argument: $1" >&2; exit 2 ;;
  esac
done

g() { git -C "$DIR" "$@"; }

# ---- 前提の確認 ---------------------------------------------------------------------------------
branch="$(g branch --show-current)"
if [ "$branch" != "$WORK" ]; then
  echo "!! $DIR は $branch ブランチです。$WORK に切り替えてから実行してください（作業中のブランチは勝手に切り替えません）。" >&2
  exit 1
fi
if [ -n "$(g status --porcelain)" ]; then
  echo "!! $DIR に未コミットの変更があります。commit するか git stash で退避してから再実行してください。" >&2
  g status --short >&2
  exit 1
fi

# ---- 本家の取り込み ------------------------------------------------------------------------------
if [ "$SYNC" = 1 ]; then
  echo "==> fetch: upstream（storytold/gridcraft）と origin（ikotera/gridcraft）"
  g fetch -q --prune upstream
  g fetch -q --prune origin
  # main は本家の写し: 早送りでだけ進める（ローカルの main にコミットがあれば止まる）
  g fetch -q . upstream/main:main
  g push -q origin main
  # 別の場所から ikotera/main に push された変更を先に取り込む
  if g rev-parse -q --verify "origin/$WORK" >/dev/null; then
    g merge -q --ff-only "origin/$WORK"
  fi
  before="$(g rev-parse --short HEAD)"
  new="$(g rev-list --count "HEAD..main")"
  if [ "$new" = 0 ]; then
    echo "    本家の新しいコミットはありません"
  else
    echo "==> merge: 本家の $new コミットを $WORK に取り込む"
    if ! g merge -q --no-edit -m "Merge upstream main into $WORK" main; then
      g merge --abort || true
      cat >&2 <<EOF
!! 本家の取り込みで衝突しました。取り込みは取り消し、何もビルドしていません（入っているアプリは前の版のまま）。
   衝突を直すには:
     cd "$DIR" && git merge main
     （衝突したファイルを直して git add → git commit → テスト → git push origin ${WORK}）
   直したら、もう一度このスクリプトを実行してください。衝突の直し方は ikotera/handover.md の「本家の取り込み」を参照。
EOF
      exit 1
    fi
    echo "    $before -> $(g rev-parse --short HEAD)"
  fi
  g push -q origin "$WORK"
fi

# ---- craft-fonts（公式リリースと同じ版に固定。版は release.yml から読む） --------------------------
FONTS_REF="$(sed -n 's/^ *craft-fonts-ref: *\([0-9a-f]\{7,40\}\).*/\1/p' "$DIR/.github/workflows/release.yml" | head -1)"
if [ -z "$FONTS_REF" ]; then
  echo "!! release.yml から craft-fonts-ref を読めませんでした" >&2
  exit 1
fi
if [ ! -d "$FONTS/.git" ]; then
  echo "==> clone: $FONTS_URL -> $FONTS"
  git clone -q "$FONTS_URL" "$FONTS"
fi
if [ -n "$(git -C "$FONTS" status --porcelain)" ]; then
  echo "!! $FONTS に未コミットの変更があります" >&2
  exit 1
fi
echo "==> craft-fonts @ ${FONTS_REF:0:8}"
git -C "$FONTS" fetch -q origin
git -C "$FONTS" checkout -q --detach "$FONTS_REF"

# ---- build: 本家の packaging/macos/package.sh（簡易署名, この Mac の CPU 向け） -------------------
ARCH="$(uname -m)"
[ "$ARCH" = arm64 ] && ARCH=aarch64
echo "==> build: package.sh --arch ${ARCH}（$(g describe --tags --always --match 'ikotera-v*')）"
CRAFT_FONTS_DIR="$FONTS" CRAFT_FONTS_REQUIRED=1 "$DIR/packaging/macos/package.sh" --arch "$ARCH"
APP="$DIR/target/macos-package/GridCraft.app"
echo "==> 完了: $APP"
echo "    CLI: $DIR/target/$ARCH-apple-darwin/release/gridcraft-cli"

# ---- install: 「GridCraft Dev.app」として公式版と並べる -------------------------------------------
if [ "$INSTALL" = 1 ]; then
  if pgrep -qf "$DEST/Contents/MacOS/"; then
    echo "!! GridCraft Dev が起動中です。終了してから再実行してください（ビルドは完了済み。--no-sync で再ビルドせずに入れ直せる）。" >&2
    exit 1
  fi
  STAGE="$DIR/target/macos-package/dev-install"
  rm -rf "$STAGE"
  mkdir -p "$STAGE"
  ditto "$APP" "$STAGE/GridCraft Dev.app"
  PLIST="$STAGE/GridCraft Dev.app/Contents/Info.plist"
  # 公式版と別のアプリとして扱われるよう ID と表示名を変える（設定フォルダは共通）
  plutil -replace CFBundleIdentifier -string "$DEV_ID" "$PLIST"
  plutil -replace CFBundleName -string "GridCraft Dev" "$PLIST"
  plutil -replace CFBundleDisplayName -string "GridCraft Dev" "$PLIST"
  plutil -replace GridCraftForkVersion -string "$(g describe --tags --always --match 'ikotera-v*')" "$PLIST"
  # Info.plist を変えたので、package.sh と同じ設定で署名し直す
  ENT="$DIR/packaging/macos/entitlements.plist"
  codesign --force --sign - --timestamp=none --options runtime --entitlements "$ENT" \
    "$STAGE/GridCraft Dev.app/Contents/MacOS/GridCraft"
  codesign --force --sign - --timestamp=none --options runtime --entitlements "$ENT" "$STAGE/GridCraft Dev.app"
  codesign --verify --strict --deep "$STAGE/GridCraft Dev.app"
  # 旧版はゴミ箱へ（取り消せるように）
  if [ -e "$DEST" ]; then
    mv "$DEST" "$HOME/.Trash/GridCraft Dev $(date +%Y%m%d-%H%M%S).app"
  fi
  ditto "$STAGE/GridCraft Dev.app" "$DEST"
  rm -rf "$STAGE"
  /System/Library/Frameworks/CoreServices.framework/Frameworks/LaunchServices.framework/Support/lsregister -f "$DEST" || true
  echo "==> install: ${DEST}（$(g describe --tags --always --match 'ikotera-v*')）"
fi

if [ "$RUN" = 1 ]; then
  if [ "$INSTALL" = 1 ]; then
    exec "$DEST/Contents/MacOS/GridCraft" "$@"
  else
    exec "$APP/Contents/MacOS/GridCraft" "$@"
  fi
fi
