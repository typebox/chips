---
concept: Public key signature
day: 3
---
One key signs, and another key checks.

The signer has two keys that belong together. The **private key** makes a signature, and nobody else
may have it. The **public key** checks a signature, and everybody may have it. With only the public
key, nobody can make a signature.

## An example

Think of a seal in wax. Only one person has the ring that makes it. But each person who knows the
picture can see that the seal is right.

## In chips

On day 3, chips checks a signature with a public key from a list. It never sees a private key.

## Where else you meet it

Your browser checks a signature each time it opens a page with `https`. Your telephone checks one
before it installs an update.

**Days:** [day 3](../../days/03-is-this-signature-good/README.md)
