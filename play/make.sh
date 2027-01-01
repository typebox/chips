#!/usr/bin/env bash
# Makes the repository chips-play for players: all the puzzles, cases and documents, and only the code
# of day 0. It has a history of its own, so no fork of it holds the answers.
#
#   play/make.sh <your copy of chips-play> [--anyway]
#
# It writes one commit on the branch `main` of that copy, when something changed. The message says
# what changed since the last time. It does not push.
set -euo pipefail
to=$(cd "${1:?usage: play/make.sh <your copy of chips-play>}" && pwd); cd "$(dirname "$0")/.."
from=$(git rev-parse HEAD); url=https://github.com/typebox/chips
[ "$(git -C "$to" rev-parse --show-toplevel)" != "$(git rev-parse --show-toplevel)" ] || { echo "$to is not a repository of its own" >&2; exit 1; }
[ "$(git -C "$to" symbolic-ref --short HEAD)" = main ] || { echo "$to is not on the branch main" >&2; exit 1; }
[ "$(git symbolic-ref --short HEAD)" = main ] || { echo "this copy of chips is not on the branch main" >&2; exit 1; }
[ -z "$(git -C "$to" status --porcelain)" ] || { echo "$to has changes that are not in a commit" >&2; exit 1; }
index=$(git rev-parse --git-path index-play); trap 'rm -f "$index"' EXIT; rm -f "$index"; export GIT_INDEX_FILE=$index
git read-tree "$from"
git rm -r -q --cached chips.lock crates site play docs/trials README.md Cargo.lock
git read-tree --prefix=crates/chips-plugin/ "$from:crates/chips-plugin"
for crate in chips chips-core; do git read-tree --prefix="crates/$crate/" "$from:play/start/crates/$crate"; done
git update-index --add --cacheinfo "100644,$(git rev-parse "$from:play/start/Cargo.lock"),Cargo.lock"
# The guide moves two folders up, so its links do too.
guide=$(git show "$from:play/start/README.md" | sed 's#](../../#](#g' | git hash-object -w --stdin)
git update-index --add --cacheinfo "100644,$guide,README.md"
# GitHub reads this file when a player opens chips-play in the browser.
git read-tree --prefix=.devcontainer/ "$from:play/start/.devcontainer"
tree=$(git write-tree); unset GIT_INDEX_FILE

parent=$(git -C "$to" rev-parse -q --verify HEAD || true)
if [ -z "$parent" ]; then
  message="Build chips yourself, one day at a time

The puzzles, the cases and the documents of chips, with only the code of day 0.
The answers are in $url."
else
  git fetch -q "$to" main
  # The last commit says which commit of chips it came from. Without that, it is the work of a person,
  # and this script would take it away.
  last=$(git log -1 --format='%(trailers:key=Made-from,valueonly)' "$parent" | tr -d '[:space:]')
  [ -n "$last" ] || { echo "the last commit of $to does not come from play/make.sh" >&2; exit 1; }
  # An older copy of chips would take the newest texts away from the players.
  if [ "${2:-}" != --anyway ] && [ "$last" != "$from" ]; then
    if ! git cat-file -e "$last^{commit}" 2>/dev/null || git merge-base --is-ancestor "$from" "$last"; then
      echo "chips-play is newer than this copy of chips, so get the newest chips first. Did you write the history again? Then add --anyway." >&2; exit 1
    fi
  fi
  [ "$(git rev-parse "$parent^{tree}")" != "$tree" ] || { echo "chips-play is up to date"; exit; }
  # A rewritten history of chips can lose the last one, and then nothing says what changed.
  changes=
  if git merge-base --is-ancestor "$last" "$from" 2>/dev/null; then
    changes=$(git log --reverse --format='%s' "$last..$from" -- days docs play .github Cargo.toml CONTRIBUTING.md crates/chips-plugin ':!docs/trials' ':!play/*.sh')
  fi
  case $(grep -c . <<<"$changes" || true) in
    0) message="Bring the new state of chips" ;;
    1) message=$changes ;;
    *) message="Bring $(grep -c . <<<"$changes") changes from chips

$(sed 's/^/- /' <<<"$changes")" ;;
  esac
fi
commit=$(git commit-tree "$tree" ${parent:+-p "$parent"} -m "$message" -m "Made-from: $from")
# The other repository takes the commit and updates its files, because it has no changes.
git -C "$to" config receive.denyCurrentBranch updateInstead
git push -q "$to" "$commit:refs/heads/main"
git -C "$to" log -1 --format='chips-play is %h: %s'
