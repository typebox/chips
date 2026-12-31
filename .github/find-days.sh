#!/usr/bin/env bash
# Finds the days that the pipeline must run, and writes them as a list: [0,1,2].
#
# A player did not solve the later days yet, and that is no error. So the list goes up to the last day
# that passes. A day in the middle that fails is in the list too, because something broke it. Day 0 is
# always in it. In the repository chips, which has the folder `play`, each day must pass.
set -euo pipefail
logs=$(mktemp -d); trap 'rm -rf "$logs"' EXIT
last=0; next=; all=$(for d in days/[0-9]*/; do d=${d#days/}; echo $((10#${d%%-*})); done | sort -n)
if [ -d play ]; then last=$(tail -1 <<<"$all"); else
  for day in $all; do
    if CHIPS_DAY=$day cargo test -q -p chips --test days > "$logs/$day" 2>&1; then last=$day; fi
  done
  next=$(awk -v last="$last" '$1 > last { print; exit }' <<<"$all")
fi
echo "days=[$(awk -v last="$last" '$1 <= last' <<<"$all" | paste -sd,)]" >> "$GITHUB_OUTPUT"
{
  if [ -n "$next" ]; then
    echo "**Day $next is next.** The cases of that day that fail now:"; echo; echo '```text'
    grep -E '^[0-9]+-.*cases[/\\]|^error' "$logs/$next" | head -40 || true; echo '```'
  else echo "This pipeline runs all days."; fi
} >> "$GITHUB_STEP_SUMMARY"
