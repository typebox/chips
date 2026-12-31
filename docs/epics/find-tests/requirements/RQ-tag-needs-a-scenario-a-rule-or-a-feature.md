---
id: RQ-tag-needs-a-scenario-a-rule-or-a-feature
title: A Tag Needs a Scenario, a Rule or a Feature
---
A line that starts with `@` is a line with tags, also when `@` is alone. One or more of these lines
belong to the next line that is not empty and not a comment. That line must start a feature, a rule,
a scenario or the examples of a scenario. When it does not, or when the file ends first, chips
refuses the file. The wrong line is the first of the lines with tags.
