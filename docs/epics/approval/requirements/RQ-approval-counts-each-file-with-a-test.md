---
id: RQ-approval-counts-each-file-with-a-test
title: The Fingerprint of the Tests Counts Each File with a Test
---
`tests-sha256` is the fingerprint of a list of files. The list has each file in `<folder>` that
holds a test of the requirement. chips finds these tests as
[`chips tests`](../../find-tests/requirements/RQ-tests-lists-each-requirement.md),
[`chips rust-tests`](../../find-rust-tests/requirements/RQ-rust-tests-lists-each-requirement.md),
[`chips dotnet-tests`](../../find-dotnet-tests/requirements/RQ-dotnet-tests-lists-each-requirement.md)
and
[`chips python-tests`](../../find-python-tests/requirements/RQ-python-tests-lists-each-requirement.md)
do.

The list has [the form of day 2](../../file-list/requirements/RQ-list-has-one-form.md). Each file is
in it one time, with the fingerprint of all its bytes. Its name is its path in `<folder>`, with `/`
on each computer. The files of all languages are in one list, in the order of the bytes of their
paths. When the requirement has no test, the list is empty, and `tests-sha256` is the fingerprint of
no bytes.
