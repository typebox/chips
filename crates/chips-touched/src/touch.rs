//! The lines of the folder before the change that a diff touches. A trace has only the numbers of
//! old lines, so a new line touches its old neighbours: the line before it and the line after it.
//! This is a choice, and it is wrong sometimes. See DD-touched-counts-new-lines-by-their-neighbours.

use crate::form::{File, Sign, cursor};
use std::collections::BTreeSet;

/// The lines of the old file that a change touches. `len` is the number of lines of the file before
/// the change. A new file has `len` 0, so it touches no line.
pub fn touched(file: &File<'_>, len: u64) -> BTreeSet<u64> {
    let mut set = BTreeSet::new();
    for hunk in &file.hunks {
        let mut old = cursor(hunk);
        let mut block = Block::default();
        for body in &hunk.body {
            match body.sign {
                Sign::Same => {
                    block.flush(&mut set, len);
                    old += 1;
                }
                Sign::Old => {
                    block.start_if_empty(old);
                    block.removes.push(old);
                    old += 1;
                }
                Sign::New => {
                    block.start_if_empty(old);
                    block.adds += 1;
                }
            }
        }
        block.flush(&mut set, len);
    }
    set
}

/// The lines of the hunk that follow each other and are not the same on both sides.
#[derive(Default)]
struct Block {
    /// The old lines that the block removes.
    removes: Vec<u64>,
    /// How many lines the block adds.
    adds: u64,
    /// The number of the old line where the block starts.
    start: u64,
}

impl Block {
    /// Remembers where the block starts, when it has no line yet.
    fn start_if_empty(&mut self, old: u64) {
        if self.removes.is_empty() && self.adds == 0 {
            self.start = old;
        }
    }

    /// Adds the lines that the block touches to `set`, and makes the block empty. A block with a
    /// removed line touches only the removed lines. A block with only new lines touches the old
    /// line before it and the old line after it, when there are such lines.
    fn flush(&mut self, set: &mut BTreeSet<u64>, len: u64) {
        if !self.removes.is_empty() {
            set.extend(self.removes.iter().copied());
        } else if self.adds > 0 {
            if self.start > 1 {
                set.insert(self.start - 1);
            }
            if self.start <= len {
                set.insert(self.start);
            }
        }
        *self = Block::default();
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::form;

    /// The touched lines of the only file of `diff`, where `len` lines are there before the change.
    fn lines_touched(diff: &[u8], len: u64) -> Vec<u64> {
        let files = form::read(diff).ok().unwrap();
        touched(&files[0], len).into_iter().collect()
    }

    #[test]
    fn a_new_line_at_the_start_or_the_end_touches_one_old_line() {
        let start = b"--- a/a\n+++ b/a\n@@ -0,0 +1 @@\n+new\n";
        assert_eq!(lines_touched(start, 3), [1]);
        let end = b"--- a/a\n+++ b/a\n@@ -3,0 +4 @@\n+new\n";
        assert_eq!(lines_touched(end, 3), [3]);
    }

    #[test]
    fn a_new_line_in_the_middle_touches_its_two_neighbours() {
        let middle = b"--- a/a\n+++ b/a\n@@ -4,0 +5 @@\n+new\n";
        assert_eq!(lines_touched(middle, 9), [4, 5]);
    }

    #[test]
    fn a_block_with_a_removed_line_touches_only_the_removed_lines() {
        let diff = b"--- a/a\n+++ b/a\n@@ -2,3 +2,3 @@\n x\n-old\n+new\n y\n";
        assert_eq!(lines_touched(diff, 9), [3]);
    }

    #[test]
    fn a_new_file_touches_no_line() {
        let diff = b"--- /dev/null\n+++ b/a\n@@ -0,0 +1,2 @@\n+x\n+y\n";
        assert!(lines_touched(diff, 0).is_empty());
    }
}
