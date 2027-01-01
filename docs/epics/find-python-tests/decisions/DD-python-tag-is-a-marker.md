---
id: DD-python-tag-is-a-marker
title: The Python Tag Is a Marker
---
In Python, the tag of a test is a marker of pytest, `@pytest.mark.requirement("RQ-one-door")`. chips
gives no package for it.

**Why:** pytest has markers for exactly this: to say something about a test. Each name after
`pytest.mark.` works, so a team needs only one line in its settings. And with
`pytest -m requirement`, a person can run only the tests that have a tag.

**The price:** A team that uses only `unittest` must install pytest for its tests.
