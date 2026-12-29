# The trials of day 1

On 2026-12-30, four AI models solved day 1, each one alone in a copy of this repository. The question
was: can a small model build chips from the puzzle and the cases?

**These files hold answers.** If you want to solve day 1, do that first.

## Results

| | Haiku, trial 1 | Haiku, trial 2 | Sonnet, trial 3 | Opus, trial 4 | Fable, trial 6 |
|---|---|---|---|---|---|
| Model | `claude-haiku-5-5` | `claude-haiku-5-5` | `claude-sonnet-5-6` | `claude-opus-5-6` | `claude-fable-5-2` |
| Puzzle | [1](puzzle-1.md) | [2](puzzle-2.md) | [2](puzzle-2.md) | [2](puzzle-2.md) | [2](puzzle-2.md) |
| Tries | 2 | 2 | 2 | 1 | 2 |
| Why the first try failed | Format | Did not compile | Format | | Format |
| Cases | All pass | All pass | All pass | All pass | All pass |
| 17 unseen files, against `sha256sum` | All agree | All agree | All agree | All agree | All agree |
| Memory for a file of 1 GiB | 1,028 MiB | 3.8 MiB | 3.8 MiB | 3.8 MiB | 4.4 MiB |
| Time | 1.8 min | 1.8 min | 2.6 min | 2.1 min | 1.6 min |
| Tokens written | 10,454 | 14,322 | 8,381 | 5,636 | 5,322 |
| Cost at list price, US dollars | 0.07 | 0.12 | 0.48 | 0.76 | 1.12 |
| Each try, with its message | [patch](haiku-1.patch) | [patch](haiku-2.patch) | [patch](sonnet.patch) | [patch](opus.patch) | [patch](fable.patch) |

## What the trials changed

- **Trial 1** passed each case and used 1 GiB of memory for a file of 1 GiB. The puzzle did not
  forbid it. Puzzle 2 has a limit. Haiku also found that the architecture page was not clear about
  where a command goes.
- **Trial 3** found that the puzzle said nothing about devices, pipes and `--help`. It says so now.
- **Trial 4** turned off the parts of `sha2` that chips does not use. That is a rule now.

## What we learned

- With a clear puzzle and good cases, the small model was enough for this day.
- A judge finds only what the rules say. Trial 1 was wrong only after somebody wrote the rule down.
- The larger models helped most by finding holes in the puzzle.

## Read these numbers with care

- Each result is one run, on an easy day.
- Trials 2, 3, 4 and 6 had the same start and the same brief. Trial 1 had an earlier puzzle, and its
  brief gave two answers that later briefs left to the documents: the crate `sha2`, and where the
  command goes.
- Trials 1 to 4 were sessions of their own. Fable ran as a helper of the parent session, and it
  started with nothing in the cache.
- Trial 5 does not count. It was meant for Fable, but the app started Opus, so it was stopped.
- None of these builds is the build in this repository. [Its record](../../../days/01-the-fingerprint-of-a-file/BUILD.md)
  says who wrote that one.
