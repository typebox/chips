---
id: RQ-last-attempt-decides
title: The Last Attempt Decides
---
Some tools start a test again when it did not pass. Each start is an attempt. When the report says
that an attempt will be retried, that attempt does not count. Each other attempt of the test counts,
and each of its steps must have the result `PASSED`.

When the report says that the attempt will be retried, and no other attempt comes, the test is
`unknown`. An attempt with no end is `unknown` too.
