---
lens-of: RQ-yaml-reads-the-same-header
---
## Lens: why

Other tools read these documents too, and they read the header as YAML. When chips and a web page
show two titles for one file, one of them is wrong, and nobody knows which.

## Lens: engineer

A control character is one from U+0000 to U+001F, or from U+007F to U+009F. "As text" means that
YAML does not change a word such as `yes` into a value. The requirement goes in one direction: chips
can refuse a header that YAML accepts. A title in quotes is an example.

## Lens: business analyst

You see the same title in chips and in each tool that reads it as text. A tool that looks for other
values can show `null` or `1_000` in another way. A few titles need other words. "The gate: what it
does" becomes "What the Gate Does".
