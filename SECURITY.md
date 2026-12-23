# Security

**Don't use this in production.** It is a research project, nobody has audited it, and only the newest commit on `main`
gets fixes.

This library reads volumes that may come from anyone, such as a USB stick found on the street. Reading any bytes gives
an error or an answer, never a panic, a read outside the device or an endless loop, and that is proved. What each
function gives is proved to be what the definition in `fatfs/specs` gives for those bytes, damaged or not.

## Report a bug

Please report security bugs [privately on
GitHub](https://github.com/jiayaoqijia/fatfs-rattle/security/advisories/new), and not in a public issue. Say which
commit you used, and give the image, or how to make it, and the calls that show the bug.

These count as security bugs:

- Undefined behaviour in a program that Rattle has verified, such as a read outside an array.
- A result that breaks a function's contract, such as bytes that `read` gives and the definition doesn't.
- A panic or an endless loop on any image.
- A contract that is proved but says the wrong thing or too little, or a proof that rests on an axiom.
- A definition in `fatfs/specs` that reads a volume differently from Linux, for an image that Linux made.

These are known, so they need no report: the proofs say nothing about time, memory use or timing attacks, and a program
can end because it has no stack or heap left. A whole image is held in memory.

Bugs in the compiler, the proof checker or the standard library belong to
[Rattle](https://github.com/anthropics/rattle).
