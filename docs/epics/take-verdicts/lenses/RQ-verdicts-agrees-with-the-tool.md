---
lens-of: RQ-verdicts-agrees-with-the-tool
---
## Lens: why

chips is never the judge. A verdict that the tool did not give is an error of chips.

## Lens: engineer

One difference is right. Reqnroll calls a scenario with no step a pass, and a hook can even give it
the result `PASSED`. For chips, it is `unknown`, because no step ran.

## Lens: business analyst

Do not give chips the report of a dry run. In a dry run, the tool looks at the steps and runs none
of them. When it writes `PASSED` for them, chips cannot see the difference.

You can put the report of your tool next to the list of chips, and they tell the same story.
