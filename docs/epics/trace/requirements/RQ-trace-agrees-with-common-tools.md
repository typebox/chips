---
id: RQ-trace-agrees-with-common-tools
title: Common Tools Give the Same Trace
---
A report of `cargo llvm-cov` with `--lcov` gives a trace with the lines that the tool shows as run.
`sha256sum` gives each fingerprint. A person can write the trace with no chips, and
`chips check-trace` takes it.

Both commands write no file, start no other program, use no network and do not ask the clock.

**Check:** One case has a report that `cargo llvm-cov` wrote. By hand for the rest: the judge
compares chips with a second program on random reports, and reads the code.
