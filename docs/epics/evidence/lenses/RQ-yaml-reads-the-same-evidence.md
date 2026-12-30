---
lens-of: RQ-yaml-reads-the-same-evidence
---
## Lens: why

Evidence must be readable without chips, also in ten years.

## Lens: engineer

"As text" is important here. A YAML reader that looks for numbers changes the version `1.10` into
1.1. Tell your reader to keep text, such as `BaseLoader` in PyYAML.

## Lens: business analyst

You can use the evidence in the tools that you have, and you do not need chips to read it.
