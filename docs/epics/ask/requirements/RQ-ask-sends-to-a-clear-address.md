---
id: RQ-ask-sends-to-a-clear-address
title: Ask Sends Only to a Clear Address
---
`<address>` has one of these two forms. `:<port>` can be missing:

- `https://<computer>:<port>/<path>`
- `http://127.0.0.1:<port>/<path>`, which is this computer.

`<computer>` has one or more ASCII letters, digits, `.` and `-`. `<port>` is a number from 1 to
65535 with no 0 before it. `<path>` can be empty, and has only ASCII letters, digits and the
characters `/`, `.`, `-`, `_`, `~` and `:`. No part of it between two `/`, or after the last one, is
`.` or `..`, because some libraries change such a path. `https` and `http` are in small letters.
Each other address ends with 2, and standard error has one line, which starts with `address: `. Then
chips reads no file and sends nothing.

chips sends nothing to a second address. So when the service names another one, chips does not
follow it. It uses no proxy. With `https`, chips checks the certificate of the computer and its
name. When they are not good, it does not send the request.
