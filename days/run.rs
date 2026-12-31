//! Runs each case under `days/` against a built chips, from outside: files and arguments in,
//! output and exit code out. `days/README.md` gives the form of a case.
//!
//! `CHIPS_BIN` names another build to test, in any language. `CHIPS_DAY` is the number of one day, and
//! then only the cases of that day run.
//!
//! It takes no code from the build that it tests: chips is never the judge.

use sha2::{Digest, Sha256};
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::{Duration, SystemTime};
use std::{env, fs};

fn folders(dir: &Path) -> Vec<PathBuf> {
    let entries = fs::read_dir(dir).unwrap_or_else(|e| panic!("{}: {e}", dir.display()));
    let mut all: Vec<PathBuf> = entries.map(|e| e.unwrap().path()).collect();
    all.retain(|p| p.is_dir());
    all.sort();
    all
}

fn copy(from: &Path, to: &Path) {
    fs::create_dir_all(to).unwrap();
    for entry in fs::read_dir(from).unwrap() {
        let path = entry.unwrap().path();
        let target = to.join(path.file_name().unwrap());
        if path.is_dir() {
            copy(&path, &target);
        } else {
            fs::copy(&path, &target).unwrap();
        }
    }
}

/// Each file below `dir`, by its path with `/`, with its bytes. A folder has a `/` at the end and no
/// bytes. No `dir` means no file.
fn contents(dir: &Path, start: &str) -> BTreeMap<String, Vec<u8>> {
    let mut all = BTreeMap::new();
    let Ok(entries) = fs::read_dir(dir) else {
        return all;
    };
    for entry in entries {
        let path = entry.unwrap().path();
        let name = format!("{start}{}", path.file_name().unwrap().to_string_lossy());
        if path.is_dir() {
            all.insert(format!("{name}/"), Vec::new());
            all.extend(contents(&path, &format!("{name}/")));
        } else {
            all.insert(name, fs::read(&path).unwrap());
        }
    }
    all
}

/// The date that each file has before chips runs: the year 2001.
fn old() -> SystemTime {
    SystemTime::UNIX_EPOCH + Duration::from_secs(1_000_000_000)
}

fn date(file: &Path) -> SystemTime {
    fs::metadata(file).unwrap().modified().unwrap()
}

fn sha256_hex(bytes: &[u8]) -> String {
    let hash = Sha256::digest(bytes);
    hash.iter().map(|b| format!("{b:02x}")).collect()
}

/// What is wrong with the case, or nothing when it passes.
fn check(bin: &Path, case: &Path, work: &Path) -> Vec<String> {
    let read = |name: &str| fs::read_to_string(case.join(name)).ok();
    let (Some(args), Some(exit)) = (read("args"), read("exit")) else {
        return vec!["the case needs the files 'args' and 'exit'".into()];
    };
    let _ = fs::remove_dir_all(work);
    fs::create_dir_all(work).unwrap();
    if case.join("files").is_dir() {
        copy(&case.join("files"), work);
    }
    // Each file gets an old date, so that each write shows, also one with the same bytes.
    let before = contents(work, "");
    for name in before.keys().filter(|name| !name.ends_with('/')) {
        let file = fs::File::options().write(true).open(work.join(name));
        file.unwrap().set_modified(old()).unwrap();
    }
    // An argument with a line end in it cannot be on one line of `args`, so a mark stands for it.
    let mark = read("line-end").map(|m| m.trim_end().to_string());
    let args = args.lines().map(|arg| match &mark {
        Some(mark) => arg.replace(mark, "\n"),
        None => arg.to_string(),
    });
    let result = Command::new(bin)
        .args(args)
        .current_dir(work)
        .output()
        .unwrap_or_else(|e| panic!("{}: {e}", bin.display()));
    let text = |b: &[u8]| String::from_utf8_lossy(b).replace("\r\n", "\n");
    let (out, err) = (text(&result.stdout), text(&result.stderr));

    let mut wrong = Vec::new();
    let code = result
        .status
        .code()
        .map_or("none".into(), |c| c.to_string());
    if code != exit.trim() {
        wrong.push(format!("exit code {code}, expected {}", exit.trim()));
    }
    if let Some(expected) = read("stdout")
        && out != expected
    {
        wrong.push(format!("stdout is {out:?}, expected {expected:?}"));
    }
    // The comparison above does not see a Windows line end. This one sees each byte.
    if let Some(expected) = read("stdout-sha256")
        && sha256_hex(&result.stdout) != expected.trim()
    {
        wrong.push(format!(
            "the bytes of stdout are {:?}",
            String::from_utf8_lossy(&result.stdout)
        ));
    }
    for part in read("stderr-lacks").unwrap_or_default().lines() {
        if err.contains(part) {
            wrong.push(format!("stderr-lacks: {part:?} is in {err:?}"));
        }
    }
    for (name, actual) in [("stdout-has", &out), ("stderr-has", &err)] {
        for part in read(name).unwrap_or_default().lines() {
            if !actual.contains(part) {
                wrong.push(format!("{name}: {part:?} is not in {actual:?}"));
            }
        }
    }
    let mut lines = err.lines();
    for start in read("stderr-starts").unwrap_or_default().lines() {
        if !lines.any(|line| line.starts_with(start)) {
            wrong.push(format!(
                "stderr-starts: no line starts with {start:?}, in this order, in {err:?}"
            ));
            break;
        }
    }
    // chips writes the files of `after`, and nothing else.
    let written = contents(&case.join("after"), "");
    let mut expected = before.clone();
    expected.extend(written);
    let after = contents(work, "");
    for (name, bytes) in &expected {
        match after.get(name) {
            None => wrong.push(format!("{name} is not there")),
            Some(now) if now != bytes => wrong.push(format!(
                "the file {name} has the bytes {:?}, expected {:?}",
                String::from_utf8_lossy(now),
                String::from_utf8_lossy(bytes)
            )),
            Some(_) if work.join(name).is_symlink() => wrong.push(format!("{name} is a link")),
            Some(_) if name.ends_with('/') => {}
            Some(_) if before.get(name) == Some(bytes) && date(&work.join(name)) != old() => {
                wrong.push(format!(
                    "chips wrote the file {name}, and nothing changed in it"
                ));
            }
            Some(_) => {}
        }
    }
    for name in after.keys().filter(|name| !expected.contains_key(*name)) {
        wrong.push(format!("chips made {name}"));
    }
    wrong
}

#[test]
fn each_case_of_each_day_passes() {
    let days = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../days");
    let bin = env::var_os("CHIPS_BIN").map_or(env!("CARGO_BIN_EXE_chips").into(), PathBuf::from);
    let work = Path::new(env!("CARGO_TARGET_TMPDIR")).join("case");
    let (mut count, mut wrong) = (0, Vec::new());
    let mut chosen = folders(&days);
    if let Ok(day) = env::var("CHIPS_DAY") {
        let number: u32 = day.parse().expect("CHIPS_DAY is the number of a day");
        let start = format!("{number:02}-");
        chosen.retain(|d| d.file_name().unwrap().to_string_lossy().starts_with(&start));
    }
    for day in chosen {
        let cases = folders(&day.join("cases"));
        assert!(!cases.is_empty(), "{} has no case", day.display());
        for case in cases {
            count += 1;
            let name = case.strip_prefix(&days).unwrap().display().to_string();
            wrong.extend(
                check(&bin, &case, &work)
                    .iter()
                    .map(|w| format!("{name}: {w}")),
            );
        }
    }
    assert!(count > 0, "no case found");
    assert!(wrong.is_empty(), "\n{}\n", wrong.join("\n"));
}
