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

if command -v rsvg-convert >/dev/null 2>&1; then
  renderer=rsvg
elif command -v convert >/dev/null 2>&1; then
  renderer=imagemagick
else
  echo "need rsvg-convert (apt: librsvg2-bin) or ImageMagick convert (apt: imagemagick)" >&2
  exit 1
fi

render() { # <size> <file>
  local size=$1 out=$outdir/$2
  if [ "$renderer" = rsvg ]; then
    rsvg-convert -w "$size" -h "$size" -o "$out" "$svg"
  else
    # density 384 gives a raster of about 2700 px (30 MB), sharp enough for 512 px output; 1200 needed about 290 MB.
    convert -background none -density 384 "$svg" -resize "${size}x${size}" -strip -depth 8 -define png:color-type=6 "$out"
  fi
}

render 32 32x32.png
render 64 64x64.png
render 128 128x128.png
render 256 128x128@2x.png
render 256 256x256.png
render 512 512x512.png
render 512 icon.png
