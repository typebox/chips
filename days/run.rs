//! Runs each case under `days/` against a built chips, from outside: files and arguments in,
//! output and exit code out. `days/README.md` gives the form of a case.
//!
//! `CHIPS_BIN` names another build to test, in any language. `CHIPS_DAY` is the number of one day, and
//! then only the cases of that day run.
//!
//! It takes no code from the build that it tests: chips is never the judge.

use sha2::{Digest, Sha256};
use std::path::{Path, PathBuf};
use std::process::Command;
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
