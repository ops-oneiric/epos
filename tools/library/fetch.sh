#!/usr/bin/env bash
# Fetch the reader's library sources (PLAN §5.5, D14) at pinned commits.
#
#   tools/library/fetch.sh [DEST]      # default DEST: data/sources/library
#
# Each source is a sparse, blob-filtered clone holding only the folders the
# library uses (library/works.toml names the files). Licences: see
# data/sources/LICENSES.md, "Library texts". Then:
#
#   python3 tools/library/extract.py data/sources/library data/build/library
set -euo pipefail

dest=${1:-data/sources/library}
mkdir -p "$dest"

# name  url  commit  sparse paths...
fetch() {
  local name=$1 url=$2 sha=$3
  shift 3
  local dir="$dest/$name"
  if [ ! -d "$dir/.git" ]; then
    git clone --quiet --filter=blob:none --no-checkout "$url" "$dir"
  fi
  git -C "$dir" sparse-checkout set --no-cone "$@"
  git -C "$dir" fetch --quiet origin "$sha" 2>/dev/null || true
  git -C "$dir" checkout --quiet --detach "$sha"
  echo "$name: $(git -C "$dir" rev-parse --short HEAD)"
}

# Perseus canonical-greekLit (CC BY-SA 4.0): Euripides (0006), Sophocles
# (0011), Homer (0012), Xenophon (0032), Plato (0059), Aeschylus (0085),
# Aristotle (0086).
fetch perseus https://github.com/PerseusDL/canonical-greekLit.git \
  8eaad8b8140c96ff6dbbb3aa750af81b88e46807 \
  /license.md \
  /data/tlg0006/ /data/tlg0011/ /data/tlg0012/ /data/tlg0032/ \
  /data/tlg0059/ /data/tlg0085/ /data/tlg0086/

# First1KGreek (CC BY-SA 4.0): the Septuagint (Swete) and more Aristotle.
fetch first1k https://github.com/OpenGreekAndLatin/First1KGreek.git \
  ed91552c52530c8f5a3ddf2dd767e899372a804c \
  /license.md /data/tlg0527/ /data/tlg0086/

# Nestle 1904 New Testament (text public domain; XML markup CC BY-SA 4.0).
fetch nestle https://github.com/biblicalhumanities/Nestle1904.git \
  713f28a3b7d4d66132f5aa809fa223fe79762e5d \
  /README.md /xml/
