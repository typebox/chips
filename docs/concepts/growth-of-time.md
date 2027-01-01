---
concept: Growth of time
day: 14
---
What happens when the input gets ten times larger?

Do not ask only how fast a program is. Ask how its time grows. When the input gets 10 times larger,
one program needs 10 times more time, and another one 100 times more. We write this as **O(n)** and
**O(n²)**. For a large input, the growth is more important than a fast computer.

## An example

You have 1000 guests, and you want to know if two have the same name. When you compare each one with
each other one, you need about 500,000 comparisons. When you write each name in a list with an
order, you need only some thousand steps.

## In chips

On day 14, chips looks for many words in many documents. A program that starts from the beginning
for each word is fine for the cases, and too slow for a large repository.

## Where else you meet it

Most programs that are fast on your desk and slow for a customer have a loop inside a loop.

**Days:** [day 14](../../days/14-the-dictionary/README.md)
