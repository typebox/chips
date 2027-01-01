---
id: RQ-approval-has-no-answer-for-unclear-files
title: There Is No Answer About Approvals for Unclear Files
---
When `chips find <folder>` has no list, both commands give the same messages, end with 3 and say
nothing more.

A test file, or a folder for tests, is unclear when one of the four commands that find tests refuses
it. The lines of the commands come in this order: `chips tests`, `chips rust-tests`,
`chips dotnet-tests`, `chips python-tests`. Each one gives its lines as its own command does. When
two of them refuse the same path, only the line of the first one stays, also when the reasons have
different words. When these commands refuse nothing, chips also refuses each file that holds a test
of a requirement and has a `\` in its path. It does not matter which requirement that is. Such a
line starts with the path, `:` and a space. These lines come in the order of the bytes of the paths,
for all languages together.

- **`chips approval`** ends with 3 and prints no approval when a file is unclear. This is also true
  when the unclear file has nothing to do with `<id>`. It ends with 3 too when `<id>` is not in the
  list of `chips find`. Then it gives one line, which starts with `<id>: `, and it does not read the
  tests.
- **`chips full-gate`** ends with 3 when there is a folder `chips.approvals` and a file is unclear.
  It has the lines of day 19. Directly after those for the debts come the lines for the folder
  `chips.approvals`, and then those for the tests. A link, a file, or a name with a capital in place
  of `chips.approvals` counts as the folder here. So chips reads the tests too, and gives the lines
  for both.
