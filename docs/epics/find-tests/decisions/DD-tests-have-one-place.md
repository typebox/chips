---
id: DD-tests-have-one-place
title: Tests Have One Place
---
chips looks for Gherkin only below the folder `features`, and not in the full repository.

**Why:** Cucumber looks there too when nobody tells it another place. A repository can also hold the
code of other people, such as `node_modules`. Their tests say nothing about our requirements.
