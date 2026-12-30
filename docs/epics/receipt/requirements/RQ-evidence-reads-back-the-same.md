---
id: RQ-evidence-reads-back-the-same
title: Evidence Reads Back the Same
---
When chips reads a line of evidence, it finds exactly the value that `chips evidence` wrote there.
When chips accepts a line, writing the line again gives the same bytes.

**Check:** Cases for some lines. The proof of day 6 for one line of up to 24 bytes. It also takes a
value of up to 16 bytes with text after it. An argument in words goes from there to the six lines.
The judge reads the code to see that the command reads each of the six lines with the function that
has the proof.
