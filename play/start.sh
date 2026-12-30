#!/usr/bin/env bash
# Makes the branch `start` for players: all the puzzles, cases and documents, and only the code of
# day 0. It writes one commit on that branch, on top of the last one, so that a player can pull new
# days. It does not touch your files and it does not push.
#
#   play/start.sh [commit]
set -euo pipefail
cd "$(dirname "$0")/.."; from=$(git rev-parse --verify "${1:-HEAD}^{commit}")
GIT_INDEX_FILE=$(git rev-parse --git-path index-start); export GIT_INDEX_FILE; trap 'rm -f "$GIT_INDEX_FILE"' EXIT; rm -f "$GIT_INDEX_FILE"
git read-tree "$from"
git rm -r -q --cached crates site play docs/trials README.md Cargo.lock
git read-tree --prefix=crates/chips-plugin/ "$from:crates/chips-plugin"
for crate in chips chips-core; do git read-tree --prefix="crates/$crate/" "$from:play/start/crates/$crate"; done
git update-index --add --cacheinfo "100644,$(git rev-parse "$from:play/start/Cargo.lock"),Cargo.lock"
# The guide moves two folders up, so its links do too.
guide=$(git show "$from:play/start/README.md" | sed 's#](../../#](#g' | git hash-object -w --stdin)
git update-index --add --cacheinfo "100644,$guide,README.md"
tree=$(git write-tree); parent=$(git rev-parse -q --verify refs/heads/start || true)
if [ -n "$parent" ] && [ "$(git rev-parse "$parent^{tree}")" = "$tree" ]; then echo "start is up to date"; exit; fi
last=$(git ls-tree --name-only "$from:days" | grep -E '^[0-9]' | tail -1)
commit=$(git commit-tree "$tree" ${parent:+-p "$parent"} -m "The days up to ${last%%-*}, with the code of day 0")
git update-ref refs/heads/start "$commit" "${parent:-}"
echo "start is $commit"
