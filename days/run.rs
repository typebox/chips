//! Runs each case under `days/` against a built chips, from outside: files and arguments in,
//! output and exit code out. `days/README.md` gives the form of a case.
//!
//! `CHIPS_BIN` names another build to test, in any language. `CHIPS_DAY` is the number of one day, and
//! then only the cases of that day run.
//!
//! Some cases have a script `linux.sh`. It makes what Git cannot hold on each computer, such as a pipe,
//! so these cases run only on Linux.
//!
//! It takes no code from the build that it tests: chips is never the judge.

use sha2::{Digest, Sha256};
use std::collections::BTreeMap;
use std::ffi::OsString;
use std::path::{Path, PathBuf};
use std::process::{Command, Output, Stdio};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::time::{Duration, Instant, SystemTime};
use std::{env, fs, thread};

/// How long a case with a script can take. A build that waits for a pipe waits for ever.
const LIMIT: Duration = Duration::from_secs(20);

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
/// bytes. A link has its target, and a pipe has nothing, because a read of it can wait for ever. No
/// `dir` means no file.
fn contents(dir: &Path, start: &str) -> BTreeMap<String, Vec<u8>> {
    let mut all = BTreeMap::new();
    let Ok(entries) = fs::read_dir(dir) else {
        return all;
    };
    for entry in entries {
        let path = entry.unwrap().path();
        let name = format!("{start}{}", path.file_name().unwrap().to_string_lossy());
        let kind = fs::symlink_metadata(&path).unwrap().file_type();
        if kind.is_symlink() {
            let target = fs::read_link(&path).unwrap();
            all.insert(name, format!("a link to {}", target.display()).into());
        } else if kind.is_dir() {
            all.insert(format!("{name}/"), Vec::new());
            all.extend(contents(&path, &format!("{name}/")));
        } else if kind.is_file() {
            all.insert(name, fs::read(&path).unwrap());
        } else {
            all.insert(name, b"not a file".to_vec());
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

/// Whether `path` is a regular file, and not a link to one.
fn is_file(path: &Path) -> bool {
    fs::symlink_metadata(path).is_ok_and(|meta| meta.is_file())
}

/// Runs `command`, and stops it after `limit`. No result means that it was stopped.
fn run_with_limit(command: &mut Command, limit: Duration) -> Option<Output> {
    let mut child = command.spawn().unwrap();
    let start = Instant::now();
    // These cases write a few lines, so the output fits in the pipes between the two programs.
    while child.try_wait().unwrap().is_none() {
        if start.elapsed() > limit {
            child.kill().unwrap();
            child.wait().unwrap();
            return None;
        }
        thread::sleep(Duration::from_millis(5));
    }
    Some(child.wait_with_output().unwrap())
}

fn sha256_hex(bytes: &[u8]) -> String {
    let hash = Sha256::digest(bytes);
    hash.iter().map(|b| format!("{b:02x}")).collect()
}

/// The argument with the byte FF in each place of `mark`.
#[cfg(unix)]
fn with_byte(arg: &str, mark: Option<&str>) -> OsString {
    use std::os::unix::ffi::OsStringExt;
    let Some(mark) = mark else {
        return arg.into();
    };
    let parts: Vec<&[u8]> = arg.split(mark).map(str::as_bytes).collect();
    OsString::from_vec(parts.join(&0xff))
}

/// Windows has no such argument, and no case with one runs there.
#[cfg(not(unix))]
fn with_byte(arg: &str, _: Option<&str>) -> OsString {
    arg.into()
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
    let script = case.join("linux.sh");
    if script.exists() {
        let made = Command::new("sh").arg(script).current_dir(work).status();
        assert!(made.unwrap().success(), "{}: linux.sh", case.display());
    }
    // Each file gets an old date, so that each write shows, also one with the same bytes.
    let before = contents(work, "");
    for name in before.keys().filter(|name| is_file(&work.join(name))) {
        let file = fs::File::options().write(true).open(work.join(name));
        file.unwrap().set_modified(old()).unwrap();
    }
    // An argument with a line end in it cannot be on one line of `args`, so a mark stands for it.
    let mark = read("line-end").map(|m| m.trim_end().to_string());
    let args = args.lines().map(|arg| match &mark {
        Some(mark) => arg.replace(mark, "\n"),
        None => arg.to_string(),
    });
    // The same for a byte that is not UTF-8.
    let byte = read("not-utf8").map(|m| m.trim_end().to_string());
    let args = args.map(|arg| with_byte(&arg, byte.as_deref()));
    let mut command = Command::new(bin);
    command.args(args).current_dir(work).stdin(Stdio::null());
    let result = if case.join("linux.sh").exists() {
        // The output of the case can go to a place that the script names, such as a full disk.
        let to = read("stdout-to").map(|to| fs::File::options().write(true).open(to.trim_end()));
        command.stdout(to.map_or_else(Stdio::piped, |file| file.unwrap().into()));
        command.stderr(Stdio::piped());
        // Nothing can wait there, and a slow language can need its time.
        let limit = if read("stdout-to").is_some() {
            Duration::MAX
        } else {
            LIMIT
        };
        match run_with_limit(&mut command, limit) {
            Some(result) => result,
            None => return vec!["chips did not end in 20 seconds".into()],
        }
    } else {
        command
            .output()
            .unwrap_or_else(|e| panic!("{}: {e}", bin.display()))
    };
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
    if let Some(count) = read("stderr-lines")
        && err.lines().count().to_string() != count.trim()
    {
        wrong.push(format!("stderr-lines: not {} lines: {err:?}", count.trim()));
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
            Some(_) if name.ends_with('/') => {}
            Some(_)
                if before.get(name) == Some(bytes)
                    && is_file(&work.join(name))
                    && date(&work.join(name)) != old() =>
            {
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
    let work = Path::new(env!("CARGO_TARGET_TMPDIR"));
    let mut all = Vec::new();
    let mut chosen = folders(&days);
    if let Ok(day) = env::var("CHIPS_DAY") {
        let number: u32 = day.parse().expect("CHIPS_DAY is the number of a day");
        let start = format!("{number:02}-");
        chosen.retain(|d| d.file_name().unwrap().to_string_lossy().starts_with(&start));
    }
    for day in chosen {
        let cases = folders(&day.join("cases"));
        assert!(!cases.is_empty(), "{} has no case", day.display());
        all.extend(cases);
    }
    let linux = cfg!(target_os = "linux");
    all.retain(|case| linux || !case.join("linux.sh").exists());
    assert!(!all.is_empty(), "no case found");
    // Each thread takes the next case until there is none, and it has a folder of its own.
    let next = AtomicUsize::new(0);
    let threads = thread::available_parallelism().map_or(1, usize::from);
    let mut wrong: Vec<(usize, String)> = thread::scope(|scope| {
        let runs: Vec<_> = (0..threads)
            .map(|n| {
                let (all, bin, days, next) = (&all, &bin, &days, &next);
                scope.spawn(move || {
                    let mut wrong = Vec::new();
                    let work = work.join(format!("case-{n}"));
                    loop {
                        let i = next.fetch_add(1, Ordering::Relaxed);
                        let Some(case) = all.get(i) else {
                            return wrong;
                        };
                        let name = case.strip_prefix(days).unwrap().display();
                        let found = check(bin, case, &work);
                        wrong.extend(found.iter().map(|w| (i, format!("{name}: {w}"))));
                    }
                })
            })
            .collect();
        runs.into_iter().flat_map(|r| r.join().unwrap()).collect()
    });
    wrong.sort();
    let lines: Vec<String> = wrong.into_iter().map(|(_, line)| line).collect();
    assert!(lines.is_empty(), "\n{}\n", lines.join("\n"));
}
