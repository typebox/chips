---
lens-of: RQ-dotnet-string-can-hold-code
---
## Lens: why

A `"` that chips reads wrong turns the rest of the file around: text becomes code, and code becomes
text. Then a test gets lost, or a test that nobody runs counts.

## Lens: engineer

This is the difficult part of the day. In `$"{door["front"]}"`, the second `"` does not end the
string. In `$"{time:HH'h'mm}"`, the `'` starts no character, because the format is text. C# also
starts the format at the first `:` of `::`, so `$"{(global::A.B)}"` needs its `(`.

In a raw string, C# wants as many `}` as there are `$`. chips does not count them, because the
compiler does.

Holes can be in holes, thousands deep in a strange file. So keep a list of what is open, and do not
let a function call itself for each hole.

## Lens: business analyst

You do not see any of this. You only see which tests have the tag of a requirement. The list does
not say if a test runs.
