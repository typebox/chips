---
id: RQ-evidence-checks-values-first
title: The Values Are Checked Before a File Is Read
---
`chips evidence` looks at the verdict, the tool and the version, in this order, before it reads a
file. When one of them is wrong, chips ends with 2. Standard error then has the word `verdict`,
`tool` or `tool-version` for the first wrong one, a colon, a space and a reason. It has this for no
other one.
