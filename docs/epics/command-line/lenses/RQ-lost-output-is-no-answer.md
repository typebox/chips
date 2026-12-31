---
lens-of: RQ-lost-output-is-no-answer
---
## Lens: why

A script saves the answer in a file and looks at the exit code. When the disk is full, the file is
empty or has only a part. With an exit code of 0, the script goes on with a wrong file.

## Lens: engineer

Many languages keep output in memory and write it at the end. Then the error comes after your last
line of code, and it is easy to lose. So flush standard output yourself, and look at the result.

With a closed standard output, Linux can give its number to the next file that you open. A program
that then writes its answer writes into that file.

## Lens: business analyst

A yes means that the answer is also where you wanted it. When chips could not deliver it, chips says
so.
