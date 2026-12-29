# Architecture

## The crates

| Crate | What it is | May depend on |
|---|---|---|
| `chips-core` | The part that you must trust: hash, verify, read a requirement, tie evidence to a build | No other crate of chips |
| `chips-plugin` | The one hook: the trait `Plugin`, and the code that starts the right one | No other crate of chips |
| a plugin | One feature | `chips-core`, `chips-plugin`, and the plugins of earlier days |
| `chips` | The default build: a list of plugins | All of them |

The arrows go one way. The core never knows a plugin, so a plugin can be wrong without making the
core wrong. The core's own commands join through the same hook as each other feature.

## The rules

1. **The core stays small enough to read in full.** It prints nothing, reads no command line, uses
   no network and starts no AI. A new dependency of the core needs a written reason.
2. **chips is never the judge.** An outside tool gives each verdict, and the record names the tool
   and its version. This is also true when chips records evidence for chips.
3. **A plugin is compiled in.** chips loads no code at run time. A tool that checks a supply chain
   must not have an open door in it.
4. **One hook, not a framework.** The hook grows only when a day needs more from it.
5. **The cases are the contract.** They test a built `chips` from outside, so a build in another
   language that passes them is also chips.

## Write a plugin

Make a library crate that depends on `chips-plugin`:

```rust
use chips_plugin::{Exit, Plugin};
use std::{ffi::OsString, io::{self, Write}};

pub struct Hello;

impl Plugin for Hello {
    fn name(&self) -> &'static str { "hello" }
    fn summary(&self) -> &'static str { "Say hello" }
    fn run(&self, _: &[OsString], out: &mut dyn Write, _: &mut dyn Write) -> io::Result<Exit> {
        writeln!(out, "hello")?;
        Ok(Exit::Pass)
    }
}
```

## Make your own build

A build is a program with a list. Your plugins can live in your own repository, public or private:

```rust
fn main() -> std::process::ExitCode {
    chips_plugin::main(env!("CARGO_PKG_VERSION"), &[&my_plugin::Hello])
}
```
