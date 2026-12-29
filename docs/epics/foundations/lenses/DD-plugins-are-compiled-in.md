---
lens-of: DD-plugins-are-compiled-in
---
## Lens: why

When a tool loads code while it runs, somebody can change it after you checked it.

## Lens: engineer

To add a feature, add its crate to the list and make a new build. There is no plugin folder. The
price is that you need a Rust toolchain to choose your features.

## Lens: business analyst

What you checked is what runs. Each organisation chooses the features of its own build, and one
fingerprint stands for the full choice.
