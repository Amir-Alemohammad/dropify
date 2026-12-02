#!/usr/bin/env bash
# Render the Dropify app icon PNGs from the logo SVG.
# Usage: scripts/make-icons.sh <svg> <outdir>
set -euo pipefail

if [ "$#" -ne 2 ]; then
  echo "usage: $0 <svg> <outdir>" >&2
  exit 1
fi
svg=$1
outdir=$2
[ -f "$svg" ] || { echo "missing svg: $svg" >&2; exit 1; }
mkdir -p "$outdir"

render() { # <size> <file>
  local size=$1 out=$outdir/$2
  if command -v rsvg-convert >/dev/null 2>&1; then
    rsvg-convert -w "$size" -h "$size" -o "$out" "$svg"
  else
    convert -background none -density 1200 "$svg" -resize "${size}x${size}" -strip -depth 8 -define png:color-type=6 "$out"
  fi
}

render 32 32x32.png
render 64 64x64.png
render 128 128x128.png
render 256 128x128@2x.png
render 256 256x256.png
render 512 512x512.png
render 512 icon.png
