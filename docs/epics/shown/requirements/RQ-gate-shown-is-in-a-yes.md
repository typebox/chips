---
id: RQ-gate-shown-is-in-a-yes
title: A Yes Shows Each File by Hand
---
The [question is there](RQ-gate-shown-starts-with-the-folder.md), and the answer is yes. Then the
full gate prints one more line for each requirement with a file by hand:

```text
<id>  by hand: <how>
```

There are two spaces after the id, and the line ends with one `\n`. After `by hand: ` comes the text
of the line `how`, with no change. So it is byte for byte the line of `chips shown`.

For one requirement, this line comes last. Before it come the lines for its receipt or its waiver,
its debt and its approval, as on day 20. A test gives no line, also when the requirement has a file
by hand too.
