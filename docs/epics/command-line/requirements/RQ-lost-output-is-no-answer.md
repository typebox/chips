---
id: RQ-lost-output-is-no-answer
title: Lost Output Is No Answer
---
When chips cannot write all of its answer to standard output, there is no answer, and chips ends
with 3. A full disk is one reason. This is so for each command and for `--help`. A part of the
answer can be in the output then.

A program can also close standard output before it starts chips. Then no place for an answer is
there, and some languages do not tell this to the build. So chips can end with 3 or with its usual
exit code. The answer never goes into another file.

**Check:** Cases for a full disk, only on Linux. The judge checks a closed output by hand.
