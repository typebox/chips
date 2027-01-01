//! The command `chips audit <folder> <traces> <audits>`. It reads each record in `<audits>`, and
//! says for each requirement whether the record is missing, old, unclear, or has its text: `no flag`
//! or one line for each flag. The answer is for a person. No gate reads it.

use crate::folders::Folders;
use crate::request::model_of;
use chips_ask::{Kept, read_kept, reply_text};
use chips_core::is_id;
use chips_find::find;
use chips_plugin::{Exit, report};
use chips_tests::Finder;
use chips_trace::list_names;
use std::collections::HashMap;
use std::fs;
use std::io::{self, Write};
use std::path::Path;

/// Runs the command. It checks the folders in the order of the steps of the puzzle, and it stops with
/// 3 at the first one that is wrong. After that it prints one answer for each requirement.
///
/// # Errors
///
/// The error of writing to `out` or `err`.
pub fn run(
    folder: &Path,
    traces: &Path,
    audits: &Path,
    finders: &[Finder],
    out: &mut dyn Write,
    err: &mut dyn Write,
) -> io::Result<Exit> {
    let rows = match find(folder) {
        Ok(rows) => rows,
        Err(lines) => return report(err, &lines),
    };
    let mut folders = match Folders::new(folder, traces, finders, &rows) {
        Ok(folders) => folders,
        Err(lines) => return report(err, &lines),
    };
    let records = match read_records(audits) {
        Ok(records) => records,
        Err(lines) => return report(err, &lines),
    };
    // Only the traces of the requirements that have a record are read, as step 7 of the puzzle says.
    let with_record: Vec<&str> = rows
        .iter()
        .map(|row| row.id.as_str())
        .filter(|id| records.contains_key(*id))
        .collect();
    let unclear = folders.unreadable(with_record);
    if !unclear.is_empty() {
        return report(err, &unclear);
    }
    let shown = audits.to_string_lossy().into_owned();
    for row in &rows {
        let answers = match records.get(&row.id) {
            None => vec!["missing".to_string()],
            Some(kept) => answer(&mut folders, &row.id, kept, &shown),
        };
        for answer in answers {
            writeln!(out, "{}  {answer}", row.id)?;
        }
    }
    Ok(Exit::Pass)
}

/// The answers for one record, in the order of the table of the puzzle. A record is old when chips
/// would write other bytes today, and then its text is not read. Each answer is one word, or for a
/// text with flags, one line for each flag.
fn answer(folders: &mut Folders, id: &str, kept: &Kept, shown: &str) -> Vec<String> {
    let current = model_of(&kept.request).is_some_and(|model| {
        folders
            .request(id, &model)
            .is_ok_and(|bytes| bytes == kept.request)
    });
    if !current {
        return vec!["old".to_string()];
    }
    let text = match reply_text(kept, &format!("{shown}/{id}")) {
        Ok(text) => text,
        Err(_) => return vec!["unclear".to_string()],
    };
    match text_lines(&text) {
        Some(lines) => lines.into_iter().map(str::to_string).collect(),
        None => vec!["unclear".to_string()],
    }
}

/// The answer of a text, when its form is one of the two good forms. chips splits the text at each
/// line end, and an empty line does not count. Then the text is `no flag`, or lines that each start
/// with `flag: ` and a character that is not a space or a tab. Each other text is no answer.
pub fn text_lines(text: &str) -> Option<Vec<&str>> {
    let lines: Vec<&str> = text.split('\n').filter(|line| !line.is_empty()).collect();
    if lines == ["no flag"] {
        return Some(lines);
    }
    if lines.is_empty() {
        return None;
    }
    let good = lines.iter().all(|line| {
        line.strip_prefix("flag: ")
            .and_then(|rest| rest.chars().next())
            .is_some_and(|first| first != ' ' && first != '\t')
    });
    good.then_some(lines)
}

/// Reads the folder `<audits>`: each name that does not start with a dot is a record for the
/// requirement of that id, and each record must have the form of `chips reply`'s steps 1 and 2. The
/// records are given by their id. The lines are in the order of the bytes of the names, and a name
/// that is not UTF-8 or has a control character gets one line together, which comes first.
///
/// # Errors
///
/// The lines for standard error: the folder cannot be read, or a name or a record is wrong.
pub fn read_records(audits: &Path) -> Result<HashMap<String, Kept>, Vec<String>> {
    let shown = audits.to_string_lossy().into_owned();
    let names = match list_names(audits) {
        Ok(names) => names,
        Err(e) => return Err(vec![format!("{shown}: cannot read the folder: {e}")]),
    };
    let mut lines = Vec::new();
    let mut records = HashMap::new();
    let mut unclear = false;
    for name in &names {
        let Some(text) = name
            .to_str()
            .filter(|text| !text.chars().any(char::is_control))
        else {
            unclear = true;
            continue;
        };
        let name_shown = format!("{shown}/{text}");
        if !is_id(text.as_bytes()) {
            lines.push(format!("{name_shown}: the name is not an id"));
            continue;
        }
        let path = audits.join(text);
        match fs::symlink_metadata(&path) {
            Ok(meta) if meta.file_type().is_symlink() => {
                lines.push(format!(
                    "{name_shown}: it is a link, and chips does not follow a link"
                ));
            }
            Ok(meta) if meta.is_dir() => match read_kept(&path, &name_shown) {
                Ok(kept) => {
                    records.insert(text.to_string(), kept);
                }
                Err(record_lines) => lines.extend(record_lines),
            },
            Ok(_) => lines.push(format!("{name_shown}: it is not a folder")),
            Err(e) => lines.push(format!("{name_shown}: cannot read it: {e}")),
        }
    }
    if unclear {
        lines.insert(
            0,
            format!("{shown}: a name in this folder is not UTF-8 or has a control character"),
        );
    }
    if lines.is_empty() {
        Ok(records)
    } else {
        Err(lines)
    }
}

#[cfg(test)]
mod tests {
    use super::{read_records, text_lines};
    use std::fs;
    use std::path::Path;

    #[test]
    fn a_folder_of_records_skips_a_dot_name_and_names_each_wrong_one_in_order() {
        let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../target/audit-tests/records");
        let _ = fs::remove_dir_all(&root);
        fs::create_dir_all(root.join(".hidden")).unwrap();
        fs::create_dir_all(root.join("RQ-one-door")).unwrap();
        fs::write(root.join("not-an-id"), b"x").unwrap();
        let shown = root.to_string_lossy().into_owned();
        let lines = read_records(&root).err().unwrap();
        assert_eq!(lines.len(), 2, "{lines:?}");
        assert!(
            lines[0].starts_with(&format!("{shown}/RQ-one-door/record.txt: ")),
            "{lines:?}"
        );
        assert_eq!(
            lines[1],
            format!("{shown}/not-an-id: the name is not an id")
        );
    }

    #[test]
    fn a_folder_that_is_not_there_is_one_line_with_its_path() {
        let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../target/audit-tests/missing");
        let _ = fs::remove_dir_all(&root);
        let lines = read_records(&root).err().unwrap();
        assert_eq!(lines.len(), 1, "{lines:?}");
        assert!(lines[0].starts_with(&format!("{}: cannot read the folder: ", root.display())));
    }

    #[test]
    fn the_two_good_forms_are_the_only_answers() {
        assert_eq!(text_lines("no flag\n"), Some(vec!["no flag"]));
        assert_eq!(
            text_lines("\n\nflag: a\n\nflag: b\n"),
            Some(vec!["flag: a", "flag: b"])
        );
        assert_eq!(text_lines("flag: a\tb\n"), Some(vec!["flag: a\tb"]));
        for wrong in [
            "",
            "\n",
            "No flag",
            "no flag.",
            "no flag\nflag: x",
            "flag: ",
            "flag:  x",
            "flag:\tx",
            "flag:x",
            "flag: x\n \n",
            " flag: x",
        ] {
            assert_eq!(text_lines(wrong), None, "{wrong:?}");
        }
    }
}
