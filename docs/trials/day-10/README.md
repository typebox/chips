# The build of day 10

`claude-haiku-5-5` solved day 10 on 2026-12-31, alone in a copy of this repository. This is the
build that is in this repository. [Its record](../../../days/10-the-lock/BUILD.md) has the verdict
of each judge.

**This folder holds the answer.** If you want to solve day 10, do that first.

- [Tries 1 to 4, with their messages](haiku.patch). Try 1 passed all the cases, but the judge found
  two errors in try 3 that no case shows.
- The cost was about 1.16 US dollars at list price. One reason is that Haiku kept a long
  conversation, and long prompts cost more.
- Haiku ran as a helper of the parent session, and not in a session of its own.
