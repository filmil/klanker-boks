# Instructions

Read README.md first.
It says what this repository is for and how it is laid out.
`docs/design.md` says how the game works.

`AGENTS.md` is the canonical instruction file.
`CLAUDE.md` and `GEMINI.md` are symlinks to it.
Keep them symlinks.

# This repository is public

* No names of private repositories, no paths of a build machine and no agent names in files, commits or pull request texts.
* Do not commit ROMs, diskettes or code of others.
  Downloads go under `//third_party/<name>`, with a `LICENSE` file that says where they come from and under what terms.

# Rules for the code

* The rules of the game are in C for SDCC; the drawing, the timer, the keyboard and the sound are in HD64180 assembly for sdas.
* Host tools and tests are in Rust.
* Every script is a Bazel target.
* Every source file and build file starts with an SPDX license line.
* Every feature has a test.
* All text that the game shows is Serbian Cyrillic.
  The title is always written КЛАНКЕР БОКС.
* Texts and pictures come from `//gen`; do not edit the C it writes.

# Verification

Run both before a push:

```
bazel build //...
bazel test //...
```

The build runs Clippy, with warnings as errors, and rustfmt on every Rust target.
`bazel run //:buildifier` formats the build files.

# Git rules

* Commit titles follow the conventional commit format.
  `feat:` makes a minor release and `fix:` a patch release.
  `docs:`, `test:`, `ci:` and `chore:` make none.
* After the first commit, all changes go through pull requests against `main`.
* Rebase; do not merge `main` into a branch.

# Writing rules

Write short declarative sentences in plain words.
Start every sentence on its own line in markdown.
Do not use em-dashes or en-dashes.
