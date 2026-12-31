---
id: RQ-dotnet-tag-has-one-form
title: A .NET Tag Has One Form
---
Attributes are in a **section**: `[`, one or more attributes with `,` between them, and `]`. A `[`
starts a section when it is the first code of the file. It also starts one when the code before it
is `{`, `}`, `;` or the `]` of a section. Each other `[` is something else, such as a list. The
section ends with the `]` that belongs to its `[`, and only `[` and `]` in code count for this.

A section can start with a word and a `:`, which say what it is for, as in `[method: Fact]`. A `,`
in `(`, `[` or `{` is not between two attributes.

First in an attribute comes its name: one or more words with `.` or `::` between them. A tag is an
attribute with `Requirement` or `RequirementAttribute` as the last word of its name. After the name
come `(`, an id and `)`, and nothing more. The id has one of two forms:

- A plain string with no `\` in it and no `$` before it, as in `[Requirement("RQ-one-door")]`.
- The name of a constant: one or more words with `.` between them, as in
  `[Requirement(Rq.OneDoor)]`.

chips refuses a tag with another form, such as `[Requirement]`, one with two strings, or one with
`"RQ-" + "one"`. The wrong line is the one where its name starts, so for `A.Requirement` it is the
line of `A`. A section that does not end is wrong on the line of its `[`, and then the rest of the
file belongs to it. An attribute with no name is no tag and no mistake.
