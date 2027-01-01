---
id: DD-graph-is-made-each-time
title: The Graph Is Made Each Time
---
chips keeps no graph on the disk. Each question reads the requirements, the tests and the traces
again.

**Why:** A graph on the disk is one more copy that can be old. The files are small, and to read them
again is quick. The traces are the only part that somebody must make before, because chips runs no
test.

This has a price. A large repository pays it for each question. When that is too slow one day, a
command can answer many questions at one time.
