---
id: DD-chips-runs-no-test
title: chips Runs No Test
---
chips reads what a test tool wrote. It starts no test tool.

**Why:** Each project starts its tests in another way, and a pipeline does this already. A tool that
runs the tests and gives the verdict is its own judge.
