---
lens-of: RQ-exit-code-is-the-answer
---
## Lens: why

A pipeline reads one number and goes on or stops. "The answer is no" and "I could not find out" need
different actions, so they need different numbers. A tool that says yes when it could not look is
worse than no tool.

## Lens: engineer

Treat 2 and 3 as a problem to repair, and 1 as a real answer. In a script, do not test only for "not
0" when the difference matters to you.

## Lens: business analyst

There are four outcomes: yes, no, you asked in a wrong way, and we do not know. A report must never
count "we do not know" as a pass, and also not as a fail.
