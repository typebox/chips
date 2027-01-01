---
id: DD-approval-counts-the-whole-file
title: An Approval Counts the Whole File
---
The fingerprint of the tests is for whole files, and not for the lines of a test. So a change of
another test in the same file ends the approval too. A change in a file with no test of the
requirement does not end it. Examples are the code behind the steps of a scenario, and a helper of a
test.

**Why:** To find the lines of one test, chips must know where a test ends, in four languages. An
error there keeps an old yes alive, and that is the worse mistake. With whole files, chips sometimes
asks a person too often. But a file with no tag can still make a test weaker, and no approval ends.
In C#, the id of a tag can be a constant in another file. When somebody exchanges two such
constants, two requirements exchange their tests, and chips does not see it. The plan has a later
day that finds which lines a test runs.
