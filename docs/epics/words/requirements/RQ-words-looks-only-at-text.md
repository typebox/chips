---
id: RQ-words-looks-only-at-text
title: Words Looks Only at Text
---
In a header, chips looks only at the value of `title`. A header starts with `---` on the first line
and ends with the next line `---`. These lines have exactly three marks and nothing more. When there
is no such end, the file has no header.

After the header, chips does not look at these parts:

- A block of code. It starts with a line that has three or more backticks and no other backtick, or
  three or more `~`. It ends with a line that has only this character, as many times or more. Spaces
  and tabs can be before the marks in both lines, and after them in the last line. A block with no
  end goes to the end of the file.
- Code in a line. It starts with one or more backticks and ends with the next group of exactly as
  many in the same paragraph. When there is no such group, the backticks mean nothing. A backslash
  before a backtick changes nothing.
- The target of a link, from `](` to the next `)` in the same paragraph. With no such `)`, the `](`
  means nothing.
- An address, from `http://` or `https://` to the next space, tab or line end. Only these small
  letters start an address.

chips goes from left to right, so the part that starts first counts. Each line ends as on Unix or as
on Windows, and a `\r` alone does not end a line. A paragraph ends at an empty line, at a block of
code, and at the end of the file. A line with only spaces and tabs is empty. A line that starts with
`#`, with no space before it, is a paragraph of its own, and so is the title. Only these end a
paragraph, so a list or a table is one paragraph. No wrong word goes over a part that chips does not
look at.
