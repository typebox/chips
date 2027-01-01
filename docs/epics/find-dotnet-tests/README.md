# Find the .NET Tests

A test in C# can show a requirement too. Its tag is an attribute above the test, and its id can be
in a constant. chips reads the code, and takes no tag from a comment or a string. But it also takes
a tag after `#if false`, which C# does not read.
