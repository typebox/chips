---
id: RQ-evidence-has-one-form
title: Evidence Has One Form
---
`chips evidence <requirement> <build> <verdict> <tool> <tool-version>` prints one item of evidence
and ends with 0. The item has exactly these six lines, in this order:

```text
requirement: <the id of the requirement>
requirement-sha256: <the fingerprint of the requirement>
build-sha256: <the fingerprint of the build>
verdict: <pass or fail>
tool: <the name of the tool>
tool-version: <the version of the tool>
```

Each line is a name, a colon, one space, the value and one `\n`. chips also ends with 0 when the
verdict is `fail`.
