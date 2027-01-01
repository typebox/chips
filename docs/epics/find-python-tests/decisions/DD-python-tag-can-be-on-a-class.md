---
id: DD-python-tag-can-be-on-a-class
title: The Python Tag Can Be on a Class
---
In Rust and in C#, chips refuses a tag on a group of tests. In Python, a tag can be on a class.

**Why:** pytest gives a marker on a class to each test in it. A person who knows pytest writes this,
and expects that it works. And a class is in one place in one file, so a reader sees the tag and its
tests together.

**The price:** A new test in the class counts for the requirement, and nobody has to think about it.
So chips does not take a marker for a full file, where the tag can be a thousand lines away.
