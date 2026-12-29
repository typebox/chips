---
id: RQ-signers-list-has-one-form
title: The List of Signers Has One Form
---
Each line of the list of signers is one key: a name, `ssh-ed25519`, the key in base64, and then a
comment or nothing. Spaces or tabs are between the parts, and can be at the start and the end of a
line. A line with nothing else in it, or with `#` as its first other character, has no meaning. The
list is UTF-8, with the line ends of Unix or Windows. The base64 has the same form as in a signature
file.

A name has only letters from `a` to `z` and `A` to `Z`, digits, and the characters `.` `_` `-` `+`
and `@`.

When one line has another form, when one key is there two times, or when the list has more than 1
MiB, chips refuses the full list, and there is no answer.
