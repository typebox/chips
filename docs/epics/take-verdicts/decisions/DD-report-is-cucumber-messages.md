---
id: DD-report-is-cucumber-messages
title: The Report Is Cucumber Messages
---
chips reads a report in the form Cucumber Messages: one message of JSON on each line.

**Why:** It names the file and the line of each scenario, and it has the text of each file. JUnit
XML, which more tools write, has only names. Two tests can have the same name, and then nobody knows
which one passed.
