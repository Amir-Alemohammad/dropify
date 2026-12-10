#!/usr/bin/env bash
# Generates the small audio fixtures used by the Rust tests.
# Usage: scripts/make-fixtures.sh <output-folder>
# Existing files are skipped, so the script is idempotent. Delete files to regenerate.
set -euo pipefail

if [[ $# -ne 1 ]]; then
  echo "usage: $0 <output-folder>" >&2
  exit 1
fi

OUT="$1"
SHORT_SECONDS=3
LONG_SECONDS=150
SEEK_SECONDS=5
BITEXACT=(-fflags +bitexact -flags:a +bitexact -map_metadata -1)
WORK_DIR="$(mktemp -d)"
trap 'rm -rf "$WORK_DIR"' EXIT

mkdir -p "$OUT/named"

# tone <seconds> <output> <ffmpeg output options...>: a 440 Hz sine tone.
tone() {
  local seconds="$1" file="$2"
  shift 2
  if [[ -e "$file" ]]; then
    return
  fi
  ffmpeg -hide_banner -loglevel error -y \
    -f lavfi -i "sine=frequency=440:duration=${seconds}" \
    "${BITEXACT[@]}" "$@" "$file"
}

tone "$SHORT_SECONDS" "$OUT/tone-cbr.mp3" -c:a libmp3lame -b:a 128k
tone "$LONG_SECONDS" "$OUT/tone-vbr.mp3" -c:a libmp3lame -q:a 9 -ac 1 -ar 22050
# No Xing/Info header: the seek table must be built from frame headers alone.
tone "$SEEK_SECONDS" "$OUT/tone-vbr-noxing.mp3" -c:a libmp3lame -q:a 9 -ac 1 -ar 22050 -write_xing 0
tone "$SHORT_SECONDS" "$OUT/tone.m4a" -c:a aac -b:a 64k
tone "$SHORT_SECONDS" "$OUT/tone.flac" -c:a flac
tone "$SHORT_SECONDS" "$OUT/tone.ogg" -c:a libvorbis -q:a 2
tone "$SHORT_SECONDS" "$OUT/tone.wav" -c:a pcm_s16le -ar 8000 -ac 1
tone "$SHORT_SECONDS" "$OUT/tone-opus.ogg" -c:a libopus -b:a 32k
tone "$SHORT_SECONDS" "$OUT/tagged.mp3" -c:a libmp3lame -b:a 64k \
  -id3v2_version 3 -metadata title="Nightfall" -metadata artist="Sara Vahdat"
tone "$SHORT_SECONDS" "$OUT/junk-title.mp3" -c:a libmp3lame -b:a 64k \
  -id3v2_version 3 -metadata title="junk-title"

if [[ ! -e "$OUT/cover.m4a" ]]; then
  cover="$WORK_DIR/cover.jpg"
  ffmpeg -hide_banner -loglevel error -y \
    -f lavfi -i "color=c=red:s=64x64:d=1" -frames:v 1 \
    "${BITEXACT[@]}" "$cover"
  ffmpeg -hide_banner -loglevel error -y \
    -f lavfi -i "sine=frequency=440:duration=${SHORT_SECONDS}" -i "$cover" \
    "${BITEXACT[@]}" -map 0:a -map 1:v -c:a aac -b:a 64k -c:v copy \
    -disposition:v attached_pic "$OUT/cover.m4a"
fi

if [[ ! -e "$OUT/truncated.mp3" ]]; then
  head -c 10240 "$OUT/tone-cbr.mp3" > "$OUT/truncated.mp3"
fi

if [[ ! -e "$OUT/named/1779036482_Kavian - Lantern.mp3" ]]; then
  cp "$OUT/tone-cbr.mp3" "$OUT/named/1779036482_Kavian - Lantern.mp3"
fi
