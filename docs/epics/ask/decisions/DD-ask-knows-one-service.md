---
id: DD-ask-knows-one-service
title: Ask Knows One Service
---
chips reads the replies of one service: the Messages API of Claude. Another service needs another
plugin.

**Why:** Each service has its own form, its own headers and its own word for a text that is cut. A
reader that accepts all of them must guess. The false server of the cases speaks the same form, so
the cases need no network and no money.

The files `request.json` and `reply.json` have the exact bytes, and each program can read them. Only
the line `version` in `record.txt` is of this service.
