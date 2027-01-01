---
id: DD-coverage-report-is-lcov
title: The Coverage Report Is LCOV
---
chips reads a coverage report in the form LCOV: short lines of plain text, such as `SF:src/door.rs`
and `DA:4,1`.

**Why:** Tools in many languages can write it, such as `cargo llvm-cov` for Rust, Coverlet for .NET
and coverage.py for Python. It has the two things that we need, the file and the line. To read it,
chips needs no new dependency. Cobertura, another common form, is XML.
