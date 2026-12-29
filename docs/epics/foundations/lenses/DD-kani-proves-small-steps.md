---
lens-of: DD-kani-proves-small-steps
---
## Lens: why

Examples show that some inputs work. A proof looks at each input up to a size, also at the ones that
nobody thought of. It costs time, so we use it only where a wrong "yes" does harm.

## Lens: engineer

Kani asks for simple code: small functions, plain loops, and a buffer that the caller gives. Always
plant a mistake and see the proof fail, because a proof can pass for the wrong reason.

## Lens: business analyst

"Proved" always has a limit, and the document says which. It does not mean that the full tool has no
errors. It means that one named step has none, up to the named size.
