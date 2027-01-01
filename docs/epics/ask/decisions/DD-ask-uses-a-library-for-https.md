---
id: DD-ask-uses-a-library-for-https
title: Ask Uses a Library for HTTPS
---
The plugin `chips-ask` uses the crate `ureq`, with `rustls`, and no async code.

**Why:** Nobody must write their own encryption. We looked at three ways:

- **The official library of the service for Rust.** It is in beta, so its form can change. It needs
  an async runtime, and it makes the request from its own types. So chips does not see the exact
  bytes.
- **The program `curl`.** It is on most computers, but each one has another version. chips must then
  read what it prints, and hide the key from the list of programs.
- **A small HTTP library.** It sends the bytes that it gets, and gives back those that came. We took
  this one.

This has a price. The build gets about 20 more crates, and the first build takes longer. The core of
chips does not use them, and only this plugin opens the network.
