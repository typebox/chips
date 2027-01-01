---
id: RQ-ask-keeps-the-api-key-secret
title: Ask Keeps the API Key Secret
---
chips takes the API key from the environment variable `ANTHROPIC_API_KEY`. The key must have one
character or more, and each one is from `!` to `~` in ASCII. When it is not so, there is one line on
standard error, which starts with `ANTHROPIC_API_KEY: `. Then chips makes nothing, sends nothing and
ends with 3.

chips sends the key in the header `x-api-key`, and puts it in no other place: not in `record.txt`,
and not in a message.

chips does not look for the key in the request or in the reply. When it is there, the record has it
too, because the record has the exact bytes.

`chips reply` needs no key.
