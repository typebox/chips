---
id: RQ-graph-answer-has-one-form
title: The Answer of the Graph Has One Form
---
The answer is one object of JSON on one line, with one `\n` after it. It has these parts, in this
order:

- `graph`: the number 1, which is the version of the form.
- `file` and `line`: what the question is about. The file is a path in `<folder>`, with `/` between
  its parts on each computer.
- `unknown`: [the requirements about which chips does not know
  enough](RQ-graph-names-what-nobody-knows.md). Each one has `id` and `why`.
- `requirements`: [the requirements behind the line](RQ-graph-finds-each-requirement.md). Each one
  has `id`, `because`, `document`, `tests` and `code`, in this order.

`document` is the path of the requirement. `tests` has one object for each test, with its `file` and
its `line`. `code` has one object for each file of the trace, with its `file` and its `lines`. Each
part of `lines` is a list of two numbers, the first line and the last line. Without a current trace,
`code` is `null`.

Requirements are in the order of `chips find`, and tests in that of `chips tests`. Files of `code`
are in the order of the trace. There is no space outside of the strings. In a string, only `"`, `\`
and control characters have another form, as `serde_json` writes them. Each other character is there
as it is, in UTF-8.
