---
id: RQ-ask-keeps-a-record-first
title: Ask Keeps the Record First
---
`<record>` is a new folder. chips does these steps in this order, and stops with 3 at the first one
that goes wrong:

1. It makes the folder `<record>`. When this is not possible, there is one line, which starts with
   `<record>: `. This is so when something with this name is there already.
2. It writes the bytes of the request to `request.json`.
3. It sends the call, and waits for the complete reply for at most 10 minutes. When there is none,
   there is one line, which starts with `<address>: `.
4. It writes the bytes of the reply to `reply.json`.
5. It writes [`record.txt`](RQ-ask-record-has-one-form.md).
6. It reads the record again, as [`chips reply`](RQ-ask-reply-takes-a-record.md) does, and prints
   the text.

When chips cannot write a file, there is one line, which starts with its path, such as
`<record>/request.json: `. chips deletes nothing. So after a call that went wrong, the folder shows
how far it came. chips does not send a call again.

A reply of more than 16 MiB is not a complete reply.
