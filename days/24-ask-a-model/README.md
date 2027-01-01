# Day 24: ask a model

"I asked the AI, and it says that the code is fine," says Ben.

"What did you ask?" says Mia. "Which model was it? And what did it say, word for word?"

Ben closed the window. He asks again, and now the model says something else.

**Your task**

`chips ask <address> <request> <record>` sends one request to an AI model, keeps a record, and
prints what the model said. `<request>` is a file, such as this one:

```json
{
  "model": "claude-opus-5-6",
  "max_tokens": 16000,
  "messages": [
    {
      "role": "user",
      "content": "Does the code keep the promise?"
    }
  ]
}
```

Then the command and its output are:

```text
$ chips ask https://api.anthropic.com/v1/messages request.json record
The code opens the door, but no test closes it.
```

`record` is a new folder with three files. `request.json` has the exact bytes that chips sent, and
`reply.json` has the exact bytes that came back. `record.txt` says how they belong together:

```text
record: 1
address: https://api.anthropic.com/v1/messages
version: 2026-10-21
request-sha256: c751fe7a82aabbebc1c5a4f3fd27c544fa0c1b1f2f0a9c26ebb2936738b3da29
status: 200
reply-sha256: 3a0444d1eac8c715e72077ae42ff1ca692d71c8b2a803e8639e97adf75231830
```

`chips reply <record>` checks such a folder and prints the same text again. It sends nothing, so it
costs nothing.

chips does not say that the text is true. It says only that this text is in the record.

**You need no account and no money.** Most cases start a false server on your computer, and no case
uses the network. In `args`, `@SERVER@` stands for its address.

**What chips sends**

It sends one `POST` to `<address>` with the exact bytes of `<request>`, one time. It has these
headers, and your library can add others, such as `host`. But chips does not ask for a compressed
reply. It sends the length of the request in `content-length`, and not the request in parts:

```text
content-type: application/json
anthropic-version: 2026-10-21
x-api-key: <your key>
```

The API key is in the environment variable `ANTHROPIC_API_KEY`. It must have one character or more,
each from `!` to `~` in ASCII. chips puts it in no message and in no other place. But it keeps the
exact bytes of the request and of the reply, so never write the key in the request.

The address has one of these two forms, and `:<port>` can be missing:

```text
https://<computer>:<port>/<path>
http://127.0.0.1:<port>/<path>
```

- `<computer>` has one or more ASCII letters, digits, `.` and `-`.
- `<port>` is a number from 1 to 65535, with no 0 before it.
- `<path>` can be empty. It has only ASCII letters, digits, `/`, `.`, `-`, `_`, `~` and `:`. No part
  of it between two `/`, or after the last one, is `.` or `..`.

chips does not follow a redirect, uses no proxy, and never sends a call again. With `https`, it
checks the certificate of the computer and its name. When they are not good, it does not send the
request, and that is step 6 below.

**The steps of `chips ask`**

It stops at the first step that goes wrong. Then there is one line on standard error, with the start
that you see here. Step 1 ends with 2, and each other one with 3:

1. The address has the right form: `address: `.
2. There is a clear API key: `ANTHROPIC_API_KEY: `.
3. `<request>` is a regular file of at most 16 MiB with one JSON object in UTF-8: `<request>: `.
4. chips makes the new folder `<record>`. Nothing with this name can be there before: `<record>: `.
5. It writes `request.json`: `<record>/request.json: `.
6. It sends the call, and gets the complete reply in 10 minutes, with at most 16 MiB: `<address>: `.
7. It writes `reply.json` and then `record.txt`: `<record>/reply.json: ` or `<record>/record.txt: `.
8. It does what `chips reply` does.

chips deletes nothing. After a call that went wrong, the folder shows how far it came. A call with
no reply can cost money too. A call that the service refuses is a complete reply too, with another
status than 200. So it has a full record, and it stops in step 8.

**The steps of `chips reply`**

It also stops at the first step that goes wrong, and ends with 3:

1. `record.txt` has exactly the six lines that you see above, each with a `\n`. The address has the
   right form, and each fingerprint has 64 characters from `0` to `9` and `a` to `f`. The status has
   three digits, and the first one is not 0. The message starts with
   `<record>/record.txt:<number>: `, with the number of the first wrong line. A line that is missing
   counts too. When chips cannot read the file, it starts with `<record>/record.txt: `.
2. `request.json` and `reply.json` have these fingerprints. There is one line for each file that
   does not, or that chips cannot read. It starts with `<record>/request.json: ` or
   `<record>/reply.json: `, in this order.
3. The reply has a complete text. When not, there is one line that starts with
   `<record>/reply.json: `. For a wrong status, this line also has the status in it.

Each file is a regular file of at most 16 MiB. Other files in the folder mean nothing.

**What is a complete text?**

All of this must be true:

- The status is 200.
- The reply is JSON in UTF-8: one object, and its `type` is `message`.
- Its `stop_reason` is `end_turn`. With each other reason, chips does not know that the text is
  complete. Perhaps somebody cut it, or the model refused, or it waits for a tool.
- Its list `content` has exactly one object whose `type` is `text`. Each other thing in the list
  does not count, also when it is no object.
- The `text` in it is a string and not empty. It has no control character, but `\n` and a tab are
  allowed. U+007F to U+009F are control characters too.

A U+FEFF at the start of the request or of the reply is not JSON, so chips refuses it.

chips prints the text as it is, and one `\n` after it.

With another number of words, both commands end with 2, and standard error shows the usage. `--help`
as the only word shows the usage too, and ends with 0.

**If you write in Rust**

This day is a crate of its own, `chips-ask`. In the cases, chips speaks HTTP, and outside it speaks
HTTPS. Do not write that yourself:

- `ureq` 3 is a small library for it. Take it with `default-features = false` and the feature
  `rustls`. Look at the settings of its agent: the errors for a status, the redirects, the proxy and
  the time limit all start with another value than you need. The largest size of a reply is a
  setting of the body, and not of the agent. It starts with less than 16 MiB. The first build takes
  a minute or two longer, because it also builds C code.
- `serde_json` is in the build since day 12.
- `chips-core` has the fingerprint.

**Is there an easy way to be wrong?**

Look at the folder after each case that fails. What is there before the call, and what after it?

And think about a text that stops in the middle: "The code is correct, but". What does your chips
print?

**Check it with a tool that knows nothing about chips**

[Check your program by hand](../README.md#check-your-program-by-hand) says how to start `chips`.
Start these commands in the folder of the repository. On Windows, use Git Bash:

```sh
cd days/24-ask-a-model/cases/read-a-good-record/files/record
cat record.txt
sha256sum request.json reply.json
chips reply .
cd -
```

Some things have no case, so check them yourself: HTTPS to a real service, a wrong certificate, the
10 minutes, a reply of 15 MiB and one of more than 16 MiB, and a disk that is full.

Readers of JSON do not all agree. `serde_json` refuses 200 lists in each other, a number such as
1e400 and half a surrogate pair. Then chips refuses the request or the reply too, and another build
can take it. The same is true for an object with one name two times. No case has such JSON.

Do you keep a record in Git? Git can change line ends, and then a fingerprint is another one. Put
the line `audits/** -text` in `.gitattributes`, with the name of your folder in place of `audits`.
The lock of day 10 has such a line too.

Do you have an API key? Then you can ask a real model with the request above. This costs a little
money. Put the key in the variable yourself, and never in a file. Do not type it in a command,
because the shell keeps your commands in a file. In Git Bash, type `read -rs ANTHROPIC_API_KEY`,
paste the key and press Enter. Then type `export ANTHROPIC_API_KEY`. Leave `"stream": true` out of
your request: with it, the service sends a list of events and not one object, and chips prints no
text.

## New today: a model is not a function

**The same question gives another text.** A function of yesterday gives the same bytes each time. A
model does not. So you cannot check its reply when you ask again. You can only keep it. That is why
[the record comes first](../../docs/epics/ask/requirements/RQ-ask-keeps-a-record-first.md).

**A reply can look complete and not be it.** The service says how the model stopped. Only one of
these reasons means that it came to its end.

**What the record does not say.** It does not say that the text is true. It also does not say who
made it: a person can write such a folder by hand. On day 25, chips uses a reply only to ask a
question, and never to open the gate.

**New words:** [record](../../docs/dictionary/record.md), [reply](../../docs/dictionary/reply.md),
[API key](../../docs/dictionary/api-key.md)

**The idea behind it:** [determinism](../../docs/concepts/determinism.md)

**Requirements of this day**

- [Common Tools Can Check a
  Record](../../docs/epics/ask/requirements/RQ-ask-agrees-with-common-tools.md)
- [Ask Keeps the Record First](../../docs/epics/ask/requirements/RQ-ask-keeps-a-record-first.md)
- [Ask Keeps the API Key
  Secret](../../docs/epics/ask/requirements/RQ-ask-keeps-the-api-key-secret.md)
- [A Record Has One Form](../../docs/epics/ask/requirements/RQ-ask-record-has-one-form.md)
- [Reply Reads a Record Again](../../docs/epics/ask/requirements/RQ-ask-reply-takes-a-record.md)
- [Ask Sends Only to a Clear
  Address](../../docs/epics/ask/requirements/RQ-ask-sends-to-a-clear-address.md)
- [chips Prints Only a Complete
  Text](../../docs/epics/ask/requirements/RQ-ask-takes-only-a-complete-text.md)
- [Ask Takes an Address, a Request and a
  Record](../../docs/epics/ask/requirements/RQ-ask-takes-three-words.md)

**Decisions of this day**

- [Ask Knows One Service](../../docs/epics/ask/decisions/DD-ask-knows-one-service.md)
- [Ask Sends the Bytes of a
  File](../../docs/epics/ask/decisions/DD-ask-sends-the-bytes-of-a-file.md)
- [Ask Uses a Library for HTTPS](../../docs/epics/ask/decisions/DD-ask-uses-a-library-for-https.md)
