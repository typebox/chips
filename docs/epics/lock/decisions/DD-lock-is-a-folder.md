---
id: DD-lock-is-a-folder
title: The Lock Is a Folder
---
The lock is a folder with one file for each requirement, and not one file for all.

**Why:** Git merges files. When Ana and Ben save receipts for two requirements on two branches, they
change two files, and Git needs no help. With one file for all, each merge could stop at a line that
says nothing about either change.
