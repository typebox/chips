//! Makes the website of chips from the folders `days/` and `docs/`, and from two folders of its own:
//! `site/follow/` explains each day to people who do not code, and `site/kitchen/` shows how the
//! example solves it.
//!
//! It writes to `target/site`. It stops when a link in a document goes nowhere.

mod colors;

use pulldown_cmark::{
    CodeBlockKind, CowStr, Event, HeadingLevel, Options, Parser, Tag, TagEnd, html,
};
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
    for top in ["days", "docs", "site/follow", "site/kitchen"] {
        collect(root, &root.join(top), &mut docs)?;
    }
    docs.insert(
        "CONTRIBUTING.md".into(),
        read(&root.join("CONTRIBUTING.md"))?,
    );
    docs.insert("SECURITY.md".into(), read(&root.join("SECURITY.md"))?);
    let days = days(root, &docs)?;
    if out.exists() {
        fs::remove_dir_all(out).map_err(|e| format!("{}: {e}", out.display()))?;
    }
    write(out, "known.js", &known(root, &days)?)?;
    for name in ["style.css", "fork.js", "site.js"] {
        write(out, name, &read(&root.join("site/static").join(name))?)?;
    }
    copy(root, out, "card.png")?;
    for font in entries(&root.join("site/static/fonts"))? {
        copy(root, out, &format!("fonts/{}", name_of(&font)))?;
    }
    let mut lost = Vec::new();
    for day in &days {
        let path = plain(day.number);
        let page = follow_day(root, &days, day, &docs, &mut lost)?;
        write(out, &page_of(&path), &page)?;
    }
    for (path, text) in &docs {
        if path.starts_with("site/follow/") || path.starts_with("site/kitchen/") {
            continue;
        }
        // A lens has no page of its own. It is on the page of its document.
        if path.contains("/lenses/") {
            continue;
        }
        let page = match days
            .iter()
            .position(|d| *path == format!("{}/README.md", d.folder))
        {
            Some(i) => {
                let kitchen = kitchen(root, &days[i], &docs, &mut lost)?;
                mission(&days, i, text, &kitchen, &docs, &mut lost)
            }
            None => document(path, text, &days, &docs, &mut lost),
        };
        write(out, &page_of(path), &page)?;
    }
    write(
        out,
        "follow/index.html",
        &follow_index(&days, &docs, &mut lost)?,
    )?;
    let plan = docs.get("docs/plan.md").ok_or("there is no plan")?;
    if !lost.is_empty() {
        return Err(format!("links that go nowhere:\n{}", lost.join("\n")));
    }
    write(out, "how-to-play.html", &how_to_play(&days, &docs))?;
    write(out, "docs/index.html", &docs_index())?;
    write(out, "index.html", &front(&days, &later(plan, &days)))?;
    let mut pages = BTreeMap::new();
    load(out, out, &mut pages)?;
    let lost = lost_parts(&pages);
    if !lost.is_empty() {
        return Err(format!(
            "links to a part that the page does not have:\n{}",
            lost.join("\n")
        ));
    }
    Ok(())
}

/// Reads each finished page in `folder`, by its path in the site.
fn load(out: &Path, folder: &Path, pages: &mut BTreeMap<String, String>) -> Result<(), String> {
    for path in entries(folder)? {
        if path.is_dir() {
            load(out, &path, pages)?;
        } else if path.extension().is_some_and(|e| e == "html") {
            let name = path.strip_prefix(out).unwrap_or(&path);
            pages.insert(name.to_string_lossy().replace('\\', "/"), read(&path)?);
        }
    }
    Ok(())
}

/// The links such as `page.html#part` to a page of the site that has no such part.
fn lost_parts(pages: &BTreeMap<String, String>) -> Vec<String> {
    let parts: BTreeSet<(&str, &str)> = pages
        .iter()
        .flat_map(|(page, html)| values(html, "id").map(move |id| (page.as_str(), id)))
        .collect();
    let mut lost = Vec::new();
    for (page, html) in pages {
        for link in values(html, "href").filter(|l| !l.contains("://")) {
            let Some((file, part)) = link.split_once('#') else {
                continue;
            };
            let to = if file.is_empty() {
                Some(page.clone())
            } else {
                path_of(page, file)
            };
            if !to.is_some_and(|to| parts.contains(&(to.as_str(), part))) {
                lost.push(format!("{page}: {link}"));
            }
        }
    }
    lost
}

/// Each value of the attribute `name` in some HTML. Text between the tags does not count.
fn values<'a>(html: &'a str, name: &str) -> impl Iterator<Item = &'a str> {
    let start = format!(" {name}=\"");
    html.split('<').skip(1).filter_map(move |tag| {
        let tag = tag.split('>').next()?;
        tag.split_once(&start)?.1.split('"').next()
    })
}

/// What Git answers, as it is.
fn git(root: &Path, args: &[&str]) -> Result<String, String> {
    let out = process::Command::new("git")
        .arg("-C")
        .arg(root)
        .args(args)
        .output();
    let out = out.map_err(|e| format!("git: {e}"))?;
    if !out.status.success() {
        return Err(format!("git: {}", String::from_utf8_lossy(&out.stderr)));
    }
    Ok(String::from_utf8_lossy(&out.stdout).into_owned())
}

/// The fingerprints that Git gives to each day, to the judge and to the pipeline, for each version in
/// the history. A fork can be a few versions behind, and that is fine.
fn known(root: &Path, days: &[Day]) -> Result<String, String> {
    let git = |args: &[&str]| git(root, args).map(|text| text.trim().to_string());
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

/// Copies a file of the folder `static` as it is.
fn copy(root: &Path, out: &Path, name: &str) -> Result<(), String> {
    let to = out.join(name);
    fs::create_dir_all(to.parent().unwrap_or(out))
        .and_then(|()| fs::copy(root.join("site/static").join(name), to))
        .map(|_| ())
        .map_err(|e| format!("{name}: {e}"))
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

/// What a page shows for `@SERVER@`, which is the false server of a case. It has another port in each run.
const SERVER: &str = "http://127.0.0.1:8080";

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
            let args = args.replace("@SERVER@", SERVER);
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

/// A day of the plan that has no puzzle yet.
struct Later {
    number: usize,
    title: String,
    /// What the day is about, in one sentence of the plan.
    hint: String,
}

/// Each day of the plan that has no puzzle. It can be between two days that have one.
fn later(plan: &str, days: &[Day]) -> Vec<Later> {
    let mut found = Vec::new();
    for part in plan.split("\n### Day ").skip(1) {
        let (line, text) = part.split_once('\n').unwrap_or((part, ""));
        let Some((number, title)) = line.split_once(". ") else {
            continue;
        };
        let title = title.split(" *(").next().unwrap_or(title);
        let (intro, points) = text.split_once("- **").unwrap_or((text, ""));
        let about = if intro.trim().is_empty() {
            points
                .split("\n- **")
                .next()
                .and_then(|p| p.strip_prefix("Requirement:**"))
                .unwrap_or("")
        } else {
            intro
        };
        let words: String = Parser::new(about)
            .filter_map(|e| match e {
                Event::Text(t) | Event::Code(t) => Some(t.to_string()),
                Event::SoftBreak => Some(" ".into()),
                _ => None,
            })
            .collect();
        let hint = words.split_once(". ").map_or(words.trim(), |(h, _)| h);
        if let Ok(number) = number.parse()
            && days.iter().all(|day| day.number != number)
        {
            found.push(Later {
                number,
                title: title.to_string(),
                hint: capital(hint.trim_end_matches('.')),
            });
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

/// The page of a document. `README.md` is the index of its folder. The folder `site` is not in the
/// address of a page.
fn page_of(path: &str) -> String {
    let path = path.strip_prefix("site/").unwrap_or(path);
    match path.strip_suffix("README.md") {
        Some(folder) => format!("{folder}index.html"),
        None => format!("{}.html", path.strip_suffix(".md").unwrap_or(path)),
    }
}

/// The way from the page of a document back to the front page.
fn up(path: &str) -> String {
    "../".repeat(page_of(path).matches('/').count())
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
            // The language after the three signs says which words of the code get a color.
            Event::Start(Tag::CodeBlock(CodeBlockKind::Fenced(language)))
                if colors::kinds(&language, "").is_some() =>
            {
                let mut code = String::new();
                for e in events.by_ref() {
                    match e {
                        Event::End(TagEnd::CodeBlock) => break,
                        Event::Text(t) => code.push_str(&t),
                        _ => {}
                    }
                }
                Event::Html(block(&language, &code).into())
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

/// What chips is, for a search engine and for a link in a chat.
const DESCRIPTION: &str = "chips ties a promise, the result of its test and a program together, and tells you when the promise or the program changes. Build it yourself, one mission at a time, or follow along without coding.";

/// A paper cone with three chips. It is the mark of the front page and the icon of each page.
const CONE: &str = r##"<svg class="cone" viewBox="0 0 48 57" aria-hidden="true"><g stroke="#10204A" stroke-width="2.5" stroke-linejoin="round"><g fill="#F2A900"><rect x="11" y="6" width="8" height="26" rx="1.5" transform="rotate(-13 15 19)"/><rect x="29" y="6" width="8" height="26" rx="1.5" transform="rotate(13 33 19)"/><rect x="20" y="2" width="8" height="28" rx="1.5"/></g><path fill="#FFFFFF" d="M5 22H43L24 55Z"/></g><path fill="#C81E1E" d="M12.5 23.3h6.5L23 51ZM29 23.3h6.5L25 51Z"/></svg>"##;

/// Marks each link that is a whole item of a list, so that the style can make it easy to press.
fn line_links(page: &str) -> String {
    const START: &str = "<li><a href";
    let mut parts = page.split(START);
    let mut out = parts.next().unwrap_or("").to_string();
    for part in parts {
        let whole = part
            .split_once("</a>")
            .is_some_and(|(_, after)| after.trim_start().starts_with("</li>"));
        out += if whole {
            "<li><a class=\"line\" href"
        } else {
            START
        };
        out += part;
    }
    out
}

/// One page, with the parts that all pages share.
fn shell(up: &str, title: &str, class: &str, main: &str) -> String {
    let main = line_links(main);
    let icon = CONE
        .replace("<svg ", "<svg xmlns='http://www.w3.org/2000/svg' ")
        .replace('"', "'")
        .replace('#', "%23")
        .replace('<', "%3C")
        .replace('>', "%3E");
    format!(
        r##"<!DOCTYPE html>
<html lang="en">
<head>
<meta charset="utf-8">
<meta name="viewport" content="width=device-width, initial-scale=1">
<meta name="color-scheme" content="light">
<meta name="theme-color" content="#C81E1E">
<title>{title}</title>
<meta name="description" content="{DESCRIPTION}">
<meta property="og:type" content="website">
<meta property="og:site_name" content="chips">
<meta property="og:title" content="{title}">
<meta property="og:description" content="{DESCRIPTION}">
<meta property="og:image" content="https://typebox.github.io/chips/card.png">
<meta property="og:image:alt" content="One byte changed. Would you know?">
<meta name="twitter:card" content="summary_large_image">
<link rel="icon" href="data:image/svg+xml,{icon}">
<link rel="stylesheet" href="{up}style.css">
</head>
<body class="{class}" data-up="{up}">
<a class="skip" href="#main">Go to the text</a>
<header><a class="home" href="{up}index.html">chips</a>
<nav aria-label="Pages"><a href="{up}index.html#missions">Missions</a><a href="{up}how-to-play.html">How to play</a><a href="{up}follow/index.html">Follow along</a><a href="{up}docs/index.html">Docs</a></nav></header>
<main id="main">
{main}
</main>
<footer><p>These pages come from the repository <a href="https://github.com/typebox/chips">chips</a>. They send nothing to anybody, until you give the name of your fork. Then your browser asks GitHub about it.</p><p>The code and the texts have the licence <a href="https://github.com/typebox/chips/blob/main/LICENSE">Apache-2.0</a>.</p></footer>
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
    let text = markdown(path, body, docs, lost);
    // The introduction starts with its own words. Then the website shows who chips is for, and a picture.
    main += &match text.split_once("<h2") {
        Some((start, rest)) if path == "docs/introduction.md" => {
            format!("{start}{}<h2{rest}", for_whom())
        }
        _ => text,
    };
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

/// The three steps of a kitchen: the name of each one in the page, and its title in the file.
const STEPS: [(&str, &str); 3] = [
    ("nudge", "A nudge"),
    ("approach", "The approach"),
    ("code", "The code"),
];

/// Where the kitchen of a day is, as a path in the repository.
fn kitchen_of(number: usize) -> String {
    format!("site/kitchen/{number:02}.md")
}

/// How the example solves a day, in three closed steps. Each step is inside the one before it, so they
/// open in order with no script too. It is empty for a day that has no such file yet.
fn kitchen(root: &Path, day: &Day, docs: &Docs, lost: &mut Vec<String>) -> Result<String, String> {
    let file = kitchen_of(day.number);
    let Some(text) = docs.get(&file) else {
        eprintln!("site: TODO: day {} has no kitchen, {file}", day.number);
        return Ok(String::new());
    };
    let (header, body) = split(text);
    let commit = header.iter().find(|(n, _)| *n == "commit").map(|c| c.1);
    let commit = commit.ok_or(format!("{file}: the header has no commit"))?;
    if commit.len() != 40 || !commit.bytes().all(|b| b.is_ascii_hexdigit()) {
        return Err(format!("{file}: write all 40 characters of the commit"));
    }
    // A commit of another history has no page on GitHub that stays.
    git(root, &["merge-base", "--is-ancestor", commit, "HEAD"])
        .map_err(|e| format!("{file}: {commit} is not in this history. {e}"))?;
    let parts: Vec<(&str, &str)> = body
        .split("\n## ")
        .skip(1)
        .map(|part| part.split_once('\n').unwrap_or((part, "")))
        .collect();
    if !parts.iter().map(|p| p.0).eq(STEPS.iter().map(|s| s.1)) {
        let names = STEPS.map(|s| s.1).join("', '");
        return Err(format!("{file}: the parts must be '{names}'"));
    }
    // The folders `site/kitchen` and `days/<day>` are equally deep, so a link is right for both.
    let page = format!("{}/README.md", day.folder);
    let mut broken = Vec::new();
    let mut inside = String::new();
    for ((name, title), (_, words)) in STEPS.iter().zip(&parts).rev() {
        let words = pieces(root, &file, commit, words)?;
        let mut words = markdown(&page, &words, docs, &mut broken);
        if *name == "code" && docs.contains_key(&format!("{}/BUILD.md", day.folder)) {
            words +=
                "<p><a class=\"line\" href=\"BUILD.html\">See where Haiku went wrong</a></p>\n";
        }
        inside = format!(
            "<details data-step=\"{name}\"><summary><h3>{title}</h3></summary>\n{words}{inside}</details>\n"
        );
    }
    lost.extend(broken.iter().map(|l| l.replacen(&page, &file, 1)));
    // A person without code can come here from the page of this day without code, and goes back there.
    let inside = format!(
        "{inside}<p><a class=\"line\" href=\"{}\">Not a coder? Read this day without code</a></p>\n",
        format_args!("{}{}", up(&page), page_of(&plain(day.number)))
    );
    let inside = link_terms(&inside, &up(&page), docs, day.number);
    Ok(format!(
        "<details class=\"kitchen\" id=\"kitchen\" data-step=\"kitchen\"><summary><h2>Peek in the kitchen</h2> <span>This shows how the example solves the day. It gives the answer away.</span></summary>\n{inside}</details>\n"
    ))
}

/// Puts the real lines in the place of `<!-- code path 12-34 -->`, from the commit of the kitchen. So
/// nobody types them again, and the link shows the same lines.
fn pieces(root: &Path, file: &str, commit: &str, text: &str) -> Result<String, String> {
    let mut out = String::new();
    for line in text.lines() {
        let Some(mark) = line.trim().strip_prefix("<!-- ") else {
            out += line;
            out.push('\n');
            continue;
        };
        let words: Vec<&str> = mark.trim_end_matches(" -->").split(' ').collect();
        let ["code", path, range] = words[..] else {
            return Err(format!("{file}: what is '{line}'?"));
        };
        if !path.ends_with(".rs") {
            return Err(format!(
                "{file}: {path} is not Rust, so it gets wrong colors"
            ));
        }
        let whole = git(root, &["show", &format!("{commit}:{path}")])?;
        let kinds = colors::kinds("rust", &whole).unwrap_or_default();
        let code: Vec<&str> = whole.lines().collect();
        let (first, last) = range
            .split_once('-')
            .and_then(|(a, b)| Some((a.parse::<usize>().ok()?, b.parse::<usize>().ok()?)))
            .filter(|(a, b)| 1 <= *a && a <= b && *b <= code.len())
            .ok_or(format!("{file}: {path} has no lines {range}"))?;
        // The spaces that each line starts with go away, so a phone shows the start of the code. The code
        // keeps its own form, because each line loses the same number.
        let start: usize = whole
            .split_inclusive('\n')
            .take(first - 1)
            .map(str::len)
            .sum();
        let code = &code[first - 1..last];
        let extra = code
            .iter()
            .filter(|l| !l.trim().is_empty())
            .map(|l| l.len() - l.trim_start_matches(' ').len())
            .min()
            .unwrap_or(0);
        let mut from = start;
        let code: Vec<String> = whole[start..]
            .split_inclusive('\n')
            .take(code.len())
            .map(|l| {
                let text = l.trim_end_matches(['\r', '\n']).get(extra..).unwrap_or("");
                let html = color(text, kinds.get(from + extra..).unwrap_or(&[]));
                from += l.len();
                html
            })
            .collect();
        // An empty line would end the block for the reader of Markdown, so each line end is a sign.
        let code = code.join("&#10;");
        out += &format!(
            "<p class=\"from\"><a class=\"line\" href=\"https://github.com/typebox/chips/blob/{commit}/{path}#L{first}-L{last}\">{path}, lines {first} to {last}</a></p>\n<pre class=\"piece\" tabindex=\"0\" role=\"group\" aria-label=\"Code of {path}, lines {first} to {last}\"><code>{code}</code></pre>\n"
        );
    }
    Ok(out)
}

/// The command that runs the cases of day `n`, in PowerShell and in each other shell.
fn run_cases(n: usize) -> [String; 2] {
    let test = "cargo test -p chips --test days";
    [
        block("powershell", &format!("$env:CHIPS_DAY = {n}; {test}")),
        block("sh", &format!("CHIPS_DAY={n} {test}")),
    ]
}

/// A block of code in a language that has colors.
fn block(language: &str, code: &str) -> String {
    let html = match colors::kinds(language, code) {
        Some(kinds) => color(code, &kinds),
        None => escape(code),
    };
    format!("<pre><code class=\"language-{language}\">{html}</code></pre>\n")
}

/// Some code as HTML. `kinds` has the class of each byte.
fn color(line: &str, kinds: &[&str]) -> String {
    let mut out = String::new();
    let mut from = 0;
    for part in kinds[..line.len()].chunk_by(|a, b| a == b) {
        let text = escape(&line[from..from + part.len()]);
        from += part.len();
        out += &match part[0] {
            "" => text,
            kind => format!("<span class=\"{kind}\">{text}</span>"),
        };
    }
    out
}

/// The page of a day. `kitchen` is the closed part at its end.
fn mission(
    days: &[Day],
    i: usize,
    text: &str,
    kitchen: &str,
    docs: &Docs,
    lost: &mut Vec<String>,
) -> String {
    let day = &days[i];
    let path = format!("{}/README.md", day.folder);
    let n = day.number;
    let up = up(&path);
    let puzzle = text.split_once('\n').map_or(text, |(_, rest)| rest);
    // The file of a day can lead to the introduction, for a reader on GitHub. The page has that link in
    // its first line already.
    let puzzle = match puzzle.trim_start().split_once("\n\n") {
        Some((first, rest)) if first.starts_with("New here?") => rest,
        _ => puzzle,
    };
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
        "<div class=\"open\">\n<p><a class=\"button\" href=\"GUIDE.html\">Start coding, step by step</a></p>\n</div>\n"
    } else {
        ""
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
    let push = block("sh", &format!("{commit}\ngit push"));
    let [in_power, in_sh] = run_cases(n);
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
    let mark = if kitchen.is_empty() {
        ""
    } else {
        " <span class=\"peeked\" hidden>peeked</span> <button type=\"button\" class=\"clear\" hidden>Clear this mark</button>"
    };
    // A locked page shows the links and this line too, so they are not in a part that the lock closes.
    let peek = if kitchen.is_empty() {
        ""
    } else {
        "<p class=\"note\"><a class=\"line\" href=\"#kitchen\">Stuck, or just reading? Peek in the kitchen</a></p>\n"
    };
    let main = format!(
        r#"<div class="briefing" data-day="{n}">
<p class="id">Mission {n} <span class="state"></span>{mark}</p>
<h1>{title}</h1>
<p class="note peek" tabindex="-1" hidden>You look at a locked mission. It is locked again when you come back. Solve the days before it to open it.</p>
<div class="lock" hidden>
<p><strong>This mission is locked.</strong> Each day needs the days before it, so solve those first.</p>
<p class="calls"><a class="button" href="{up}index.html#missions">Go to the missions</a> <button type="button" class="break">Break the lock</button></p>
</div>
{guide}<p class="links">Not a coder? <a href="{up}follow/{n:02}.html">Read this day without code</a> · New here? <a href="{up}docs/introduction.html">Read the introduction</a> · <a class="where" href="{up}how-to-play.html">How to play</a></p>
{peek}<div class="open">
{puzzle}
</div>
</div>
<section class="after-puzzle open">
<h2 id="cases">{count} cases say when you are done</h2>
{untested}<p>Write the code in the folder <code>crates</code> of your copy, <a href="{up}how-to-play.html">chips-play</a>. Then run the cases of this day in that folder, in PowerShell:</p>
{in_power}<p>Or in another shell:</p>
{in_sh}<p>Do you have no Rust on this computer? <a class="codespace" href="https://codespaces.new/typebox/chips-play?quickstart=1" target="_blank" rel="noopener">Code in the browser</a> with GitHub Codespaces, and use the second command there.</p>
<p>Without <code>CHIPS_DAY</code>, the cases of all days run. Is your program in another language? Then set <code>CHIPS_BIN</code> to its full path first.</p>
<details><summary>Show the {count} cases</summary>
<div class="wide"><table class="cases"><thead><tr><th>Case</th><th>Command</th><th>Exit code</th></tr></thead><tbody>
{rows}</tbody></table></div></details>
{files}<div class="push">
<h3>All cases pass? Push it</h3>
{push}<p>The pipeline of your fork runs the cases again. When its job "Day {n}" is green, this day is solved, and the next one opens. Is there no such job? Then a case fails there, and the page of the pipeline says which one.</p>
</div>
<div class="by-fork" role="status"></div>
<p class="ask" hidden><button type="button" class="quiet">Ask GitHub again</button></p>
<p class="choose calls" hidden><a class="button" href="{up}how-to-play.html#in-your-fork">Follow your fork</a> <button type="button" class="quiet">I play without a fork</button></p>
<div class="alone" hidden>
<p><span class="result" role="status"></span> <button type="button" class="solve">All cases pass: mark day {n}</button></p>
<p class="note">Without a fork, nobody runs the cases for you. This page believes you. Do you have a fork now? <a href="{up}how-to-play.html#in-your-fork">Follow it</a>, and its pipeline decides.</p>
</div>
</section>
{kitchen}<nav class="steps" aria-label="Missions">{before}{after}</nav>"#,
        title = escape(&day.title),
        puzzle = markdown(&path, puzzle, docs, lost),
        count = day.cases.len(),
        before = before.unwrap_or_default(),
        after = after.unwrap_or_default(),
    );
    let title = format!("Day {n}: {}", escape(&day.title));
    shell(&up, &title, "mission", &main)
}

/// The plain page of a day, as a path in the repository.
fn plain(number: usize) -> String {
    format!("site/follow/{number:02}.md")
}

/// The question of a day: the title of its plain page, when it has one.
fn question(day: &Day, docs: &Docs) -> Option<String> {
    docs.get(&plain(day.number))
        .map(|text| heading(text).to_string())
}

/// The picture of a promise, its test and a program, and the receipt that ties them together. The food
/// of the shop is above the words, and the words are those of the documents.
const DIAGRAM: &str = r##"<figure class="ties"><svg viewBox="0 0 480 300" role="img" aria-labelledby="ties-name ties-text"><title id="ties-name">How chips ties three things together</title><desc id="ties-text">Three boxes: the promise, the test and the program. Each has a line to one box below them, the receipt.</desc><path d="M75 128V168H240M405 128V168H240M240 128V220"/><rect x="5" y="8" width="140" height="120"/><rect x="170" y="8" width="140" height="120"/><rect x="335" y="8" width="140" height="120"/><rect class="tied" x="120" y="220" width="240" height="64"/>
<g class="food"><g fill="#F2A900"><rect x="56" y="22" width="9" height="34" rx="1.5" transform="rotate(-12 60 39)"/><rect x="85" y="22" width="9" height="34" rx="1.5" transform="rotate(12 89 39)"/><rect x="70.5" y="18" width="9" height="38" rx="1.5"/></g><path fill="#FFFFFF" d="M258 32C274 26 274 48 255 47"/><path fill="#FFFFFF" d="M212 26C222 33 246 33 260 28C262 46 252 54 240 54C226 54 220 44 212 26Z"/><path fill="#FFFFFF" d="M394 32H416L420 56H390Z"/><path fill="#E6E6E6" d="M394 32C394 15 416 15 416 32Z"/></g>
<text class="food-name" x="75" y="97">The promise</text><text class="food-name" x="240" y="97">The test</text><text class="food-name" x="405" y="97">The program</text><text class="tied" x="240" y="259">the receipt</text></svg>
<figcaption>In a receipt, a person says that a test tool gave this program a "pass" for this promise. chips cannot know if that is true. When the promise or the program changes, chips tells you that the receipt is not current any more.</figcaption></figure>
"##;

/// Puts the real cases in the place of `<!-- case name -->` and `<!-- file name path -->`, so that
/// an example is never older than the puzzle.
fn examples(root: &Path, day: &Day, text: &str) -> Result<String, String> {
    let mut out = String::new();
    for line in text.lines() {
        let mark = line
            .strip_prefix("<!-- ")
            .and_then(|l| l.strip_suffix(" -->"));
        let Some(mark) = mark else {
            out += line;
            out.push('\n');
            continue;
        };
        let words: Vec<&str> = mark.split(' ').collect();
        let folder = |name: &str| root.join(&day.folder).join("cases").join(name);
        match words[..] {
            ["case", name] => {
                let case = day.cases.iter().find(|c| c.name == name);
                let case = case.ok_or(format!("day {}: no case {name}", day.number))?;
                out += &example(&folder(name), case)?;
            }
            ["file", name, file] => {
                let text = read(&folder(name).join("files").join(file))?;
                out += &format!("<pre class=\"demo\"><code>{}</code></pre>\n", escape(&text));
            }
            _ => return Err(format!("day {}: what is '{mark}'?", day.number)),
        }
    }
    Ok(out)
}

/// The commands that ask chips for a yes or a no. Each other command does some work, and a "yes" after
/// it would mislead: a report with a "fail" in it is read correctly too.
const QUESTIONS: [&str; 7] = [
    "verify",
    "verify-receipt",
    "check",
    "words",
    "gate",
    "gate-with-waivers",
    "full-gate",
];

/// One case as a person sees it: the command, the answer and the meaning of the exit code.
fn example(folder: &Path, case: &Case) -> Result<String, String> {
    let has = |name: &str| {
        let file = folder.join(name);
        if file.exists() {
            read(&file)
        } else {
            Ok(String::new())
        }
    };
    let command = case.command.split(' ').nth(1).unwrap_or("");
    let meaning = match case.exit.as_str() {
        "0" if QUESTIONS.contains(&command) => "yes",
        "0" => "done",
        "1" => "no",
        "2" => "the command is wrong, so chips did nothing",
        _ => "no answer, because chips cannot do this work",
    };
    let mut said = escape(&has("stdout")?);
    // A case fixes the start of a message or a part of it. Each build has its own words for the rest.
    for line in has("stderr-starts")?.lines() {
        said += &format!("<em>{} …</em>\n", escape(line.trim_end()));
    }
    for line in has("stderr-has")?.lines() {
        if said.contains(&escape(line.trim_end())) {
            continue;
        }
        said += &format!("<em>… {} …</em>\n", escape(line.trim_end()));
    }
    if said.is_empty() {
        said = "<em>…</em>\n".into();
    }
    let said = said.replace("@SERVER@", SERVER);
    Ok(format!(
        "<pre class=\"demo\"><b>$ {}</b>\n{said}<i># {}: {meaning}</i></pre>\n",
        escape(&case.command),
        case.exit
    ))
}

/// The first term in `text`, and the longest one at that place: its start, its end and its number in
/// `terms`. A plural counts too, and a part of a longer word does not.
fn first_term(text: &str, terms: &[(String, String)]) -> Option<(usize, usize, usize)> {
    let lower = text.to_ascii_lowercase();
    let edge = |c: Option<char>| !c.is_some_and(|c| c.is_alphanumeric() || c == '-');
    let found = terms.iter().enumerate().filter_map(|(i, (term, _))| {
        lower.match_indices(term.as_str()).find_map(|(at, _)| {
            let end = at + term.len();
            let end = end + usize::from(lower[end..].starts_with('s'));
            let whole = edge(lower[..at].chars().last()) && edge(lower[end..].chars().next());
            whole.then_some((at, end, i))
        })
    });
    found.min_by_key(|(at, end, _)| (*at, std::cmp::Reverse(*end)))
}

/// Gives the first use of each word of the dictionary a link to its page. It changes no heading, no
/// link and no example. "Day" and "rule" have their common meaning in these pages. A word of a day after
/// `last` gets no link, because a page of an earlier day uses it with its common meaning too.
fn link_terms(page: &str, up: &str, docs: &Docs, last: usize) -> String {
    let mut terms: Vec<(String, String)> = Vec::new();
    for (path, text) in docs
        .iter()
        .filter(|(p, _)| p.starts_with("docs/dictionary/"))
    {
        let header = split(text).0;
        let field = |name| header.iter().find(|(n, _)| *n == name).map(|(_, v)| *v);
        let day: usize = field("day").and_then(|d| d.parse().ok()).unwrap_or(0);
        if let Some(term) = field("term")
            && !["day", "rule"].contains(&term)
            && day <= last
        {
            terms.push((term.to_lowercase(), page_of(path)));
        }
    }
    // "Gate question" comes before "gate".
    terms.sort_by_key(|(term, _)| std::cmp::Reverse(term.len()));
    let mut out = String::new();
    let mut closed = 0;
    let mut rest = page;
    while !rest.is_empty() {
        if rest.starts_with('<') {
            let end = rest.find('>').map_or(rest.len(), |e| e + 1);
            let (tag, after) = rest.split_at(end);
            let name: String = tag
                .trim_start_matches(['<', '/'])
                .chars()
                .take_while(|c| c.is_alphanumeric())
                .collect();
            if ["a", "h1", "h2", "h3", "pre", "code", "svg", "summary"].contains(&name.as_str()) {
                closed += if tag.starts_with("</") { -1 } else { 1 };
            }
            out += tag;
            rest = after;
            continue;
        }
        let (mut text, after) = rest.split_at(rest.find('<').unwrap_or(rest.len()));
        rest = after;
        if closed == 0 {
            while let Some((at, end, i)) = first_term(text, &terms) {
                let (_, to) = terms.remove(i);
                out += &format!(
                    "{}<a class=\"term\" href=\"{up}{to}\">{}</a>",
                    &text[..at],
                    &text[at..end]
                );
                text = &text[end..];
            }
        }
        out += text;
    }
    out
}

/// How to read an example. It is on each plain page, because a reader can start on any of them.
const LEGEND: &str = r#"<section class="legend">
<h2>How to read the examples</h2>
<ul>
<li>After the <code>$</code> is what a person types: the word chips, what it must do, and what it needs for that, such as the names of files.</li>
<li>Below it is what chips says. A <code>…</code> stands for words that can be different in each program.</li>
<li>A name such as <code>RQ-one-door</code> is the id of a requirement. A long row of letters and numbers is a fingerprint.</li>
<li>The last line has the number that the command ends with, and its meaning: 0 is yes or done, 1 is no, 2 is a wrong command, and 3 is no answer.</li>
</ul>
</section>
"#;

/// The page of a day for people who do not code.
fn follow_day(
    root: &Path,
    days: &[Day],
    day: &Day,
    docs: &Docs,
    lost: &mut Vec<String>,
) -> Result<String, String> {
    let path = plain(day.number);
    let (n, up) = (day.number, up(&path));
    let asks = question(day, docs).unwrap_or_else(|| day.title.clone());
    let text = match docs.get(&path) {
        Some(text) => {
            let body = text.split_once('\n').map_or("", |(_, rest)| rest);
            markdown(&path, &examples(root, day, body)?, docs, lost)
        }
        // A new day can come before its plain page, and the website must still work.
        None => {
            eprintln!("site: TODO: day {n} has no plain page, {path}");
            "<p class=\"warning\">TODO: this day has no page without code yet.</p>\n".into()
        }
    };
    let record = if docs.contains_key(&format!("{}/BUILD.md", day.folder)) {
        format!(
            "<p class=\"note\"><a href=\"{up}{}/BUILD.html\">The full record of this day</a> is for people who code.</p>\n",
            day.folder
        )
    } else {
        String::new()
    };
    let at = days.iter().position(|d| d.number == n).unwrap_or(0);
    let link = |d: &Day, class: &str, word: &str| {
        format!(
            "<a class=\"{class}\" href=\"{:02}.html\"><small>{word}: day {}</small>{}</a>",
            d.number,
            d.number,
            escape(&question(d, docs).unwrap_or_else(|| d.title.clone()))
        )
    };
    let before = at
        .checked_sub(1)
        .map_or(String::new(), |b| link(&days[b], "before", "Before"));
    let after = days.get(at + 1).map_or_else(
        || "<a class=\"after\" href=\"index.html\"><small>That was the last open day</small>See all days</a>".into(),
        |d| link(d, "after", "Next"),
    );
    let kitchen = if docs.contains_key(&kitchen_of(n)) {
        format!(
            "\n<p class=\"note\"><a class=\"line\" href=\"{up}{}/index.html#kitchen\">Want to see the code? Peek in the kitchen for this day.</a></p>",
            day.folder
        )
    } else {
        String::new()
    };
    let main = format!(
        r#"<div class="follow" data-day="{n}">
<p class="id">Without code · Day {n}: {title}</p>
<h1>{asks}</h1>
<p class="note">New here? chips ties a promise, the result of its test and a program together. A promise is a business rule, written so that a tool can check it. <a href="index.html">Start here</a>.</p>
{text}<p class="mark" hidden><button type="button" class="read">Mark day {n} as read</button> <span class="result" role="status"></span></p>
</div>
<nav class="steps" aria-label="Days">{before}{after}</nav>
<p class="note">Do you write code? <a href="{up}{folder}/index.html">Build day {n} yourself</a>.</p>{kitchen}"#,
        title = escape(&day.title),
        asks = escape(&asks),
        text = link_terms(&format!("{text}{record}{LEGEND}"), &up, docs, usize::MAX),
        folder = day.folder,
    );
    Ok(shell(
        &up,
        &format!("Day {n}: {}", escape(&asks)),
        "text plain",
        &main,
    ))
}

/// The first page for people who do not code, with the question of each day.
fn follow_index(days: &[Day], docs: &Docs, lost: &mut Vec<String>) -> Result<String, String> {
    let path = "site/follow/README.md";
    let text = docs.get(path).ok_or(format!("there is no {path}"))?;
    let text = markdown(path, text, docs, lost);
    let text = link_terms(&text, &up(path), docs, usize::MAX).replace("<!-- diagram -->", DIAGRAM);
    let mut rows = String::new();
    for day in days {
        rows += &format!(
            "<li data-day=\"{n}\"><a href=\"{n:02}.html\"><span class=\"n\">{n:02}</span><span class=\"t\">{}</span><span class=\"state\"></span></a></li>\n",
            escape(&question(day, docs).unwrap_or_else(|| day.title.clone())),
            n = day.number
        );
    }
    let first = days.first().map_or(0, |d| d.number);
    let main = format!(
        "{text}<p><a class=\"button\" href=\"{first:02}.html\" id=\"follow-start\">Read day {first}</a></p>\n<h2 id=\"days\">The question of each day</h2>\n<p id=\"follow-score\" role=\"status\">This browser remembers what you read, and nobody else sees it.</p>\n<ol class=\"missions questions\">\n{rows}</ol>\n"
    );
    Ok(shell(
        &up(path),
        "Follow along without coding",
        "text plain",
        &main,
    ))
}

/// How many missions the board of the front page shows: the open day and the next four.
const SHOWN: usize = 5;

/// The line below the one mission that is open.
const SERVING: &str =
    r#"<p class="serving"><span aria-hidden="true">^ </span>Now serving. Start here</p>"#;

/// The names of parts that were on the front page before. An old link finds the right button here, and
/// the script sends it on to the page that has the part now.
const OLD_NAMES: &str = r#"<span id="play"></span><span id="in-your-fork"></span><span id="without-a-fork"></span><span id="new-days"></span><span id="who"></span>"#;

/// The front page. It does three things only: it says what chips asks, it lets you choose your way, and
/// it shows the next missions. All the rest has a page of its own.
fn front(days: &[Day], later: &[Later]) -> String {
    // Nobody solved a mission yet. The script changes that when a browser or a fork says more.
    let mut rows: Vec<(usize, String)> = days
        .iter()
        .enumerate()
        .map(|(i, day)| {
            let (class, state) = if i == 0 {
                ("open-row", "open")
            } else {
                ("locked-row", "locked")
            };
            // The label is the whole row in words, for a person who hears the page. The script changes its
            // last word, and moves the line "Now serving", when another day is open.
            let row = format!(
                "<li class=\"{class}\" data-day=\"{n}\"><a href=\"{}/index.html\" aria-label=\"Day {n}, {title}, {cases} cases, {state}\"><span class=\"n\">{n:02}</span><span class=\"t\">{title}</span><span class=\"c\">{cases}</span><span class=\"state {state}\">{state}</span></a>{}</li>\n",
                day.folder,
                if i == 0 { SERVING } else { "" },
                title = escape(&day.title),
                cases = day.cases.len(),
                n = day.number,
            );
            (day.number, row)
        })
        .collect();
    let only_rows = |rows: &[(usize, String)]| -> String { rows.iter().map(|r| &*r.1).collect() };
    let shown = only_rows(&rows[..rows.len().min(SHOWN)]);
    for day in later {
        let row = format!(
            "<li class=\"soon\"><span class=\"n\"><span class=\"word\">Day </span>{:02}<span class=\"word\">, </span></span><span class=\"t\">{}<span class=\"word\">, </span></span><span class=\"state\">not open<span class=\"word\">. </span></span><small>{}.</small></li>\n",
            day.number,
            escape(&day.title),
            escape(&day.hint)
        );
        rows.push((day.number, row));
    }
    rows.sort_by_key(|row| row.0);
    let level = HeadingLevel::H1;
    let main = format!(
        r##"<section class="hero">
<div class="pitch">
<p class="brand">{CONE}<span><span>Fresh checks daily</span> <span>Open from day 0</span></span></p>
<{level}><span>One byte changed.</span> <span>Would you know?</span></{level}>
<p class="promise">A company makes promises: "The door of the fire exit opens from inside." chips ties each promise to the result of its test and to the program, and tells you when the promise or the program changes.</p>
<p><a class="hook" href="docs/introduction.html"><strong>"You promised that. How do you know that it is still true?"</strong> <span>Read how chips answers this, on one page</span></a></p>
<p class="calls">{OLD_NAMES}<a class="button" href="how-to-play.html">I write code</a> <a class="button quiet" href="follow/index.html">I don't write code</a></p>
<p class="dare">A small AI model solved the missions too. <a href="how-to-play.html#haiku">Can you beat Haiku?</a></p>
</div>
<section class="board" id="missions">
<h2>Today's missions</h2>
<p class="columns" aria-hidden="true"><span>Day</span><span>Cases</span></p>
<ol class="missions now">
{shown}</ol>
<p id="score" role="status"></p>
<div id="fork-state" role="status"></div>
<details class="full"><summary><span class="more">See the full menu: all {count} missions</span><span class="less">Show only the next missions</span></summary>
<p class="columns" aria-hidden="true"><span>Day</span><span>Mission</span><span>Cases</span><span>State</span></p>
<ol class="missions">
{rows}</ol>
<p class="later peeks" hidden>Only this browser knows where you peeked. <button type="button" class="quiet">Clear the "peeked" marks</button></p>
<p class="later">The days that are not open are <a href="docs/plan.html">in the plan</a>, and they have no puzzle yet.</p>
</details>
<p class="small next">Solve one to open the next.</p>
<p class="small">Take as long as you want.</p>
</section>
</section>
<section class="try-it">
<h2>Try it</h2>
<div class="screen" id="terminal">
<p class="bar">chips</p>
<div class="lines">
<pre id="log" role="log" aria-label="Terminal"><b class="long">$ chips verify note.txt note.txt.sig signers release</b><b class="short">$ chips verify a.txt a.sig team release</b>
ana
<i># 0: yes, ana signed exactly this</i>

<i># somebody changes one byte of the file</i>

<b class="long">$ chips verify note.txt note.txt.sig signers release</b><b class="short">$ chips verify a.txt a.sig team release</b>
<em>chips: the signature is not good for these bytes</em>
<i># 1: no</i>
</pre>
<form hidden><label for="command">$</label><input id="command" autocomplete="off" autocapitalize="off" spellcheck="false" placeholder="type here" aria-label="Command"></form>
</div>
<p class="try" hidden><button type="button">help</button> <button type="button">ls</button> <button type="button">status</button></p>
</div>
</section>"##,
        rows = only_rows(&rows),
        count = days.len(),
    );
    shell(
        "",
        "chips: build it yourself, one mission at a time",
        "front",
        &main,
    )
}

/// How a person who writes code plays: two ways, one below the other. The style shows one at a time.
fn how_to_play(days: &[Day], docs: &Docs) -> String {
    let cases: usize = days.iter().map(|d| d.cases.len()).sum();
    let records: String = days
        .iter()
        .filter(|d| docs.contains_key(&format!("{}/BUILD.md", d.folder)))
        .map(|d| {
            format!(
                "<li><a href=\"{}/BUILD.html\">Day {}</a></li>\n",
                d.folder, d.number
            )
        })
        .collect();
    let kitchens: String = days
        .iter()
        .filter(|d| docs.contains_key(&kitchen_of(d.number)))
        .map(|d| {
            format!(
                "<li><a href=\"{}/index.html#kitchen\">Day {}</a></li>\n",
                d.folder, d.number
            )
        })
        .collect();
    let clone_of = |name: &str| {
        let code = format!("git clone https://github.com/{name}.git chips-play\ncd chips-play");
        block("sh", &code)
    };
    let clone = clone_of("typebox/chips-play");
    // `fork.js` puts the name of the fork in this place.
    let name = "YOUR-NAME/chips-play";
    let clone_fork =
        clone_of(name).replace(name, &format!("<span class=\"fork-name\">{name}</span>"));
    let [in_power, in_sh] = run_cases(0);
    let pull = block(
        "sh",
        "git pull --no-rebase --no-edit https://github.com/typebox/chips-play.git main",
    );
    let main = format!(
        r##"<h1>How to play</h1>
<p>Each mission is one day of the plan, and adds one part to your chips. Take as long as you want. A <strong>case</strong> gives your program a command, and says what must come out. There are {cases} cases. When you solve a day, the next one opens.</p>
<p class="calls"><a class="button" href="{first}/index.html" id="start">Start with day {n}</a> <span id="score" role="status"></span></p>
<p class="note">Not a coder? <a href="follow/index.html">Follow along</a>. You write no code. You need no account and no tools.</p>
<nav class="tabs" id="play" aria-label="Two ways to play">
<a class="tab-fork" href="#in-your-fork"><strong>Play in your fork</strong> <span>You write code. GitHub runs the cases and keeps the score.</span></a>
<a class="tab-alone" href="#without-a-fork"><strong>Play without a fork</strong> <span>You write code. All is on your own computer, and you keep the score.</span></a>
</nav>
<section class="setup" id="in-your-fork">
<h2>Play in your fork</h2>
<p>You need an account on GitHub. To code on your own computer, you also need <a href="https://git-scm.com">Git</a> and <a href="https://rustup.rs">Rust</a>. To code in the browser, you install nothing.</p>
<p>A fork is your own copy of chips-play on GitHub. Its pipeline runs the cases after each push, and this website shows what passed. So your fork keeps the score, and there is no database here.</p>
<ol>
<li><a href="https://github.com/typebox/chips-play/fork">Fork chips-play on GitHub</a>. It has the puzzles, and only the code of day 0.</li>
<li>Open <strong>Actions</strong> in your fork, and turn the pipelines on.</li>
<li>Give the name of your fork here.
<form id="fork" hidden><label for="fork-name">Your fork on GitHub</label><div><input id="fork-name" autocomplete="off" autocapitalize="off" spellcheck="false" placeholder="your-name/chips-play"><button>Follow</button> <button type="button" class="again" hidden>Ask again</button> <button type="button" class="stop" hidden>Stop</button></div></form>
<div id="fork-state" role="status"></div></li>
<li>Choose where you write the code.
<p><strong>In the browser.</strong> GitHub opens an editor and a terminal for your fork, in a new tab. Rust is there already.</p>
<p class="calls"><a class="button codespace" href="https://codespaces.new/typebox/chips-play?quickstart=1" target="_blank" rel="noopener">Code in the browser</a></p>
<p class="note">This is GitHub Codespaces. The time counts on your own account, and <a href="https://docs.github.com/en/billing/concepts/product-billing/github-codespaces">GitHub says how much is free</a>. Stop the codespace when you finish. Did you make your fork some time ago? Then press "Sync fork" on its first page before you start, or Rust is not there.</p>
<p><strong>On your own computer.</strong> Get the files. <span class="own">Write your name on GitHub in place of <code>YOUR-NAME</code>:</span>
{clone_fork}</li>
<li>Open day 0 on this website and press "Start coding, step by step". Days 0 and 1 lead you through each step. From day 2 on, read the puzzle, and write the code in the folder <code>crates</code>.</li>
<li>Do all cases of the day pass? Commit, and run <code>git push</code>. When the job of that day is green, the day is solved, and the next one opens.</li>
</ol>
<p class="note">A day that you did not solve yet has no job, so the pipeline is red only when something broke. Your fork must be public. Change nothing in <code>days</code> and in <code>.github</code>, or the day does not count. You can still cheat, because it is your fork: this is your progress, and not proof for somebody else.</p>
</section>
<section class="setup" id="without-a-fork">
<h2>Play without a fork</h2>
<p>You need <a href="https://git-scm.com">Git</a> and <a href="https://rustup.rs">Rust</a>, and no account. All happens on your own computer.</p>
<ol>
<li>Get the files:
{clone}</li>
<li>Open day 0 on this website and press "Start coding, step by step". Days 0 and 1 lead you through each step. From day 2 on, read the puzzle, and write the code in the folder <code>crates</code>.</li>
<li>Run the cases of the day in the folder <code>chips-play</code>. This is for day 0, in PowerShell:
{in_power}And in each other shell:
{in_sh}</li>
<li>Do all cases pass? On the page of the day, below its cases, press "I play without a fork", and mark the day. Then the next one opens.</li>
</ol>
<p class="note">Nobody runs the cases for you, so this page believes you. This browser remembers your marks, and nobody else sees them. While you follow a fork, only its pipeline counts. Your own marks come back when you press Stop in <a href="#in-your-fork">Play in your fork</a>.</p>
</section>
<section>
<h2 id="new-days">Get new days</h2>
<p>When a new day opens, commit your own work first. Then run this in the folder <code>chips-play</code>, with a fork or without one:</p>
{pull}</section>
<section class="rules">
<h2 id="rules">The rules of the game</h2>
<ul>
<li><strong>Read the puzzle, then write the code.</strong> Any language is fine, and the cases run with Rust. They check your program from outside.</li>
<li><strong>An outside tool says what is right.</strong> <code>sha256sum</code>, <code>ssh-keygen</code> and a YAML reader know nothing about chips. When they do not agree with you, look again.</li>
<li><strong>"I do not know" is not "yes".</strong> A program that cannot do its work must say so.</li>
</ul>
</section>
<section>
<h2 id="kitchen">Peek in the kitchen</h2>
<p>Are you stuck, or do you only want to read? The kitchen of a day shows how the example solves it. <strong>It gives the answer away</strong>, so it is closed until you open it.</p>
<p>It has three steps: a nudge, the approach and the code. Stop as soon as you know enough. A locked day has its kitchen too. To look does not solve a day, and it does not lock one. Your browser remembers where you peeked, and nobody else sees it.</p>
<p>These days have a kitchen:</p>
<ul class="records">
{kitchens}</ul>
</section>
<section>
<h2 id="haiku">Can you beat Haiku?</h2>
<p>A small AI model solved the days from 1 on, with the same puzzles. It needed 1 try for some days, and 4 for others. The record of each day says where it went wrong.</p>
<ul class="records">
{records}</ul>
</section>"##,
        first = days.first().map_or("", |d| &d.folder),
        n = days.first().map_or(0, |d| d.number),
    );
    shell("", "How to play", "text howto", &main)
}

/// What the introduction shows below its first words: the readers, the picture and the result.
fn for_whom() -> String {
    format!(
        r#"<h2 id="who">Who is it for?</h2>
<p>chips is for people who want to understand how the code and the business rules change each other. It is a game to learn from, and a tool that you keep.</p>
<ul class="pair">
<li><h3>Developers build it</h3><p>To play the missions, you write code. You build your own chips, one mission at a time. Write it in any language. You need Rust too, because the cases run with Rust. At the end, you have a working chips, and you know how it works.</p><p><a href="../how-to-play.html">See how to play</a></p></li>
<li><h3>Analysts follow it</h3><p>You write no code. You read the question that each day answers, why a business cares, and what went wrong on the way. At the end, you understand what chips tells you.</p><p><a href="../follow/index.html">Follow along without coding</a></p></li>
</ul>
<p>A <strong>promise</strong> is a business rule, written so that a tool can check it. chips ties each promise to the result of its test and to the program. When the promise or the program changes, chips tells you.</p>
{DIAGRAM}<h2 id="built">What you will have built</h2>
<p>After the open days, you have your own working chips. It finds each promise of a project, and the tests that have its tag. It keeps signed receipts, and it says which ones are not current any more. Before a release, it gives one answer for the whole project: yes or no. A yes means that a person on your list signed for each promise.</p>
"#
    )
}

/// The first page of the documents. It names each group of pages one time.
fn docs_index() -> String {
    let main = r#"<h1>Docs</h1>
<ul class="shelf">
<li><h2><a href="introduction.html">Introduction</a></h2><p>What chips is for, and how its documents work together. Read this page first.</p></li>
<li><h2><a href="epics/index.html">Requirements</a></h2><p>What must be true, and what we chose and why. Each one is explained to three readers.</p></li>
<li><h2><a href="dictionary/index.html">Dictionary</a></h2><p>The words with a special meaning in chips.</p></li>
<li><h2><a href="concepts/index.html">Concepts</a></h2><p>The idea of computer science behind each day.</p></li>
</ul>
<h2>For people who work on chips</h2>
<ul>
<li><a href="plan.html">The plan of days</a></li>
<li><a href="architecture.html">The architecture</a></li>
<li><a href="../CONTRIBUTING.html">How to help</a></li>
<li><a href="../SECURITY.html">How to report a security hole</a></li>
</ul>"#;
    shell("../", "Docs", "text", main)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_link_to_a_part_needs_that_part() {
        let page = |html: &str| html.to_string();
        let pages = BTreeMap::from([
            (
                "a/one.html".into(),
                page(
                    "<h2 id=\"here\">x</h2><a class=\"b\" href=\"#here\">1</a><a href=\"../two.html#there\">2</a><a href=\"https://x.org/#no\">3</a><a href=\"../two.html\">4</a> href=\"#text\"",
                ),
            ),
            (
                "two.html".into(),
                page(
                    "<p id=\"there\" data-id=\"not\"><a href=\"a/one.html#there\">1</a><a href=\"#not\">2</a><a href=\"gone.html#x\">3</a>",
                ),
            ),
        ]);
        assert_eq!(
            lost_parts(&pages),
            [
                "two.html: a/one.html#there",
                "two.html: #not",
                "two.html: gone.html#x"
            ]
        );
    }
}
