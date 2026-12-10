//! The readers of `/proc` and of the window, over text and over a `/proc` the
//! test writes. Nothing here reads the machine the test runs on.

use std::collections::BTreeMap;

use super::*;

/// A `/proc` the test writes: the files by path, the listing, and the errors
/// it gives.
struct Fake {
    files:   BTreeMap<String, io::Result<Vec<u8>>>,
    listing: io::Result<Vec<u32>>,
}

impl Fake {
    fn new() -> Self {
        Self {
            files:   BTreeMap::new(),
            listing: Ok(Vec::new()),
        }
    }

    fn with(self, path: &str, text: &str) -> Self {
        self.with_bytes(path, text.as_bytes())
    }

    fn with_bytes(mut self, path: &str, bytes: &[u8]) -> Self {
        self.files.insert(path.to_string(), Ok(bytes.to_vec()));
        self
    }

    fn failing(mut self, path: &str, kind: io::ErrorKind) -> Self {
        self.files
            .insert(path.to_string(), Err(io::Error::new(kind, "the test's")));
        self
    }

    fn process(self, pid: u32, ppid: u32, name: &str) -> Self {
        self.process_named(pid, ppid, name.as_bytes())
    }

    /// A process whose name is these bytes, which need not be text.
    fn process_named(mut self, pid: u32, ppid: u32, name: &[u8]) -> Self {
        let mut pids = self.listing.unwrap_or_default();
        pids.push(pid);
        self.listing = Ok(pids);
        let mut line = format!("{pid} (").into_bytes();
        line.extend_from_slice(name);
        line.extend_from_slice(format!(") S {ppid} {pid} {pid} 0 -1 4194560 100 0 0 0").as_bytes());
        self.with_bytes(&format!("/proc/{pid}/stat"), &line)
    }
}

impl Procfs for Fake {
    fn read(&self, path: &str) -> io::Result<Vec<u8>> {
        match self.files.get(path) {
            Some(Ok(t)) => Ok(t.clone()),
            Some(Err(e)) => Err(io::Error::new(e.kind(), "the test's")),
            None => Err(io::Error::new(io::ErrorKind::NotFound, "no such file")),
        }
    }

    fn pids(&self) -> io::Result<Vec<u32>> {
        match &self.listing {
            Ok(p) => Ok(p.clone()),
            Err(e) => Err(io::Error::new(e.kind(), "the test's")),
        }
    }
}

/// The `some` total, whatever follows it: a `some` and a `full` line, no
/// `full` line, a zero total read as zero, no `total=` and another shape read
/// as absent.
///
/// Mutation that fails it: the `full` line's total read for the `some` one, a
/// zero read as absent, or a text with no total read as zero.
#[test]
fn a_pressure_text_gives_its_some_total() {
    let both = "some avg10=1.20 avg60=0.50 avg300=0.10 total=123456\n\
                full avg10=0.00 avg60=0.00 avg300=0.00 total=999\n";
    assert_eq!(pressure_total(both), Some(123_456));
    // The `full` line may come first, and may be the only one.
    let reversed = "full avg10=0.00 avg60=0.00 avg300=0.00 total=999\n\
                    some avg10=1.20 avg60=0.50 avg300=0.10 total=123456\n";
    assert_eq!(pressure_total(reversed), Some(123_456));
    assert_eq!(
        pressure_total("some avg10=0.00 avg60=0.00 avg300=0.00 total=7"),
        Some(7)
    );
    assert_eq!(
        pressure_total("full avg10=0.00 avg60=0.00 avg300=0.00 total=999\n"),
        None
    );
    // Zero is a value.
    assert_eq!(
        pressure_total("some avg10=0.00 avg60=0.00 avg300=0.00 total=0\n"),
        Some(0)
    );
    // No total, and other shapes.
    assert_eq!(
        pressure_total("some avg10=0.00 avg60=0.00 avg300=0.00\n"),
        None
    );
    assert_eq!(pressure_total(""), None);
    assert_eq!(pressure_total("not a pressure file\n"), None);
    assert_eq!(pressure_total("some total=\n"), None);
    assert_eq!(pressure_total("some total=12x\n"), None);
    assert_eq!(pressure_total("some total=-5\n"), None);
    assert_eq!(pressure_total("somewhere total=5\n"), None);
}

/// The name and the parent from the last `)`, with a name that holds a space,
/// a `)` and a `) 1 (`; cut at the first `)` it would read another name and
/// take a field of the name for the state and the parent.
///
/// Mutation that fails it: the line cut at its first `)`, or the parent read
/// from the field after the first `)`.
#[test]
fn a_stat_line_gives_the_name_and_the_parent_cut_at_the_last_paren() {
    let plain = b"4242 (cargo) S 77 4242 4242 0 -1 4194560";
    assert_eq!(parse_stat(plain), Some((b"cargo".to_vec(), 77)));
    let spaced = b"4242 (a b) S 77 4242 4242 0 -1 4194560";
    assert_eq!(parse_stat(spaced), Some((b"a b".to_vec(), 77)));
    let tricky = b"4242 (a b) 1 (c) S 77 4242 4242 0 -1 4194560";
    assert_eq!(parse_stat(tricky), Some((b"a b) 1 (c".to_vec(), 77)));
    assert_eq!(parse_stat(b"4242 (x) R 1 4242"), Some((b"x".to_vec(), 1)));
    // A name cut inside a multibyte character is not text and is still read.
    let cut = b"4242 (aaaaaaaaaaaaaa\xc3) S 77 4242 4242 0 -1 4194560";
    assert_eq!(parse_stat(cut), Some((b"aaaaaaaaaaaaaa\xc3".to_vec(), 77)));
    // Not a stat line.
    assert_eq!(parse_stat(b""), None);
    assert_eq!(parse_stat(b"4242 cargo S 77"), None);
    assert_eq!(parse_stat(b"4242 (cargo)"), None);
    assert_eq!(parse_stat(b"4242 (cargo) S"), None);
    assert_eq!(parse_stat(b"4242 (cargo) S notanumber 1"), None);
}

/// The kernel keeps fifteen bytes of a name, so a listed name longer than that
/// is matched on its first fifteen, and a name of fifteen or fewer is matched
/// whole.
///
/// Mutation that fails it: the whole listed name compared with the kept one,
/// or a prefix of the kept name accepted for a short listed name.
#[test]
fn a_list_name_longer_than_fifteen_bytes_matches_on_its_first_fifteen() {
    let listed = "a-very-long-process-name";
    assert!(
        name_matches(listed, b"a-very-long-pro"),
        "the kept fifteen bytes"
    );
    assert!(!name_matches(listed, b"a-very-long-prx"), "another fifteen");
    assert!(
        !name_matches(listed, b"a-very-long"),
        "fewer than fifteen kept: a different name"
    );
    assert!(name_matches("cargo", b"cargo"));
    assert!(
        !name_matches("cargo", b"cargo-nextest"),
        "a short name is matched whole"
    );
    assert!(!name_matches("cargo", b"carg"));
    // Exactly fifteen bytes is not cut.
    assert!(
        name_matches("fifteen-bytes-xx", b"fifteen-bytes-x"),
        "sixteen listed, fifteen kept"
    );
    assert!(name_matches("fifteen-bytes-x", b"fifteen-bytes-x"));
    assert!(!name_matches("fifteen-bytes-x", b"fifteen-bytes-y"));
    // A name the kernel cut inside a multibyte character: the kept fifteen bytes
    // end in the first byte of the character, and match on bytes.
    let wide = "aaaaaaaaaaaaaa\u{e5}\u{e5}";
    assert!(name_matches(wide, &wide.as_bytes()[.. 15]), "the cut name");
    assert!(
        !name_matches(wide, &wide.as_bytes()[.. 14]),
        "fourteen bytes is not what the kernel keeps of it"
    );
    assert!(
        !name_matches(wide, &wide.as_bytes()[.. 16]),
        "nor is sixteen"
    );
}

/// A process whose name the kernel cut inside a multibyte character is counted
/// from a read of its stat file, which is not valid text, where the listed name
/// is the whole one.
///
/// Mutation that fails it: the stat file read as text, or the kept name
/// compared as text, so that the process drops out of the table.
#[test]
fn a_name_the_kernel_cut_inside_a_character_is_counted() {
    let wide = "aaaaaaaaaaaaaa\u{e5}\u{e5}";
    let kept = &wide.as_bytes()[.. 15];
    assert!(
        std::str::from_utf8(kept).is_err(),
        "the case is a name that is not text"
    );
    let fake = Fake::new()
        .process_named(5, 1, kept)
        .process_named(6, 1, b"another-name")
        .process(7, 1, "bash");
    assert_eq!(read_processes(&fake, &[wide], 999), Some(1), "5 only");
    assert_eq!(read_processes(&fake, &[wide, "bash"], 999), Some(2));
    assert_eq!(read_processes(&fake, &["aaaaaaaaaaaaaa"], 999), Some(0));
    let table = read_table(&fake).expect("a table");
    assert_eq!(table.len(), 3, "the process is in the table");
    assert_eq!(table[0].name, kept);
}

fn table(rows: &[(u32, u32, &str)]) -> Vec<Proc> {
    rows.iter()
        .map(|&(pid, ppid, name)| {
            Proc {
                pid,
                ppid,
                name: name.as_bytes().to_vec(),
            }
        })
        .collect()
}

/// The count is of the listed processes outside the driver's own tree: the
/// driver is left out though it be on the list, so are its ancestors, the
/// `cargo` that started it among them, and so are its descendants at any
/// depth, the `rustc` a build under it runs; a process on the list that is
/// none of those is counted, and so is the same name under a parent that is
/// not the driver's.
///
/// Mutation that fails it: an ancestor, a descendant or the driver counted, or
/// a process counted that is not on the list.
#[test]
fn the_count_leaves_out_the_driver_its_ancestors_and_its_descendants() {
    let procs = table(&[
        (1, 0, "init"),
        (10, 1, "cargo"),         // the driver's parent: an ancestor
        (20, 10, "cargo"),        // the driver, named as listed
        (30, 20, "rustc"),        // a child of the driver
        (31, 30, "cargo"),        // a grandchild
        (32, 31, "rustc"),        // a great-grandchild
        (50, 1, "cargo"),         // outside the tree
        (51, 50, "rustc"),        // outside, under another cargo
        (60, 1, "bash"),          // not listed
        (70, 1, "cargo-nextest"), // not the listed name
    ]);
    let list = ["cargo", "rustc"];
    assert_eq!(count_listed(&procs, &list, 20), 2, "50 and 51");
    assert_eq!(count_listed(&procs, &["bash"], 20), 1);
    assert_eq!(count_listed(&procs, &["nothing"], 20), 0, "zero is a value");
    assert_eq!(count_listed(&procs, &[], 20), 0);
    // With the driver elsewhere the same table is counted from there: from 50 the
    // tree is 50 and 51, and the listed ones left are 10, 20, 30, 31 and 32.
    assert_eq!(count_listed(&procs, &list, 50), 5);
    // A driver the table does not hold has no tree to leave out.
    assert_eq!(count_listed(&procs, &list, 999), 7);
    // A loop of parents does not hang.
    let looped = table(&[(2, 3, "cargo"), (3, 2, "cargo"), (4, 0, "cargo")]);
    assert_eq!(count_listed(&looped, &list, 4), 2);
    // Through the reader: a fake `/proc`, nothing read from this machine.
    let mut fake = Fake::new();
    for p in &procs {
        fake = fake.process_named(p.pid, p.ppid, &p.name);
    }
    assert_eq!(read_table(&fake), Some(procs.clone()));
    assert_eq!(read_processes(&fake, &list, 20), Some(2));
}

/// A missing file, a file that fails to read and a text with no total each
/// give `None` and no more: the pressure, and the listing of `/proc`; a
/// process that vanishes between the listing and its stat is left out and the
/// others are counted.
///
/// Mutation that fails it: an error read as zero, or one vanished process
/// turning the whole count to `None`.
#[test]
fn a_missing_file_a_failed_read_and_a_text_with_no_total_each_give_null() {
    let some = "some avg10=0.00 avg60=0.00 avg300=0.00 total=42\n";
    assert_eq!(
        read_pressure(&Fake::new().with(CPU_PRESSURE_FILE, some)),
        Some(42)
    );
    assert_eq!(read_pressure(&Fake::new()), None, "a missing file");
    let failed = Fake::new().failing(CPU_PRESSURE_FILE, io::ErrorKind::PermissionDenied);
    assert_eq!(read_pressure(&failed), None, "a file that fails to read");
    let other = Fake::new().failing(CPU_PRESSURE_FILE, io::ErrorKind::InvalidData);
    assert_eq!(read_pressure(&other), None, "another failure");
    let none = Fake::new().with(CPU_PRESSURE_FILE, "some avg10=0.00\n");
    assert_eq!(read_pressure(&none), None, "a text with no total");
    assert_eq!(
        read_pressure(&Fake::new().with(CPU_PRESSURE_FILE, "")),
        None
    );
    let zero = Fake::new().with(CPU_PRESSURE_FILE, "some avg10=0.00 total=0\n");
    assert_eq!(read_pressure(&zero), Some(0), "zero is a value");

    // The listing fails: no count, and no table.
    let mut broken = Fake::new();
    broken.listing = Err(io::Error::new(
        io::ErrorKind::PermissionDenied,
        "the test's",
    ));
    assert_eq!(read_processes(&broken, &["cargo"], 1), None);
    assert_eq!(read_table(&broken), None);
    // Nothing listed is a count of zero, which is a value.
    assert_eq!(read_processes(&Fake::new(), &["cargo"], 1), Some(0));
    // A process whose stat cannot be read, or reads wrong, is left out.
    let fake = Fake::new()
        .process(5, 1, "cargo")
        .process(6, 1, "cargo")
        .process(7, 1, "cargo")
        .failing("/proc/6/stat", io::ErrorKind::NotFound)
        .with("/proc/7/stat", "garbage");
    assert_eq!(read_processes(&fake, &["cargo"], 999), Some(1), "5 only");
}

/// The mean over a window is the growth of the total in percent of the
/// window, and `None` where a total is `None`, where the window is zero, or
/// where the end total is below the start's; an unchanged total is zero.
///
/// Mutation that fails it: the growth taken over milliseconds, the percent
/// left out, an end below the start given a negative number, or a zero window
/// divided by.
#[test]
fn a_window_mean_is_the_growth_of_the_total_in_percent() {
    // 500 000 microseconds of growth over two seconds is a quarter of a second
    // in two: 25 percent.
    assert_eq!(
        window_pressure(Some(1_000_000), Some(1_500_000), 2.0),
        Some(25.0)
    );
    assert_eq!(window_pressure(Some(0), Some(1_000_000), 1.0), Some(100.0));
    assert_eq!(
        window_pressure(Some(10), Some(10), 3.0),
        Some(0.0),
        "no growth is zero"
    );
    assert_eq!(window_pressure(None, Some(5), 1.0), None);
    assert_eq!(window_pressure(Some(5), None, 1.0), None);
    assert_eq!(window_pressure(None, None, 1.0), None);
    assert_eq!(
        window_pressure(Some(1), Some(2), 0.0),
        None,
        "a zero window"
    );
    assert_eq!(
        window_pressure(Some(1), Some(2), -1.0),
        None,
        "not a window"
    );
    assert_eq!(window_pressure(Some(1), Some(2), f64::NAN), None);
    assert_eq!(
        window_pressure(Some(9), Some(8), 1.0),
        None,
        "the end total below the start's"
    );
    let small = window_pressure(Some(0), Some(1), 1.0).expect("a value");
    assert!((small - 0.0001).abs() < 1e-12, "{small}");
}
