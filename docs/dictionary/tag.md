---
term: tag
day: 11
---
A mark on a test that names the requirement that the test shows. In a file of Gherkin it is a word
with `@` before it, such as `@RQ-one-door`. In Rust it is the attribute
`#[requirement("RQ-one-door")]`, and in C# the attribute `[Requirement("RQ-one-door")]`. In Python
it is the marker `@pytest.mark.requirement("RQ-one-door")`.

**Do not use:** label, annotation
