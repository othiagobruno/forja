#!/bin/sh
# astcenc (ARM-software/astc-encoder, Apache-2.0): compressor de texturas ASTC usado pelo `forja build` (peca 17).
# Aprovado pelo usuario so dentro do projeto: baixa o release oficial na versao fixa, confere o SHA-256 e guarda em
# tools/astcenc/<versao>/ (ignorada pelo git; ou $FORJA_TOOLS/astcenc/<versao>/). Nada de brew, nada no PATH. Imprime o caminho do executavel.
# Uso: sh scripts/tools/astcenc.sh
set -eu
cd "$(dirname "$0")/../.."
VERSAO=5.7.1
case "$(uname -s)-$(uname -m)" in
  Darwin-*)        ZIP=astcenc-$VERSAO-macos-universal.zip; SHA=cb2dd75e33fcc12ebaae9e2230649e30da10c152b029a6d2f3440f6d45ed5c45 ;;
  Linux-x86_64)    ZIP=astcenc-$VERSAO-linux-x64.zip;       SHA=f1d576f0801e7701548da78d782f4bf70dfde3673a238d1a2ac0ebd3511b2f37 ;;
  Linux-aarch64)   ZIP=astcenc-$VERSAO-linux-arm64.zip;     SHA=d87287e02e3fd335334dace5a6a1ffcb705ed5aa9d5a5c5624fa50860f665fde ;;
  *) echo "astcenc: sistema sem release conhecido ($(uname -s) $(uname -m))" >&2; exit 1 ;;
esac
# FORJA_TOOLS: where to keep it (the installed Forja.app uses ~/Library/Caches/Forja/tools; the app itself stays read-only).
DIR=${FORJA_TOOLS:-$PWD/tools}/astcenc/$VERSAO
achar() { find "$DIR" -type f -name 'astcenc*' ! -name '*.zip' -perm -u+x 2>/dev/null | sort | head -1; }
EXE=$(achar)
if [ -z "$EXE" ]; then
  # FORJA_NO_DOWNLOAD: only says where it is.
  [ -z "${FORJA_NO_DOWNLOAD:-}" ] || { echo "astcenc: not on this computer yet" >&2; exit 1; }
  mkdir -p "$DIR"
  TMP="$DIR/$ZIP.parcial"
  curl -fsSL --retry 2 -o "$TMP" "https://github.com/ARM-software/astc-encoder/releases/download/$VERSAO/$ZIP"
  GOT=$(shasum -a 256 "$TMP" | cut -d' ' -f1)
  if [ "$GOT" != "$SHA" ]; then rm -f "$TMP"; echo "astcenc: SHA-256 nao confere ($GOT); nada foi instalado" >&2; exit 1; fi
  unzip -q -o "$TMP" -d "$DIR"
  rm -f "$TMP"
  EXE=$(achar)
  [ -n "$EXE" ] || { echo "astcenc: o pacote nao trouxe o executavel" >&2; exit 1; }
fi
echo "$EXE"
