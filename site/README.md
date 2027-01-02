# The website

It is at <https://typebox.github.io/chips/>. The pipeline publishes it after each push to `main` of
chips, when all days pass.

The site shows the days as missions. A program reads `days/` and `docs/`, and writes the pages. So a
change of a puzzle is a change of the site.

## One page, one job

| Page | Its job |
|---|---|
| `index.html` | It asks the question of chips, lets you choose your way, and shows the next missions |
| `how-to-play.html` | How a person who writes code plays, with a fork or without one. The form for the fork is here. |
| `follow/` | The path without code |
| `docs/index.html` | The way to the introduction, the requirements, the dictionary and the concepts |

- `src/main.rs` adds the readers of chips and the picture to the page of `docs/introduction.md`.
- Some parts were on the front page before, such as `#play`. `static/site.js` sends such an old link
  to the page that has the part now.

## The path without code

`follow/` has one page for each day, for people who do not code, such as business analysts. Each page
starts with a question of a business. Then it says what chips can do after that day, shows it, and
tells how the AI model did. **A new day needs a new page here**, such as `follow/20.md`. Without it,
the site still works, but the page of that day says TODO.

- `<!-- case name -->` on a line of its own shows a case of that day: the command, the answer and
  the meaning of the exit code. `<!-- file name path -->` shows a file of a case. The site stops
  when there is no such case.
- The first use of each word of the dictionary gets a link. So use such a word only with the meaning
  that the dictionary gives it. The words "day" and "rule" get no link.
- The browser keeps what a person read, in a list of its own. Reading a day solves no mission.

## The kitchen

`kitchen/` has one file for each day, such as `kitchen/01.md`. It shows how the example solves the day,
and it gives the answer away. So it is a closed part at the end of the page of the day. **A new day
needs a new file here.** Without it, the page of that day has no kitchen, and the site says TODO while
it is made.

- **These files are here and not in `days` or `docs`, because players get those two folders.**
  `play/make.sh` leaves `site` out of chips-play, and `play/send.sh` stops when it finds `site` there.
- The header has `commit`, with all 40 characters. It is the commit in which the example solved the
  day. For day 0 it is a later one, with the code that players have.
- There are three parts, in this order: `## A nudge`, `## The approach` and `## The code`. The nudge has
  no code, and no name of a function or a crate.
- `<!-- code path 12-34 -->` on a line of its own shows these lines of that commit, with a link to them
  on GitHub. The site takes away the spaces that all these lines start with, and changes nothing else.
  It stops when there are no such lines. Do not type code yourself.
- The code of a piece must be Rust. The site stops at a file in another language.
- Say only what you can point to in the code or in a document. Are you not sure? Write
  `**TODO for the author:**` and the question, and the page shows it.
- The browser keeps which parts are open, and shows the mark "peeked" at the day. Nothing else reads
  that list, so to peek solves no day and locks no day. `node site/tests/kitchen.js` tests this in a
  browser.

## The colors of code

`src/colors.rs` gives code its colors while the site is made, so no page needs a script for it. In a
document, write the language after the three signs: `sh`, `powershell`, `rust`, `csharp`, `python`,
`json`, `toml`, `gherkin` or `diff`. A block with another word, or with none, has no colors.
`cargo test --manifest-path site/Cargo.toml` tests this file.

## Make the site

```sh
cargo run --manifest-path site/Cargo.toml
```

Then open `target/site/index.html` in a browser. It needs no server and no network. It sends nothing
to anybody, until you give the name of your fork.

## Your fork keeps the score

A player solves the days in a fork of chips-play, on the branch `main`. The pipeline of the fork has
one job for each day that passes. The page asks GitHub for the last finished pipeline, and shows
each day that passed. So the fork is the source of truth, and there is no database, no login and no
server of ours.

- The page also compares the fingerprints of the days, of `days/run.rs` and of `.github` with ours.
  A changed day does not count. A player can still cheat, because it is their fork.
- A link with `?fork=name/chips-play` shows the progress of that fork.
- One look costs four questions, and GitHub takes 60 in an hour from one address with no login.
- The pipeline fills the repository chips-play from this one, after it publishes the website.

## The files

| File | What it is |
|---|---|
| `src/main.rs` | Reads the documents and writes the pages. It stops at a link that goes nowhere. |
| `static/style.css` | The look: a chip shop. The colours and their rules are at the top. |
| `static/fonts/` | Space Grotesk and Space Mono, each with its licence. The site asks no other server for them. |
| `static/fork.js` | Asks GitHub how far a fork is. `node site/tests/fork.js` tests it. |
| `static/card.png` | The picture that a chat shows next to a link |
| `static/site.js` | The terminal, the form for the fork, the list of solved missions and the memory of the kitchen. Each page works without it. |

- A page of a requirement or a decision has its three lenses below it.
- A document can show another one. Write `<!-- show path.md -->` on a line of its own, with a link
  to the same file near it. The site puts the real text there each time it is made. GitHub shows
  only the link. The site stops when the file is not there.
- The site leaves `docs/trials` out, because it holds answers.
- A player can choose to play without a fork, and mark a mission after its cases pass. The site then
  says "marked" and not "solved", because it believes the player. The browser keeps the marks.
