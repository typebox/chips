---
id: RQ-waived-gate-answer-comes-from-files-and-today
title: The Answer Comes From the Files and Today
---
The same files and the same four words give the same answer of `chips gate-with-waivers`, byte for
byte, at each time. chips does not ask the clock of the computer. It does not look at the dates of
files, uses no network, and starts no other program.

It opens each file one time and reads it one time, as `chips gate` does. For a build of 1 GiB, it
uses less than 64 MiB of memory.

**Check:** By hand. The judge counts on Linux how often chips opens each file, measures the memory,
and reads the code.
