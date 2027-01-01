---
id: RQ-ask-record-has-one-form
title: A Record Has One Form
---
A record is a folder with three files. `request.json` has the exact bytes that chips sent, and
`reply.json` has the exact bytes of the body that came back. chips does not ask for a compressed
reply. `record.txt` has exactly these six lines, each with a `\n` at the end:

```text
record: 1
address: <address>
version: 2026-10-21
request-sha256: <64 characters>
status: <three digits>
reply-sha256: <64 characters>
```

- `record` is the version of this form. It is always 1.
- `version` is the version of the service. chips sends it in the header `anthropic-version`, and the
  header `content-type` is `application/json`.
- `status` is the number with which the service answered, such as 200. Its first digit is not 0.
- The two fingerprints are of `request.json` and `reply.json`.

Other files in the folder mean nothing. A record has no date, and it does not say who made it.
