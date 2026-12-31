---
id: RQ-verdict-has-the-word-of-the-tool
title: A Verdict Has the Word of the Tool
---
The word at the end of a line with `fail` says what happened to the test. It is one of these:

| Word | What happened |
|---|---|
| `changed` | The file with the test is not the one that the tool read |
| `failed`, `ambiguous`, `undefined`, `pending` or `skipped` | The tool gave a step this result |
| `unknown` | The test started, but a step has no result or another result, or the attempt is of a scenario with no step |
| `missing` | The tool did not run the test |

A hook is code that the tool runs before or after a scenario. It is not a step of the scenario, but
its result counts like that of a step. A hook for the whole run does not count. In a report, the
result of a step is in capitals, such as `FAILED`. When a test has more than one of these words, its
line has the first one in the order of this table.
