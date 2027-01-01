//! Makes the website of chips from the folders `days/` and `docs/`.
//!
//! It writes to `target/site`. It stops when a link in a document goes nowhere.

use pulldown_cmark::{CowStr, Event, HeadingLevel, Options, Parser, Tag, TagEnd, html};
use std::collections::{BTreeMap, BTreeSet};
use std::path::{Component, Path, PathBuf};
use std::{fs, process};

/// The documents by their path in the repository, with `/` between the folders.
type Docs = BTreeMap<String, String>;

struct Day {
    number: usize,
    /// The folder of the day, such as `days/01-the-fingerprint-of-a-file`.
    folder: String,
    title: String,
    cases: Vec<Case>,
}

struct Case {
    name: String,
    command: String,
    exit: String,
    /// The ids of the requirements that this case shows.
    proves: Vec<String>,
}

fn main() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("..");
    let out = root.join("target/site");
    if let Err(message) = make(&root, &out) {
        eprintln!("site: {message}");
        process::exit(1);
    }
    println!("{}", out.join("index.html").display());
}

fn make(root: &Path, out: &Path) -> Result<(), String> {
    let mut docs = Docs::new();
    for top in ["days", "docs"] {
        collect(root, &root.join(top), &mut docs)?;
    }
    docs.insert(
        "CONTRIBUTING.md".into(),
        read(&root.join("CONTRIBUTING.md"))?,
    );
    let days = days(root, &docs)?;
    if out.exists() {
        fs::remove_dir_all(out).map_err(|e| format!("{}: {e}", out.display()))?;
    }
    write(out, "known.js", &known(root, &days)?)?;
    for name in ["style.css", "fork.js", "site.js"] {
        write(out, name, &read(&root.join("site/static").join(name))?)?;
    }
    let mut lost = Vec::new();
    for (path, text) in &docs {
        // A lens has no page of its own. It is on the page of its document.
        if path.contains("/lenses/") {
            continue;
        }
        let page = match days
            .iter()
            .position(|d| *path == format!("{}/README.md", d.folder))
        {
            Some(i) => mission(&days, i, text, &docs, &mut lost),
            None => document(path, text, &days, &docs, &mut lost),
        };
        write(out, &page_of(path), &page)?;
    }
    if !lost.is_empty() {
        return Err(format!("links that go nowhere:\n{}", lost.join("\n")));
    }
    let plan = docs.get("docs/plan.md").ok_or("there is no plan")?;
    write(out, "index.html", &front(&days, &later(plan, days.len())))
}

/// The fingerprints that Git gives to each day, to the judge and to the pipeline, for each version in
/// the history. A fork can be a few versions behind, and that is fine.
fn known(root: &Path, days: &[Day]) -> Result<String, String> {
    let git = |args: &[&str]| -> Result<String, String> {
        let out = process::Command::new("git")
            .arg("-C")
            .arg(root)
            .args(args)
            .output();
        let out = out.map_err(|e| format!("git: {e}"))?;
        if !out.status.success() {
            return Err(format!("git: {}", String::from_utf8_lossy(&out.stderr)));
        }
        Ok(String::from_utf8_lossy(&out.stdout).trim().to_string())
    };
    // A version of a day counts only when it has cases.
    let all = |path: &str, needs: &str| -> Result<String, String> {
        let mut found = BTreeSet::new();
        for commit in git(&["log", "--format=%H", "--", path])?.lines() {
            if git(&["cat-file", "-e", &format!("{commit}:{needs}")]).is_ok() {
                found.insert(git(&["rev-parse", &format!("{commit}:{path}")])?);
            }
        }
        if found.is_empty() {
            return Err(format!(
                "{path} is in no commit yet, so it has no fingerprint"
            ));
        }
        let quoted: Vec<_> = found.iter().map(|f| format!("\"{f}\"")).collect();
        Ok(format!("[{}]", quoted.join(",")))
    };
    let mut text = format!(
        "const KNOWN = {{\n  judge: {},\n  pipeline: {},\n  days: {{\n",
        all("days/run.rs", "days/run.rs")?,
        all(".github", ".github/workflows/days.yml")?
    );
    for day in days {
        let name = day.folder.trim_start_matches("days/");
        let prints = all(&day.folder, &format!("{}/cases", day.folder))?;
        text += &format!("    \"{name}\": {prints},\n");
    }
    Ok(text + "  },\n};\n")
}

fn read(path: &Path) -> Result<String, String> {
    let text = fs::read_to_string(path).map_err(|e| format!("{}: {e}", path.display()))?;
    Ok(text.replace("\r\n", "\n"))
}

fn write(out: &Path, name: &str, text: &str) -> Result<(), String> {
    let path = out.join(name);
    let folder = path.parent().unwrap_or(out);
    fs::create_dir_all(folder)
        .and_then(|()| fs::write(&path, text))
        .map_err(|e| format!("{}: {e}", path.display()))
}

/// Reads each Markdown file below `folder`. It leaves out the files of the cases, which can be
/// broken on purpose, and the trials, which hold answers.
fn collect(root: &Path, folder: &Path, docs: &mut Docs) -> Result<(), String> {
    for path in entries(folder)? {
        let name = name_of(&path);
        if path.is_dir() {
            if !["cases", "trials", "target"].contains(&name.as_str()) {
                collect(root, &path, docs)?;
            }
        } else if name.ends_with(".md") {
            let relative = path.strip_prefix(root).map_err(|e| e.to_string())?;
            let parts: Vec<_> = relative.iter().map(|p| p.to_string_lossy()).collect();
            docs.insert(parts.join("/"), read(&path)?);
        }
    }
    Ok(())
}

fn entries(folder: &Path) -> Result<Vec<PathBuf>, String> {
    let error = |e| format!("{}: {e}", folder.display());
    let mut all = Vec::new();
    for entry in fs::read_dir(folder).map_err(error)? {
        all.push(entry.map_err(error)?.path());
    }
    all.sort();
    Ok(all)
}

fn name_of(path: &Path) -> String {
    path.file_name()
        .map(|n| n.to_string_lossy().into_owned())
        .unwrap_or_default()
}

/// The days that have a puzzle, in order.
fn days(root: &Path, docs: &Docs) -> Result<Vec<Day>, String> {
    let mut days = Vec::new();
    for path in entries(&root.join("days"))? {
        let name = name_of(&path);
        let folder = format!("days/{name}");
        let Some(puzzle) = docs.get(&format!("{folder}/README.md")) else {
            continue;
        };
        let number = name.split('-').next().and_then(|n| n.parse().ok());
        let title = heading(puzzle).split_once(": ").map(|(_, t)| capital(t));
        let (Some(number), Some(title)) = (number, title) else {
            return Err(format!("{folder}: the title must be '# Day N: title'"));
        };
        let mut cases = Vec::new();
        for case in entries(&path.join("cases"))? {
            let args = read(&case.join("args"))?;
            let words = args.lines().map(|a| match a {
                "" => "''".into(),
                a if a.contains(' ') => format!("'{a}'"),
                a => a.into(),
            });
            cases.push(Case {
                name: name_of(&case),
                command: ["chips".into()]
                    .into_iter()
                    .chain(words)
                    .collect::<Vec<_>>()
                    .join(" "),
                exit: read(&case.join("exit"))?.trim().into(),
                proves: read(&case.join("proves"))?
                    .split_whitespace()
                    .map(Into::into)
                    .collect(),
            });
        }
        days.push(Day {
            number,
            folder,
            title,
            cases,
        });
    }
    Ok(days)
}

/// The number and the title of each day of the plan from the day `first` on.
fn later(plan: &str, first: usize) -> Vec<(usize, String)> {
    let mut found = Vec::new();
    for line in plan.lines() {
        let Some((number, title)) = line
            .strip_prefix("### Day ")
            .and_then(|l| l.split_once(". "))
        else {
            continue;
        };
        let title = title.split(" *(").next().unwrap_or(title);
        if let Ok(number) = number.parse()
            && number >= first
        {
            found.push((number, title.to_string()));
        }
    }
    found
}

fn heading(text: &str) -> &str {
    text.lines()
        .find_map(|l| l.strip_prefix("# "))
        .unwrap_or("chips")
}

fn capital(text: &str) -> String {
    let mut letters = text.chars();
    letters
        .next()
        .map(|c| c.to_uppercase().chain(letters).collect())
        .unwrap_or_default()
}

fn escape(text: &str) -> String {
    text.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
}

/// Splits a document into the lines of its header and its text.
fn split(text: &str) -> (Vec<(&str, &str)>, &str) {
    let header = text
        .strip_prefix("---\n")
        .and_then(|t| t.split_once("\n---\n"));
    match header {
        Some((header, body)) => (
            header.lines().filter_map(|l| l.split_once(": ")).collect(),
            body,
        ),
        None => (Vec::new(), text),
    }
}

/// The page of a document. `README.md` is the index of its folder.
fn page_of(path: &str) -> String {
    match path.strip_suffix("README.md") {
        Some(folder) => format!("{folder}index.html"),
        None => format!("{}.html", path.strip_suffix(".md").unwrap_or(path)),
    }
}

/// The way from the page of a document back to the front page.
fn up(path: &str) -> String {
    "../".repeat(path.matches('/').count())
}

/// The path in the repository of the file that the document `from` names with `file`.
fn path_of(from: &str, file: &str) -> Option<String> {
    let mut parts: Vec<String> = Vec::new();
    let folder = Path::new(from).parent().unwrap_or(Path::new(""));
    for part in folder.join(file).components() {
        match part {
            Component::ParentDir => {
                parts.pop()?;
            }
            Component::Normal(name) => parts.push(name.to_string_lossy().into_owned()),
            _ => {}
        }
    }
    Some(parts.join("/"))
}

/// Where a link in the document `from` goes, or nothing when it goes nowhere.
fn target(from: &str, link: &str, docs: &Docs) -> Option<String> {
    if link.contains("://") || link.starts_with('#') {
        return Some(link.into());
    }
    let (file, part) = link.split_once('#').unwrap_or((link, ""));
    let path = path_of(from, file)?;
    docs.get(&path)?;
    if path.contains("/lenses/") {
        let owner = ["requirements", "decisions"]
            .iter()
            .map(|kind| path.replace("/lenses/", &format!("/{kind}/")))
            .find(|p| docs.contains_key(p))?;
        return Some(format!("{}{}#lenses", up(from), page_of(&owner)));
    }
    let part = if part.is_empty() {
        String::new()
    } else {
        format!("#{part}")
    };
    Some(format!("{}{}{part}", up(from), page_of(&path)))
}

/// The document of `link` as it is in its file. Lenses look as on the page of their document.
fn show(from: &str, link: &str, docs: &Docs, lost: &mut Vec<String>) -> String {
    let found = path_of(from, link).and_then(|path| docs.get_key_value(&path));
    let Some((path, text)) = found else {
        lost.push(format!("{from}: {link}"));
        return String::new();
    };
    if path.contains("/lenses/") {
        return format!(
            "<div class=\"lenses\">{}</div>\n",
            lenses(path, text, docs, lost)
        );
    }
    format!("<pre><code>{}</code></pre>\n", escape(text))
}

/// The lenses of one document, next to each other.
fn lenses(path: &str, text: &str, docs: &Docs, lost: &mut Vec<String>) -> String {
    let mut out = String::from("<div>\n");
    for lens in split(text).1.split("## Lens: ").skip(1) {
        let (reader, words) = lens.split_once('\n').unwrap_or((lens, ""));
        out += &format!(
            "<article><h3>{}</h3>\n{}</article>\n",
            if reader == "why" {
                "Everyone: why".into()
            } else {
                escape(&capital(reader))
            },
            markdown(path, words, docs, lost)
        );
    }
    out + "</div>\n"
}

/// Turns Markdown into HTML, with links to the pages of the site.
fn markdown(from: &str, text: &str, docs: &Docs, lost: &mut Vec<String>) -> String {
    let mut out = String::new();
    let mut used = BTreeSet::new();
    let events: Vec<Event> = Parser::new_ext(text, Options::ENABLE_TABLES).collect();
    let mut events = events.into_iter().peekable();
    let mut done = Vec::new();
    while let Some(event) = events.next() {
        let event = match event {
            Event::Start(Tag::Link {
                link_type,
                dest_url,
                title,
                id,
            }) => {
                let dest_url = match target(from, &dest_url, docs) {
                    Some(to) => CowStr::from(to),
                    None => {
                        lost.push(format!("{from}: {dest_url}"));
                        dest_url
                    }
                };
                Event::Start(Tag::Link {
                    link_type,
                    dest_url,
                    title,
                    id,
                })
            }
            // Each heading gets a name, so that a link can point to it.
            Event::Start(Tag::Heading { level, .. }) => {
                let mut inside = Vec::new();
                let mut words = String::new();
                for e in events.by_ref() {
                    if matches!(e, Event::End(TagEnd::Heading(_))) {
                        break;
                    }
                    if let Event::Text(t) | Event::Code(t) = &e {
                        words.push_str(t);
                    }
                    inside.push(e);
                }
                let mut name: String = words
                    .to_lowercase()
                    .chars()
                    .filter_map(|c| match c {
                        ' ' | '-' => Some('-'),
                        c if c.is_alphanumeric() => Some(c),
                        _ => None,
                    })
                    .collect();
                while !used.insert(name.clone()) {
                    name.push_str("-2");
                }
                let mut html_text = String::new();
                html::push_html(&mut html_text, inside.into_iter());
                Event::Html(format!("<{level} id=\"{name}\">{html_text}</{level}>\n").into())
            }
            // `<!-- show path.md -->` puts the document itself there, so no page has an old copy.
            Event::Html(line) => {
                match line
                    .trim()
                    .strip_prefix("<!-- show ")
                    .and_then(|l| l.strip_suffix(" -->"))
                {
                    Some(link) => Event::Html(show(from, link, docs, lost).into()),
                    None => Event::Html(line),
                }
            }
            // A wide table scrolls in its own box, and not the page.
            Event::Start(Tag::Table(a)) => {
                done.push(Event::Html("<div class=\"wide\">".into()));
                Event::Start(Tag::Table(a))
            }
            Event::End(TagEnd::Table) => {
                done.push(Event::End(TagEnd::Table));
                Event::Html("</div>".into())
            }
            e => e,
        };
        done.push(event);
    }
    html::push_html(&mut out, done.into_iter());
    out
}

/// One page, with the parts that all pages share.
fn shell(up: &str, title: &str, class: &str, main: &str) -> String {
    format!(
        r##"<!DOCTYPE html>
<html lang="en">
<head>
<meta charset="utf-8">
<meta name="viewport" content="width=device-width, initial-scale=1">
<meta name="color-scheme" content="dark">
<title>{title}</title>
<link rel="icon" href="data:image/svg+xml,%3Csvg xmlns='http://www.w3.org/2000/svg' viewBox='0 0 16 16'%3E%3Crect width='16' height='16' fill='%23040a06'/%3E%3Cpath d='M3 4l4 4-4 4M8 12h5' stroke='%2346ff8a' stroke-width='2' fill='none'/%3E%3C/svg%3E">
<link rel="stylesheet" href="{up}style.css">
</head>
<body class="{class}" data-up="{up}">
<a class="skip" href="#main">Go to the text</a>
<header><a class="home" href="{up}index.html">chips</a>
<nav aria-label="Pages"><a href="{up}index.html#missions">Missions</a><a href="{up}docs/introduction.html">Introduction</a><a href="{up}docs/epics/index.html">Requirements</a><a href="{up}docs/dictionary/index.html">Dictionary</a><a href="{up}docs/concepts/index.html">Concepts</a></nav></header>
<main id="main">
{main}
</main>
<footer><p>These pages come from the folders <code>days</code> and <code>docs</code>. They send nothing to anybody, until you give the name of your fork. Then your browser asks GitHub about it.</p><p>The code and the texts have the licence <a href="https://github.com/typebox/chips/blob/main/LICENSE">Apache-2.0</a>.</p></footer>
<script src="{up}known.js"></script>
<script src="{up}fork.js"></script>
<script src="{up}site.js"></script>
</body>
</html>
"##
    )
}

/// The page of each document that is not a puzzle.
fn document(path: &str, text: &str, days: &[Day], docs: &Docs, lost: &mut Vec<String>) -> String {
    let (header, body) = split(text);
    let field = |name| header.iter().find(|(n, _)| *n == name).map(|(_, v)| *v);
    let mut main = String::new();
    let title = match (field("id"), field("title"), field("term")) {
        (Some(id), Some(title), _) => {
            main += &format!(
                "<p class=\"id\">{}</p>\n<h1>{}</h1>\n",
                escape(id),
                escape(title)
            );
            title.to_string()
        }
        (_, _, Some(term)) => {
            let day = field("day").unwrap_or("0");
            main += &format!(
                "<p class=\"id\">word of day {}</p>\n<h1>{}</h1>\n",
                escape(day),
                escape(term)
            );
            capital(term)
        }
        _ => match field("concept") {
            Some(concept) => {
                main += &format!(
                    "<p class=\"id\">concept</p>\n<h1>{}</h1>\n",
                    escape(concept)
                );
                concept.to_string()
            }
            None => heading(text).to_string(),
        },
    };
    if path.ends_with("BUILD.md") {
        main += "<p class=\"warning\">This is the record of a solved mission. It has no code in it, but it says what went wrong. Solve the mission first if you want to find that yourself.</p>\n";
    }
    main += &markdown(path, body, docs, lost);
    if let Some(id) = field("id") {
        main += &places(path, id, days, docs);
    }
    main += &contents(path, docs);
    let lenses = path
        .replace("/requirements/", "/lenses/")
        .replace("/decisions/", "/lenses/");
    if lenses != path
        && let Some(text) = docs.get(&lenses)
    {
        main += "<section class=\"lenses\" id=\"lenses\">\n<h2>Three readers, three lenses</h2>\n<p>A lens explains the document above. It never changes it.</p>\n";
        main += &self::lenses(&lenses, text, docs, lost);
        main += "</section>\n";
    }
    shell(&up(path), &escape(&title), "text", &main)
}

/// Where a requirement or a decision belongs: its epic, its day and the cases that show it.
fn places(path: &str, id: &str, days: &[Day], docs: &Docs) -> String {
    let up = up(path);
    let mut rows = String::new();
    let epic = path.split("/").take(3).collect::<Vec<_>>().join("/");
    if let Some(text) = docs.get(&format!("{epic}/README.md")) {
        rows += &format!(
            "<li>Epic: <a href=\"{up}{epic}/index.html\">{}</a></li>\n",
            escape(heading(text))
        );
    }
    // The puzzle of a day has a link to each document of that day.
    let file = format!("/{id}.md)");
    for day in days {
        let puzzle = docs.get(&format!("{}/README.md", day.folder));
        if puzzle.is_some_and(|p| p.contains(&file)) {
            rows += &format!(
                "<li>Day: <a href=\"{up}{}/index.html\">Day {}: {}</a></li>\n",
                day.folder,
                day.number,
                escape(&day.title)
            );
        }
    }
    if path.contains("/requirements/") {
        let mut cases = String::new();
        let mut count = 0;
        for day in days {
            for case in day
                .cases
                .iter()
                .filter(|c| c.proves.iter().any(|p| p == id))
            {
                count += 1;
                cases += &format!(
                    "<li><a href=\"{up}{}/index.html#case-{name}\">{name}</a> <small>day {}</small></li>\n",
                    day.folder,
                    day.number,
                    name = escape(&case.name)
                );
            }
        }
        rows += &match count {
            0 => "<li>No case can show this. The text above says who checks it.</li>\n".into(),
            1 => format!("<li>One case shows this:<ul>\n{cases}</ul></li>\n"),
            _ => format!(
                "<li><details><summary>{count} cases show this</summary><ul>\n{cases}</ul></details></li>\n"
            ),
        };
    }
    format!("<ul class=\"places\">\n{rows}</ul>\n")
}

/// The requirements and the decisions of an epic, for the page of the epic.
fn contents(path: &str, docs: &Docs) -> String {
    let mut out = String::new();
    let Some(folder) = path
        .strip_prefix("docs/epics/")
        .and_then(|p| p.strip_suffix("/README.md"))
    else {
        return out;
    };
    for kind in ["requirements", "decisions"] {
        let start = format!("docs/epics/{folder}/{kind}/");
        let mut rows = String::new();
        for (file, text) in docs.iter().filter(|(p, _)| p.starts_with(&start)) {
            let title = split(text)
                .0
                .iter()
                .find(|(n, _)| *n == "title")
                .map(|t| t.1);
            rows += &format!(
                "<li><a href=\"{}{}\">{}</a></li>\n",
                up(path),
                page_of(file),
                escape(title.unwrap_or(file))
            );
        }
        if !rows.is_empty() {
            out += &format!(
                "<h2 id=\"{kind}\">{}</h2>\n<ul>\n{rows}</ul>\n",
                capital(kind)
            );
        }
    }
    out
}

/// The page of a day.
fn mission(days: &[Day], i: usize, text: &str, docs: &Docs, lost: &mut Vec<String>) -> String {
    let day = &days[i];
    let path = format!("{}/README.md", day.folder);
    let n = day.number;
    let up = up(&path);
    let puzzle = text.split_once('\n').map_or(text, |(_, rest)| rest);
    let mut rows = String::new();
    for case in &day.cases {
        rows += &format!(
            "<tr id=\"case-{0}\"><td>{0}</td><td><code>{1}</code></td><td class=\"exit e{2}\">{2}</td></tr>\n",
            escape(&case.name),
            escape(&case.command),
            escape(&case.exit)
        );
    }
    let has = |file: &str| docs.contains_key(&format!("{}/{file}", day.folder));
    let mut files = String::new();
    if has("PROOF.md") {
        files += "<li><a href=\"PROOF.html\">The proof</a>: what a proof tool must show, and which functions it needs</li>\n";
    }
    if has("BUILD.md") {
        files += "<li><a href=\"BUILD.html\">The record</a>: who built it, how many tries it took, and what the judges said</li>\n";
    }
    if !files.is_empty() {
        files = format!("<ul>\n{files}</ul>\n");
    }
    let guide = if has("GUIDE.md") {
        "<p><a class=\"button\" href=\"GUIDE.html\">Start coding, step by step</a></p>\n<p class=\"note\">Or read the puzzle below, and find your own way.</p>\n"
    } else {
        "<p class=\"note\">This mission has no step-by-step guide. Read the puzzle, run the cases, and repair the first red one.</p>\n"
    };
    // The words can be on two lines of the file.
    let words = text.split_whitespace().collect::<Vec<_>>().join(" ");
    let untested = if words.contains("have no case") {
        "<p>Some things have no case. The puzzle says which ones, so check them yourself.</p>\n"
    } else {
        ""
    };
    // Day 0 works from the start, so a player has nothing to commit there.
    let commit = if n == 0 {
        "git commit --allow-empty -m \"Day 0\"".to_string()
    } else {
        format!("git add -A\ngit commit -m \"Day {n}\"")
    };
    let link = |d: &Day, class: &str, word: &str| {
        format!(
            "<a class=\"{class}\" href=\"{up}{}/index.html\"><small>{word}</small>Day {}: {}</a>",
            d.folder,
            d.number,
            escape(&d.title)
        )
    };
    let before = i.checked_sub(1).map(|b| link(&days[b], "before", "Before"));
    let after = days.get(i + 1).map(|d| link(d, "after", "Next"));
    let main = format!(
        r#"<div class="briefing" data-day="{n}">
<p class="id">Mission {n} <span class="state"></span></p>
<h1>{title}</h1>
<p class="note peek" hidden>You look at a locked mission. It is locked again when you come back. Solve the days before it to open it.</p>
<div class="lock" hidden>
<p><strong>This mission is locked.</strong> Each day needs the days before it, so solve those first.</p>
<p><a class="button" href="{up}index.html#missions">Go to the missions</a> <button type="button" class="break">Break the lock</button></p>
</div>
<div class="open">
<p class="note where">You solve this in <a href="{up}index.html#play">your own fork of chips-play</a>.</p>
{guide}{puzzle}
</div>
</div>
<section class="after-puzzle open">
<h2 id="cases">{count} cases say when you are done</h2>
{untested}<p>Write the code in the folder <code>crates</code> of your copy, <a href="{up}index.html#play">chips-play</a>. Then run the cases of this day in that folder, in PowerShell:</p>
<pre><code>$env:CHIPS_DAY = {n}; cargo test -p chips --test days</code></pre>
<p>Or in another shell:</p>
<pre><code>CHIPS_DAY={n} cargo test -p chips --test days</code></pre>
<p>Without <code>CHIPS_DAY</code>, the cases of all days run. Is your program in another language? Then set <code>CHIPS_BIN</code> to its full path first.</p>
<details><summary>Show the {count} cases</summary>
<div class="wide"><table class="cases"><thead><tr><th>Case</th><th>Command</th><th>Exit code</th></tr></thead><tbody>
{rows}</tbody></table></div></details>
{files}<div class="push">
<h3>All cases pass? Push it</h3>
<pre><code>{commit}
git push</code></pre>
<p>The pipeline of your fork runs the cases again. When its job "Day {n}" is green, this day is solved. Is there no such job? Then a case fails there, and the page of the pipeline says which one.</p>
</div>
<div class="by-fork" role="status"></div>
<p class="ask" hidden><button type="button" class="quiet">Ask GitHub again</button></p>
<p class="choose" hidden><a class="button" href="{up}index.html#play">Follow your fork</a> <button type="button" class="quiet">I play without a fork</button></p>
<div class="alone" hidden>
<p><span class="result" role="status"></span> <button type="button" class="solve">All cases pass: mark day {n}</button></p>
<p class="note">Without a fork, nobody runs the cases for you. This page believes you. Do you have a fork now? <a href="{up}index.html#play">Follow it</a>, and its pipeline decides.</p>
</div>
</section>
<nav class="steps" aria-label="Missions">{before}{after}</nav>"#,
        title = escape(&day.title),
        puzzle = markdown(&path, puzzle, docs, lost),
        count = day.cases.len(),
        before = before.unwrap_or_default(),
        after = after.unwrap_or_default(),
    );
    let title = format!("Day {n}: {}", escape(&day.title));
    shell(&up, &title, "mission", &main)
}

/// The front page.
fn front(days: &[Day], later: &[(usize, String)]) -> String {
    let mut rows = String::new();
    for day in days {
        rows += &format!(
            "<li data-day=\"{n}\"><a href=\"{}/index.html\"><span class=\"n\">{n:02}</span><span class=\"t\">{}</span><span class=\"c\">{} cases</span><span class=\"state\"></span></a></li>\n",
            day.folder,
            escape(&day.title),
            day.cases.len(),
            n = day.number,
        );
    }
    let mut soon = String::new();
    for (n, title) in later {
        soon += &format!(
            "<li><span class=\"n\">{n:02}</span><span class=\"t\">{}</span></li>\n",
            escape(title)
        );
    }
    let cases: usize = days.iter().map(|d| d.cases.len()).sum();
    let level = HeadingLevel::H1;
    let main = format!(
        r#"<section class="hero">
<div>
<{level}>One byte changed. Would you know?</{level}>
<p>chips is a small tool. It ties a promise, its test and a program together, and tells you when one of them changes.</p>
<p>You write chips yourself, one mission at a time, in any language.</p>
<p class="where">You solve the missions in <a href="index.html#play">your own fork of chips-play</a>, a repository with only the code of day 0.</p>
<p><a class="button" href="{first}/index.html" id="start">Start with day {n}</a> <a href="docs/introduction.html">What is chips?</a></p>
</div>
<div class="screen" id="terminal">
<p class="bar">chips</p>
<div class="lines">
<pre id="log" role="log" aria-label="Terminal"><b>$ chips verify note.txt note.txt.sig signers release</b>
ana
<i># exit code 0: yes, ana signed exactly this</i>

<i># somebody changes one byte of note.txt</i>

<b>$ chips verify note.txt note.txt.sig signers release</b>
<em>chips: the signature is not good for these bytes</em>
<i># exit code 1: no</i>
</pre>
<form hidden><label for="command">$</label><input id="command" autocomplete="off" autocapitalize="off" spellcheck="false" placeholder="type help" aria-label="Command"></form>
</div>
</div>
</section>
<section id="missions">
<h2>Missions</h2>
<p>Each mission is one day of the plan, and adds one part to the same tool: your chips. Take as long as you want. A <strong>case</strong> is one test of your program, and there are {cases}. Solve a mission to open the next. <span id="score"></span></p>
<ol class="missions">
{rows}</ol>
</section>
<section id="play">
<h2>Play in your fork</h2>
<p>You need <a href="https://git-scm.com">Git</a>, <a href="https://rustup.rs">Rust</a> and an account on GitHub. The cases run with Rust, also when you write chips in another language.</p>
<p>A fork is your own copy of chips-play on GitHub. Its pipeline runs the cases after each push, and this website shows what passed. So your fork keeps the score, and there is no database here.</p>
<ol>
<li><a href="https://github.com/typebox/chips-play/fork">Fork chips-play on GitHub</a>. It has the puzzles, and only the code of day 0.</li>
<li>Open <strong>Actions</strong> in your fork, and turn the pipelines on.</li>
<li>Give the name of your fork here.
<form id="fork" hidden><label for="fork-name">Your fork on GitHub</label><div><input id="fork-name" autocomplete="off" autocapitalize="off" spellcheck="false" placeholder="your-name/chips-play"><button>Follow</button> <button type="button" class="again" hidden>Ask again</button> <button type="button" class="stop" hidden>Stop</button></div></form>
<div id="fork-state" role="status"></div></li>
<li>Get the files. <span class="own">Write your name on GitHub in place of <code>YOUR-NAME</code>:</span>
<pre><code>git clone https://github.com/<span class="fork-name">YOUR-NAME/chips-play</span>.git chips-play</code></pre></li>
<li>Open day 0 and press "Start coding, step by step". Days 0 and 1 lead you through each step. From day 2 on, read the puzzle, and write the code in the folder <code>crates</code>.</li>
<li>Do all cases of the day pass? Commit, and run <code>git push</code>. When the job of that day is green, the next day opens.</li>
</ol>
<p class="note">A day that you did not solve yet has no job, so the pipeline is red only when something broke. Your fork must be public. Change nothing in <code>days</code> and in <code>.github</code>, or the day does not count. You can still cheat, because it is your fork: this is your progress, and not proof for somebody else.</p>
<details id="alone"><summary>Play without a fork</summary>
<p>You need no account for this. Nobody runs the cases for you, so you mark each day yourself. This browser remembers it, and nobody else sees it.</p>
<pre><code>git clone https://github.com/typebox/chips-play.git chips-play</code></pre>
<p>Then open day 0. At the end of its page, press "I play without a fork". While you follow a fork, only its pipeline counts. Your own marks come back when you press Stop.</p></details>
</section>
<section class="rules">
<h2>The rules of the game</h2>
<ul>
<li><strong>Read the puzzle, then write the code.</strong> Any language is fine. The cases test your program from outside.</li>
<li><strong>An outside tool says what is right.</strong> <code>sha256sum</code>, <code>ssh-keygen</code> and a YAML reader know nothing about chips. When they do not agree with you, look again.</li>
<li><strong>"I do not know" is not "yes".</strong> A program that cannot do its work must say so.</li>
<li><strong>Can you beat Haiku?</strong> A small AI model solved the days from 1 on, with the same puzzles. The record of each day says how many tries it needed, and where it went wrong.</li>
</ul>
</section>
<section>
<h2>Not open yet</h2>
<p>These days are <a href="docs/plan.html">in the plan</a>, and they have no puzzle yet. When a new day opens, commit your work and get the day with <code>git pull --no-rebase --no-edit https://github.com/typebox/chips-play.git main</code>.</p>
<ol class="soon">
{soon}</ol>
</section>"#,
        first = days.first().map_or("", |d| &d.folder),
        n = days.first().map_or(0, |d| d.number),
    );
    shell(
        "",
        "chips: build it yourself, one mission at a time",
        "front",
        &main,
    )
}
