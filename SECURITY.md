# Security

chips is not ready for real work, and there is no release yet. We still want to know each hole.

## What is a security hole here

- chips says yes, or ends with 0, when the files do not agree with what a person signed.
- chips takes a signature that is not good, or a signature of a person who is not on the list.
- chips misses a requirement, a debt or an approval that it must read, and gives no error.
- The pipeline of this repository gives somebody rights that they must not have.

These are known limits, and no security holes:

- A person types the verdict, and the gate does not look for a test. [What a yes does not
  say](docs/introduction.md#what-a-yes-does-not-say) has the list.
- The part "Ways around" of a day, such as [day 19](days/19-the-debt/README.md), names a way.

## How to report one

Do not write the hole in an issue, because everybody can read it. Open [the form for a private
report](https://github.com/typebox/chips/security/advisories/new). You need an account on GitHub,
and only the people who keep chips can read the report.

Write these things:

1. The commit of chips, and your system.
2. The files and the command. The smallest example is the best one.
3. The answer that you got, and the answer that you expected.

Does the form not open? Then open a [public issue](https://github.com/typebox/chips/issues/new) that
says only "I found a security hole". Do not say what it is. We open a private way for you there.

We repair it in the newest commit of `main`, and add a case, so that it cannot come back. The
advisory names you, if you want that.

Do not test on the fork or the files of another person.
