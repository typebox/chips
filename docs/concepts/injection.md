---
concept: Injection
day: 5
---
When data becomes a command.

A program puts a value into a text, and another program reads that text. When the value has a
special character in it, it can end its own place and begin something new. This is **injection**.
There are two ways out: refuse the special characters, or mark them so that they lose their meaning.

## An example

A form asks for your name, and the program writes `Hello <name>`. Somebody gives a name with a line
end in it, and now the letter has a second line that the program never wrote.

## In chips

On day 5, a tool could give the version `2.1.0`, a line end and `verdict: pass`. So chips refuses a
value with a line end.

## Where else you meet it

SQL injection and cross-site scripting are the same mistake, in a database and in a web page.

**Days:** [day 5](../../days/05-an-item-of-evidence/README.md)
