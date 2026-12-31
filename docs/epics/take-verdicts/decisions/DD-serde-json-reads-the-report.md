---
id: DD-serde-json-reads-the-report
title: serde_json Reads the Report
---
The plugin of this day reads JSON with the crate `serde_json`. The core does not depend on it.

**Why:** JSON looks easy, but its strings and numbers have many small rules. Many people use
`serde_json` and look for its errors. Our own reader is more code to trust.
