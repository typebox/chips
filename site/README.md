# The website

The site shows the days as missions. It has no text of its own about a day: a program reads `days/`
and `docs/`, and writes the pages. So a change of a puzzle is a change of the site.

```sh
cargo run --manifest-path site/Cargo.toml
```

Then open `target/site/index.html` in a browser. It needs no server and no network, and it sends
nothing to anybody. Your browser remembers which missions you solved.

| File | What it is |
|---|---|
| `src/main.rs` | Reads the documents and writes the pages. It stops at a link that goes nowhere. |
| `static/style.css` | The look |
| `static/site.js` | The terminal and the list of solved missions. Each page works without it. |

- A page of a requirement or a decision has its three lenses below it.
- The site leaves `docs/trials` out, because it holds answers.
- The site never says that a mission is solved. You say it, after the cases say it.
