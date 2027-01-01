---
id: DD-one-run-for-each-requirement
title: One Run for Each Requirement
---
A trace comes from a run with only the tests of one requirement. The person who starts the tool
chooses these tests. chips does not know which tests ran, and it does not check it.

**Why:** A coverage report has the lines of the full run, and not those of each test. With all tests
in one run, each requirement gets all the lines, and the trace says nothing. Some tools can write
the name of the test next to the lines, but each one does it in another way.

This has a price. Somebody can run the wrong tests, and the trace is then wrong too. The program can
also change between the run and the trace. chips sees that only when a line is not there any more.
So make the trace directly after the run, in one script. And some tools add a new run to the counts
of the last one. Delete the old counts first, or the trace also has the lines of an earlier
requirement.
