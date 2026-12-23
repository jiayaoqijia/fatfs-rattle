# Contributing

Issues and pull requests are welcome. For a large change, please open an issue first.

For a security problem, see [SECURITY.md](SECURITY.md) instead.

## Setting up

The build and the proofs need Rattle on x86-64 Linux. The [quickstart](README.md#quickstart) says how to get it. The
tests also need Rust, for the crate that this one is compared with, and, for images of every kind, `mkfs.fat` and sudo
for a loop mount.

## What a change needs

1. `bazel build //...` ends with exit status 0. It checks every proof, and nothing else gives a verdict.
   `bazel run //fatfs:fatfs.dev` is faster, and lists the goals that are still open.
2. `tests/run.sh` passes. It compares the results with those of the Rust crate and with what Linux sees.
3. There are no axioms, no `unproved`, no `proved = False`, and no contract that promises less than before.
4. New behaviour comes with a contract and a test.

Read the contract of each function that you change as a caller would. If it got weaker, say so and why. The
[skill](skills/fatfs-rattle/SKILL.md) in this repository and [Rattle's
own](https://github.com/anthropics/rattle/tree/3237c1496bb7566637d2bacf51c67d8c984d4e56/skills) help if you work with
an AI model.

There is no CI, because checking the proofs needs a large machine. Please say in the pull request which commands you
ran. If you can't run the build, say so, and a maintainer will.

## Code

- Keep the names and the behaviour of the Rust crate where the definition allows, so that a program can move from one
  to the other.
- No dependencies, and no `unsafe`.
- A contract speaks of the device's bytes and of what the definitions in `fatfs/specs` make of them, for any bytes.
- Read a volume as Linux reads it. Where the definition reads one differently, say so in the README.

## Commits and pull requests

- Start a commit's subject with the part that it changes, such as `read: keep the cluster across reads`.
- One change per pull request. A bug fix comes with a test that fails without it.
