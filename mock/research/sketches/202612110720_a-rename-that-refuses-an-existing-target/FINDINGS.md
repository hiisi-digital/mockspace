# Sketch findings: a rename by `renameat2` with `RENAME_NOREPLACE`, or by a hard link and a removal, refuses an existing target and keeps both texts, where `std::fs::rename` replaces it

**Date:** 2026-12-11
**Outcome:** WORKS
**Unblocks:** the no-replace rename of round `202612110641-j5me`, its Linux call and its fallback

## Hypothesis
`std::fs::rename` replaces an existing target on Linux. `renameat2` with `RENAME_NOREPLACE` refuses one in a single call. A hard link to the new name refuses one too, and a removal after it completes the move. A process stopped between the link and the removal leaves the text under both names and loses none.

## What was tried, in order
`cargo run --offline -- work`, from the sketch directory, under rustc 1.98.0-nightly (57d06900f 2026-05-27), Linux 6.18, a filesystem statfs reports as ext2/ext3. Each case writes `from` ("the text being moved") and, where the target is present, `to` ("the text already there"), then renames. The output is in `out/run.out`:

- `std::fs::rename`, target absent: ok. Target present: ok, and `to` = "the text being moved". The existing text is gone.
- `renameat2 RENAME_NOREPLACE`, target absent: ok. Target present: refused, "entity already exists (os error Some(17))"; `from` and `to` each keep their own text.
- `hard_link then remove_file`, target absent: ok. Target present: refused, the same error, both texts kept.
- `hard_link` alone, with the removal never made: ok; `from` and `to` both hold "the text being moved".

## The result
On Linux with this filesystem:
- `std::fs::rename` writes over an existing file;
- `renameat2` with `RENAME_NOREPLACE` refuses with `EEXIST` and changes nothing;
- a hard link refuses the same way;
- a link not followed by its removal leaves one text under two names.

The `std::fs::rename` case with the target present is the control: it shows the setup can show a replacement.

## What is NOT established
- macOS `renamex_np` with `RENAME_EXCL` and Windows `MoveFileExW` are not run.
- No filesystem without `RENAME_NOREPLACE` (where the call fails with `EINVAL`) is tried, and none without hard links.
- Atomicity under a concurrent writer is not tried.
