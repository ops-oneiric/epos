#!/usr/bin/env bash
# Encode audio/masters/*.wav to audio/aac/*.m4a (AAC, 96 kbps, mono) on the
# Mac, checking each master's format first. See audio/README.md.
set -euo pipefail
cd "$(dirname "$0")/../.."
command -v afconvert >/dev/null || { echo "afconvert not found: run this on a Mac"; exit 1; }

status=0
shopt -s nullglob
for wav in audio/masters/*.wav; do
  name=$(basename "$wav" .wav)
  out="audio/aac/$name.m4a"
  info=$(afinfo "$wav")
  # afinfo: "Data format:     1 ch,  48000 Hz, Int24" (wording varies a little)
  if ! grep -q "1 ch" <<<"$info"; then echo "$name: not mono"; status=1; continue; fi
  if ! grep -q "48000 Hz" <<<"$info"; then echo "$name: not 48 kHz"; status=1; continue; fi
  if command -v ffmpeg >/dev/null; then
    # Integrated loudness should be about -16 LUFS, true peak at most -1 dBTP.
    stats=$(ffmpeg -nostats -i "$wav" -af ebur128=peak=true -f null - 2>&1 | tail -12)
    lufs=$(grep -E "^\s+I:" <<<"$stats" | awk '{print $2}')
    peak=$(grep -E "^\s+Peak:" <<<"$stats" | tail -1 | awk '{print $2}')
    echo "$name: ${lufs} LUFS, true peak ${peak} dBTP"
    awk -v l="$lufs" -v p="$peak" 'BEGIN { exit !(l < -18 || l > -14 || p > -1) }' &&
      echo "  warning: aim for about -16 LUFS and a true peak of at most -1 dBTP"
  fi
  if [[ -f $out && $out -nt $wav ]]; then continue; fi
  afconvert -f m4af -d aac -b 96000 -c 1 "$wav" "$out"
  echo "$name: $(du -k "$out" | cut -f1) KB"
done
du -sh audio/aac
exit $status
