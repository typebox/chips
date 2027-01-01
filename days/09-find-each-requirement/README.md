# Day 9: find each requirement

For eight days, you told chips where to look: this requirement, this build, this receipt. For the
house with one door, that is fine.

Now your project has 200 requirements in 30 folders. Ben says: "All are tested." You ask: "All of
which?" Ben has a list that he wrote by hand in spring. In summer, somebody wrote the requirement
for the fire exit. It is not in the list, and nobody saw that.

A wrong line in a list is easy to see. **A line that is not there makes no noise.** Today chips
makes the list itself, and it must not lose a line in silence.

**Your task**

- `chips find <folder>` looks for documents in the folder `docs` of `<folder>`, and in each folder
  below it. It prints one line for each requirement and ends with 0. The line is the id, two spaces,
  the path and a `\n`:

  ```text
  RQ-back-door  docs/epics/garden/requirements/RQ-back-door.md
  RQ-one-door  docs/epics/house/requirements/RQ-one-door.md
  ```

- The lines are in the order of the bytes of the ids. The path starts with `docs/` and has `/`
  between its parts, also on Windows.
- **What is a document?** A file with a name that ends with `.md`, in lowercase. The nearest folder
  above it with the name `requirements`, `decisions` or `lenses` says what it is. Only folders
  between `docs` and the file count.
- **A requirement** has the form of day 4, and you have a reader for it. The name of its file is its
  id and `.md`.
- **A decision** has a file name that starts with `DD-`. chips does not open it, and it is not in
  the list.
- **A lens** needs a requirement or a decision with the same file name, in any folder. chips does
  not open it, and it is not in the list.
- **Two documents with one id** are an error, and chips names all of them. The id is the file name
  without `.md`. A decision counts too.
- **A wrong name** is an error. A requirement has another file name than its id and `.md`, or the
  name of a decision does not start with `DD-`. So a `README.md` in one of the three folders is a
  wrong file too.
- **A wrong place** is an error. The file is in none of the three folders, but its name starts with
  `RQ-` or `DD-` and ends with `.md`. Each other file means nothing to chips.
- chips does not look at a file or a folder below `docs` with a name that starts with a dot.
- chips compares names byte by byte. So `Docs` is not `docs`, also on Windows, where the computer
  opens both.
- **When something is wrong, there is no list.** chips ends with 3 and standard output stays empty.
  For each wrong file, standard error has a line that starts with its path, a colon and a space, and
  then a reason. When the reader of day 4 gives a line number, the line starts with `<path>:<line>:`
  and a space. chips looks at all files before it stops, so you see each wrong one.
- **Nothing found is not a yes.** chips ends with 3 when it cannot read `<folder>`, or when `docs`
  is not a folder in it. It also ends with 3 when there is no requirement. When no file is wrong,
  the message then starts with `<folder>` as typed, a colon and a space. An empty name is not a
  folder.
- chips refuses a link below `docs`. It also refuses a name with a control character, with bytes
  that are not UTF-8, or with a dot or a space at the end. [Find Follows No
  Link](../../docs/epics/find-requirements/requirements/RQ-find-follows-no-link.md) and [Find
  Refuses Unclear
  Names](../../docs/epics/find-requirements/requirements/RQ-find-refuses-unclear-names.md) say how.
- With no name, or with more than one, chips ends with 2 and standard error shows
  `chips find <folder>`. `chips find --help` shows the same on standard output and ends with 0.

**An easy way to lose a line?**

Somebody makes a spelling mistake in the header of `RQ-fire-exit.md`. A tool that asks "does this
file look like a requirement?" now says no, and goes on. What does your program say?

**Your first plugin with its own crate**

If you write in Rust, this day is a crate of its own. [The
architecture](../../docs/architecture.md#the-crates) says what it may depend on.

**Check it with tools that know nothing about chips**

[Check your program by hand](../README.md#check-your-program-by-hand) says how to start `chips`. On
Windows, use Git Bash. Run these commands in the folder of your copy of this repository:

```sh
mkdir -p target
chips find . > target/list.txt

find docs -path '*/requirements/*.md' | sed 's#.*/\(.*\)\.md#\1  &#' | LC_ALL=C sort > target/files.txt
diff target/list.txt target/files.txt && echo "the same list"
```

The second list comes from the names of the files only. So it is right for this repository, but it
does not see an error in a file.

The cases for links and unclear names run only on Linux. Some things have no case: a folder that
chips cannot read, and the order of the messages. So check them yourself.

## New today: chips looks at chips

Until today, a person counted the documents of this repository. From now on, chips does it. Open a
requirement in `docs` and change one letter of the id in its header. Run `chips find .` again, and
read the message. Then change the letter back.

Ask it about your own project too. Make the folders `docs/requirements` and `docs/lenses`, and write
your first promise.

**The idea behind it:** [walk of a tree](../../docs/concepts/tree-walk.md)

**Requirements of this day**

- [A Document Has Its Id as Its
  Name](../../docs/epics/find-requirements/requirements/RQ-document-has-its-id-as-its-name.md)
- [Find Follows No Link](../../docs/epics/find-requirements/requirements/RQ-find-follows-no-link.md)
- [Find Gives the Same List on Each
  Computer](../../docs/epics/find-requirements/requirements/RQ-find-gives-the-same-list-on-each-computer.md)
- [The Place Says What a Document
  Is](../../docs/epics/find-requirements/requirements/RQ-find-knows-a-document-by-its-place.md)
- [Find Lists Each Requirement One
  Time](../../docs/epics/find-requirements/requirements/RQ-find-lists-each-requirement-one-time.md)
- [Find Looks Only Below
  Docs](../../docs/epics/find-requirements/requirements/RQ-find-looks-only-below-docs.md)
- [Find Names Each Wrong
  File](../../docs/epics/find-requirements/requirements/RQ-find-names-each-wrong-file.md)
- [Find Refuses Unclear
  Names](../../docs/epics/find-requirements/requirements/RQ-find-refuses-unclear-names.md)
- [Find Takes One
  Folder](../../docs/epics/find-requirements/requirements/RQ-find-takes-one-folder.md)
- [A Lens Needs Its
  Document](../../docs/epics/find-requirements/requirements/RQ-lens-needs-its-document.md)
- [No Requirement Is No
  Answer](../../docs/epics/find-requirements/requirements/RQ-no-requirement-is-no-answer.md)
- [Two Documents Never Share an
  Id](../../docs/epics/find-requirements/requirements/RQ-two-documents-never-share-an-id.md)

**Decisions of this day**

- [The Name Ties a Lens](../../docs/epics/find-requirements/decisions/DD-name-ties-a-lens.md)
- [The Place Says the Kind](../../docs/epics/find-requirements/decisions/DD-place-says-the-kind.md)
