#!/usr/bin/env bash
# Fills the repository chips-play from this one, and pushes it. The pipeline of chips runs this after
# all days pass and the website is there. To look before you push, use `play/make.sh`.
#
#   CHIPS_PLAY_KEY=<private key> play/send.sh [address of chips-play]
set -euo pipefail
cd "$(dirname "$0")/.."
to=${1:-git@github.com:typebox/chips-play.git}
if [ -z "${CHIPS_PLAY_KEY:-}" ]; then
  echo "::warning::The secret CHIPS_PLAY_KEY is not there, so chips-play did not change. Fill it by hand with play/make.sh."
  exit
fi
work=$(mktemp -d); trap 'rm -rf "$work"' EXIT
(umask 077; printf '%s\n' "$CHIPS_PLAY_KEY" | tr -d '\r' > "$work/key"); unset CHIPS_PLAY_KEY
# The public key of GitHub, from https://api.github.com/meta. So no other computer can answer for it.
echo "github.com ssh-ed25519 AAAAC3NzaC1lZDI1NTE5AAAAIOMqqnkVzrm0SdG6UOoqKLsabgH5C9okWi0dh2l9GKJl" > "$work/hosts"
export GIT_SSH_COMMAND="ssh -i '$work/key' -o IdentitiesOnly=yes -o StrictHostKeyChecking=yes -o UserKnownHostsFile='$work/hosts'"
export GIT_AUTHOR_NAME="chips pipeline" GIT_AUTHOR_EMAIL="41898282+github-actions[bot]@users.noreply.github.com"
export GIT_COMMITTER_NAME=$GIT_AUTHOR_NAME GIT_COMMITTER_EMAIL=$GIT_AUTHOR_EMAIL

git clone -q --branch main "$to" "$work/play"
before=$(git -C "$work/play" rev-parse HEAD)
bash play/make.sh "$work/play"
[ "$(git -C "$work/play" rev-parse HEAD)" != "$before" ] || exit 0

# No answer may leave this repository. The code of the players must be the code of day 0, to the byte.
for crate in chips chips-core; do
  [ "$(git -C "$work/play" rev-parse "HEAD:crates/$crate")" = "$(git rev-parse "HEAD:play/start/crates/$crate")" ] ||
    { echo "::error::crates/$crate is not the code of day 0, so nothing goes out" >&2; exit 1; }
done
[ "$(git -C "$work/play" ls-tree --name-only HEAD crates/ | wc -l)" = 3 ] || { echo "::error::there is a crate too many in chips-play, so nothing goes out" >&2; exit 1; }
for path in docs/trials site play chips.lock; do
  ! git -C "$work/play" cat-file -e "HEAD:$path" 2>/dev/null || { echo "::error::$path is not for players, so nothing goes out" >&2; exit 1; }
done
git -C "$work/play" push -q origin main
echo "pushed to $to"
