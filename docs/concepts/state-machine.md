---
concept: State machine
day: 15
---
Remember where you are, and read one character after the other.

A **state machine** is in one of a few states. It reads one character, and the character and the
state together say which state comes next. So the same character can mean different things.

## An example

Look at the line `a = "// no comment" // a comment`. The first `//` is in a string, so it means
nothing. The second one starts a comment. Only the state tells you which is which.

## In chips

On day 15, chips reads Rust, and on day 16 it reads C#. It must know if it is in code, in a string
or in a comment. A search for the text of a tag cannot know that.

## Where else you meet it

A traffic light is a state machine. So is a network connection: it opens, it is open, it closes.

**Days:** [day 15](../../days/15-rust-tests/README.md) and [day
16](../../days/16-dotnet-tests/README.md)
