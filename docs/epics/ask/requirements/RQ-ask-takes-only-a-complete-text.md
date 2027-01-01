---
id: RQ-ask-takes-only-a-complete-text
title: chips Prints Only a Complete Text
---
chips prints the text of a reply only when all of this is true:

- the status is 200;
- the reply is JSON in UTF-8, with no U+FEFF at the start, and it is an object with `type`
  `message`;
- its `stop_reason` is `end_turn`. So the model came to its end;
- its list `content` has exactly one object with `type` `text`. Each other thing in the list does
  not count;
- the `text` of this object is a string with one character or more. It has no control character, but
  `\n` and a tab are allowed. The control characters are U+0000 to U+001F and U+007F to U+009F.

chips prints this text as it is, and one `\n` after it. When something is not so, chips ends with 3.

In a wrong status, the message has the status. chips does not say if the text is true. The text is
what the record has as the reply, and not an answer of chips.
