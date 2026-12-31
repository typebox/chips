---
id: RQ-words-reads-each-text-one-time
title: Words Reads Each Text One Time
---
The time of `chips words` grows with the size of the documents and the size of the dictionary. It
does not grow with one of them times the other. This is also true for a wrong word of many thousand
words, and for a text that repeats its first words all the time.

**Check:** By hand. The judge measures the time for texts of 512 KiB and of 1 MiB, with wrong words
of 10 to 500000 words. The larger text needs about two times as long, and not more than 3 seconds.
