# Sketch findings: a plain module declared in a path-included file resolves beside that file

**Date:** 2026-12-11
**Outcome:** WORKS
**Unblocks:** a file compiled into a crate by `#[path]` may declare a plain `mod nested;` and keep the module's source in a file beside the included file, as `inc/nested.rs`. A layout with the source under a directory named for the included file does not resolve and is closed.

## Hypothesis

A file included with `#[path = "inc/holder.rs"] mod holder;` is treated by the compiler as a file whose own module directory is its parent directory, so a plain `mod nested;` inside it looks for `inc/nested.rs` or `inc/nested/mod.rs`, and not for `inc/holder/nested.rs` as an ordinary non-`mod.rs` module file would. Two variants settle it: variant a puts the source at `inc/nested.rs`, variant b puts it at `inc/holder/nested.rs`. Variant a compiling and variant b failing with a missing module file confirms it.

## What was tried, in order

Toolchain: the repository's pin, `nightly-2026-05-28`, resolved because each command runs from inside the repository.

```
$ rustc --version
rustc 1.98.0-nightly (57d06900f 2026-05-27)
```

### Variant a: the module's source beside the included file

Files: `a_beside_the_file/main.rs`, `a_beside_the_file/inc/holder.rs` (`mod nested;` and a function calling `nested::g()`), `a_beside_the_file/inc/nested.rs`.

Command, run from `a_beside_the_file/`:

```
rustc --edition 2024 main.rs -o <scratch>/sketch-a-bin
```

Output, whole: none. Exit status 0.

### Variant b: the module's source under a directory named for the included file

Files: `b_under_a_directory_of_the_file_name/main.rs`, `b_under_a_directory_of_the_file_name/inc/holder.rs` (the same text as in variant a), `b_under_a_directory_of_the_file_name/inc/holder/nested.rs`.

Command, run from `b_under_a_directory_of_the_file_name/`:

```
rustc --edition 2024 main.rs -o <scratch>/sketch-b-bin
```

Output, whole, exit status 1:

```
error[E0583]: file not found for module `nested`
 --> inc/holder.rs:1:1
  |
1 | mod nested;
  | ^^^^^^^^^^^
  |
  = help: to create the module `nested`, create file "inc/nested.rs" or "inc/nested/mod.rs"
  = note: if there is a `mod nested` elsewhere in the crate already, import it with `use crate::...` instead

error: aborting due to 1 previous error

For more information about this error, try `rustc --explain E0583`.
```

## The result

Under the pinned toolchain, with edition 2024, a plain `mod nested;` in a file included by `#[path]` resolves to `nested.rs` or `nested/mod.rs` in the directory that holds the included file. The compiler's own help line says so. The layout of a non-`mod.rs` module file, with the source under a directory named for the file, is not used for a path-included file.

The sketch can fail: variant b is the same program with the source moved, and the compiler refuses it. That is the deliberate break showing the check notices a wrong layout.

## What is NOT established

- Other toolchains and editions were not run.
- A `#[path]` attribute on the nested `mod` itself, a path-included file that is itself named `mod.rs`, and a chain of two path-included files were not tried.
- Nothing here says how a tool that reads the same files without compiling them (an indexer or a formatter) resolves the module; only the compiler was run.
