---
lens-of: DD-python-tag-is-a-marker
---
## Lens: why

The tag must stay with its test for years. pytest already has a part that does this.

## Lens: engineer

Put this in `pyproject.toml`, so that pytest knows the marker:

```toml
[tool.pytest.ini_options]
markers = ["requirement(id): the requirement that this test shows"]
```

Without it, pytest gives a warning for each tag. With `--strict-markers`, it stops.

## Lens: business analyst

Your team needs no approval for a new package to start with this.
