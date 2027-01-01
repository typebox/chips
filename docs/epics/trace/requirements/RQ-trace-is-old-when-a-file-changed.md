---
id: RQ-trace-is-old-when-a-file-changed
title: A Trace Is Old When a File or a Test Changed
---
`chips check-trace` compares the trace with the files of today. Each point that is not the same has
one line on standard error, in this order:

- `requirement: ` and a reason, when the id of the trace is not in the list of `chips find`. Then
  chips does not compare the tests.
- `tests: ` and a reason, when `tests-sha256` is not the fingerprint of the tests of today.
- `file: <path>: ` and a reason, for each file of the trace that has another fingerprint, or that is
  not there. The files are in the order of the trace. Only a regular file with exactly that path,
  and with no link in it, is the file. A folder, a link, a pipe or a name with other capitals is
  not.

With one such line or more, the trace is old, and chips ends with 1. Otherwise it is current. Then
chips prints the id, two spaces and `current`, and ends with 0.

A change of the words of the requirement does not make a trace old. Nor does a file that is not in
the trace and that has no test. So `current` does not say that a new run gives the same lines.
