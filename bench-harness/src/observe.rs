//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! Readers of how busy the machine is.
//!
//! Each reading is a function over text, or over a [`Procfs`] a caller hands in,
//! so a test controls what the machine says and nothing here is read from the
//! machine a test runs on. The kernel's pressure total, the processes `/proc`
//! lists to the driver and their names and parents are read on Linux only; a
//! value that is not read, from a file that is missing, that fails to read or
//! that holds no total, is `None`, and zero is a value.

use std::io;

use serde::{Deserialize, Serialize};

/// The files of `/proc` a reading is made from. A test implements it with the
/// text it wants the machine to give.
pub trait Procfs {
    /// The text of the file at `path`, or the error reading it gave.
    fn read(&self, path: &str) -> io::Result<String>;

    /// The process ids `/proc` lists to this process.
    fn pids(&self) -> io::Result<Vec<u32>>;
}

/// The file the pressure total is read from.
pub const CPU_PRESSURE_FILE: &str = "/proc/pressure/cpu";

/// A process as one reading of `/proc` found it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Proc {
    /// Its id.
    pub pid:  u32,
    /// The id of its parent.
    pub ppid: u32,
    /// The name the kernel keeps, at most fifteen bytes of it.
    pub name: String,
}

/// The `some` total of a pressure file's text, in microseconds, or `None`
/// where the text has no such line or the line has no total.
#[must_use]
pub fn pressure_total(text: &str) -> Option<u64> {
    let line = text
        .lines()
        .find(|l| l.split_whitespace().next() == Some("some"))?;
    line.split_whitespace()
        .find_map(|t| t.strip_prefix("total="))?
        .parse()
        .ok()
}

/// The name and the parent of a process from its `/proc/<pid>/stat` line, read
/// from its last `)`: a name can hold spaces and parentheses.
#[must_use]
pub fn parse_stat(line: &str) -> Option<(String, u32)> {
    let open = line.find('(')?;
    let close = line.rfind(')')?;
    if close < open {
        return None;
    }
    let mut after = line[close + 1 ..].split_whitespace();
    let _state = after.next()?;
    let ppid = after.next()?.parse().ok()?;
    Some((line[open + 1 .. close].to_string(), ppid))
}

/// Whether the name the kernel keeps for a process is the listed name. The
/// kernel keeps fifteen bytes of a name, so a listed name longer than that is
/// compared on its first fifteen bytes.
#[must_use]
pub fn name_matches(listed: &str, kept: &str) -> bool {
    /// The bytes of a name the kernel keeps: sixteen with the terminator.
    const KEPT: usize = 15;
    let listed = listed.as_bytes();
    let wanted = if listed.len() > KEPT { &listed[.. KEPT] } else { listed };
    wanted == kept.as_bytes()
}

/// How many of `table`, among those on `list`, are neither the driver, nor one
/// of its ancestors, nor one of its descendants, the parents being those of the
/// same reading.
#[must_use]
pub fn count_listed(table: &[Proc], list: &[&str], driver: u32) -> u64 {
    let parents: std::collections::BTreeMap<u32, u32> =
        table.iter().map(|p| (p.pid, p.ppid)).collect();
    // The driver's ancestors, by the parents of this reading; a loop of parents
    // ends the walk.
    let mut ancestors = std::collections::BTreeSet::new();
    let mut at = driver;
    while let Some(&up) = parents.get(&at) {
        if !ancestors.insert(up) {
            break;
        }
        at = up;
    }
    // Whether `pid` has the driver among its ancestors.
    let below_driver = |pid: u32| {
        let mut at = pid;
        for _ in 0 ..= table.len() {
            match parents.get(&at) {
                Some(&up) if up == driver => return true,
                Some(&up) => at = up,
                None => return false,
            }
        }
        false
    };
    table
        .iter()
        .filter(|p| p.pid != driver && !ancestors.contains(&p.pid) && !below_driver(p.pid))
        .filter(|p| list.iter().any(|l| name_matches(l, &p.name)))
        .count() as u64
}

/// The pressure total of the machine, `None` where the file is missing, fails
/// to read or holds no total.
#[must_use]
pub fn read_pressure(files: &dyn Procfs) -> Option<u64> {
    files
        .read(CPU_PRESSURE_FILE)
        .ok()
        .and_then(|text| pressure_total(&text))
}

/// Every process `/proc` lists, with its name and parent. A process whose stat
/// cannot be read has gone between the listing and the read and is left out;
/// `None` where `/proc` cannot be listed.
#[must_use]
pub fn read_table(files: &dyn Procfs) -> Option<Vec<Proc>> {
    let pids = files.pids().ok()?;
    Some(
        pids.into_iter()
            .filter_map(|pid| {
                let line = files.read(&format!("/proc/{pid}/stat")).ok()?;
                let (name, ppid) = parse_stat(&line)?;
                Some(Proc {
                    pid,
                    ppid,
                    name,
                })
            })
            .collect(),
    )
}

/// The processes on `list` the machine has, outside the driver's own tree, or
/// `None` where `/proc` cannot be listed.
#[must_use]
pub fn read_processes(files: &dyn Procfs, list: &[&str], driver: u32) -> Option<u64> {
    Some(count_listed(&read_table(files)?, list, driver))
}

/// The mean pressure over a window, in percent: one hundred times the growth of
/// the total, in microseconds, over the window, in seconds. `None` where either
/// total is `None`, where the window is not a positive number of seconds, or
/// where the end total is below the start's.
#[must_use]
pub fn window_pressure(
    start_total: Option<u64>,
    end_total: Option<u64>,
    window_s: f64,
) -> Option<f64> {
    let (start, end) = (start_total?, end_total?);
    if !(window_s > 0.0) || end < start {
        return None;
    }
    Some((end - start) as f64 * 100.0 / (window_s * 1_000_000.0))
}

/// The `/proc` of this machine, which is read on Linux only.
#[cfg(target_os = "linux")]
#[derive(Clone, Copy, Debug, Default)]
pub struct LinuxProcfs;

#[cfg(target_os = "linux")]
impl Procfs for LinuxProcfs {
    fn read(&self, path: &str) -> io::Result<String> {
        std::fs::read_to_string(path)
    }

    fn pids(&self) -> io::Result<Vec<u32>> {
        Ok(std::fs::read_dir("/proc")?
            .filter_map(|e| e.ok()?.file_name().to_str()?.parse().ok())
            .collect())
    }
}

/// One reading of the machine. A value the harness did not read is `None`, and
/// zero is a value.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Reading {
    /// The `some` total of `/proc/pressure/cpu`, in microseconds.
    pub cpu_pressure_total_us: Option<u64>,
    /// The one-minute load average.
    pub load_1m:               Option<f64>,
    /// The processes on the list outside the driver's tree.
    pub processes:             Option<u64>,
}

/// What a cell's timed passes were taken in: a reading before the first timed
/// worker process starts, one after the last returns, and the window between.
/// These are the record's `observed`.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Observed {
    /// The reading taken right before the first timed worker process.
    pub start:               Reading,
    /// The reading taken right after the last timed worker process returned.
    pub end:                 Reading,
    /// The seconds between the two, from a monotonic clock.
    pub window_s:            f64,
    /// The mean pressure over the window, in percent, see [`window_pressure`].
    pub window_cpu_pressure: Option<f64>,
}

/// A reader of the machine: what a cell's readings are taken from, and the one
/// a test replaces.
pub trait Machine {
    /// One reading, counting the processes named in `list`.
    fn reading(&self, list: &[String]) -> Reading;
}

/// A monotonic clock, in seconds from a point of its own.
pub trait Clock {
    /// The seconds now.
    fn seconds(&self) -> f64;
}

/// The window `body` runs in: a reading, `body`, a reading, with the clock
/// stamped right after the first and right before the second, so the window is
/// `body` and nothing else. `body` is where the timed worker processes run.
pub fn observe<T>(
    machine: &dyn Machine,
    clock: &dyn Clock,
    list: &[String],
    body: impl FnOnce() -> T,
) -> (T, Observed) {
    let start = machine.reading(list);
    let from = clock.seconds();
    let out = body();
    let to = clock.seconds();
    let end = machine.reading(list);
    let window_s = to - from;
    let window_cpu_pressure = window_pressure(
        start.cpu_pressure_total_us,
        end.cpu_pressure_total_us,
        window_s,
    );
    (out, Observed {
        start,
        end,
        window_s,
        window_cpu_pressure,
    })
}

/// The machine this process runs on: the pressure and the processes are read on
/// Linux only, the load as `env` reads it.
#[derive(Clone, Copy, Debug, Default)]
pub struct LiveMachine;

impl Machine for LiveMachine {
    fn reading(&self, list: &[String]) -> Reading {
        let list: Vec<&str> = list.iter().map(String::as_str).collect();
        #[cfg(target_os = "linux")]
        let (cpu_pressure_total_us, processes) = (
            read_pressure(&LinuxProcfs),
            read_processes(&LinuxProcfs, &list, std::process::id()),
        );
        #[cfg(not(target_os = "linux"))]
        let (cpu_pressure_total_us, processes) = {
            let _ = &list;
            (None, None)
        };
        Reading {
            cpu_pressure_total_us,
            load_1m: crate::env::load_1m(),
            processes,
        }
    }
}

/// The monotonic clock of this process, from [`std::time::Instant`].
#[derive(Clone, Copy, Debug)]
pub struct MonotonicClock(std::time::Instant);

impl MonotonicClock {
    /// A clock that reads zero now.
    #[must_use]
    pub fn start() -> Self {
        Self(std::time::Instant::now())
    }
}

impl Clock for MonotonicClock {
    fn seconds(&self) -> f64 {
        self.0.elapsed().as_secs_f64()
    }
}

#[cfg(test)]
mod seam_tests {
    use std::cell::RefCell;

    use super::*;

    /// The calls the seam makes, in order: a reading, a stamp of the clock, and
    /// the work the window is made around.
    #[derive(Default)]
    struct Log(RefCell<Vec<String>>);

    impl Log {
        fn push(&self, what: &str) {
            self.0.borrow_mut().push(what.to_string());
        }

        fn calls(&self) -> Vec<String> {
            self.0.borrow().clone()
        }
    }

    /// A machine that gives the readings it is given, one for each call, and says
    /// when it was asked.
    struct Scripted<'a> {
        log:      &'a Log,
        readings: RefCell<Vec<Reading>>,
    }

    impl Machine for Scripted<'_> {
        fn reading(&self, list: &[String]) -> Reading {
            self.log.push(&format!("reading({})", list.join(",")));
            self.readings.borrow_mut().remove(0)
        }
    }

    /// A clock that reads the times it is given, one for each stamp.
    struct Stamps<'a> {
        log:   &'a Log,
        times: RefCell<Vec<f64>>,
    }

    impl Clock for Stamps<'_> {
        fn seconds(&self) -> f64 {
            self.log.push("stamp");
            self.times.borrow_mut().remove(0)
        }
    }

    fn pressure(total: u64) -> Reading {
        Reading {
            cpu_pressure_total_us: Some(total),
            load_1m:               Some(1.0),
            processes:             Some(0),
        }
    }

    /// The start reading comes before the work the timed worker processes are and
    /// the end reading after it, and nothing of the work comes between a reading
    /// and the stamp beside it.
    ///
    /// Mutation that fails it: a reading taken after the work begins or before
    /// it ends, or both taken before it.
    #[test]
    fn the_start_reading_is_taken_before_the_first_timed_worker_and_the_end_after_the_last() {
        let log = Log::default();
        let machine = Scripted {
            log:      &log,
            readings: RefCell::new(vec![pressure(10), pressure(20)]),
        };
        let clock = Stamps {
            log:   &log,
            times: RefCell::new(vec![5.0, 6.0]),
        };
        let list = vec!["cargo".to_string(), "rustc".to_string()];
        let (out, observed) = observe(&machine, &clock, &list, || {
            log.push("worker 1");
            log.push("worker 2");
            7
        });
        assert_eq!(out, 7, "the work's own result comes back");
        assert_eq!(log.calls(), [
            "reading(cargo,rustc)",
            "stamp",
            "worker 1",
            "worker 2",
            "stamp",
            "reading(cargo,rustc)"
        ],);
        assert_eq!(
            observed.start.cpu_pressure_total_us,
            Some(10),
            "the first reading is the start"
        );
        assert_eq!(
            observed.end.cpu_pressure_total_us,
            Some(20),
            "the second is the end"
        );
    }

    /// The window is the clock's difference between its two stamps, and the mean
    /// pressure is worked out over it: 1 second of growth over a 4 second window
    /// is 25 percent.
    ///
    /// Mutation that fails it: the window taken from the wall clock, from the
    /// readings, or the end stamp minus nothing.
    #[test]
    fn window_s_is_the_clock_s_difference() {
        let log = Log::default();
        let machine = Scripted {
            log:      &log,
            readings: RefCell::new(vec![pressure(1_000_000), pressure(2_000_000)]),
        };
        let clock = Stamps {
            log:   &log,
            times: RefCell::new(vec![100.25, 104.25]),
        };
        let (_, observed) = observe(&machine, &clock, &[], || ());
        assert_eq!(observed.window_s, 4.0);
        assert_eq!(observed.window_cpu_pressure, Some(25.0));
        // A clock that did not move gives a zero window and no mean.
        let machine = Scripted {
            log:      &log,
            readings: RefCell::new(vec![pressure(1), pressure(2)]),
        };
        let clock = Stamps {
            log:   &log,
            times: RefCell::new(vec![3.0, 3.0]),
        };
        let (_, observed) = observe(&machine, &clock, &[], || ());
        assert_eq!(
            (observed.window_s, observed.window_cpu_pressure),
            (0.0, None)
        );
    }

    /// A cell on a machine that reads nothing is `unknown` where bounds are
    /// declared, and its row is written: the readings are all `None`, every check
    /// has no value, and the cell's row is projected as it is until what an
    /// `unknown` cell projects is decided.
    ///
    /// Mutation that fails it: an unread machine giving `met` or `unmet`, or a
    /// cell with that verdict withholding its row.
    #[test]
    fn an_unknown_cell_writes_its_row() {
        use crate::quiet::{Execution, Quiet, Verdict};
        struct Blind;
        impl Machine for Blind {
            fn reading(&self, _: &[String]) -> Reading {
                Reading::default()
            }
        }
        let log = Log::default();
        let clock = Stamps {
            log:   &log,
            times: RefCell::new(vec![0.0, 2.0]),
        };
        let (_, observed) = observe(&Blind, &clock, &[], || ());
        assert_eq!(observed.start, Reading::default());
        assert_eq!(observed.window_cpu_pressure, None);
        let quiet = Quiet {
            cpu_pressure_max: Some(10.0),
            processes_max: Some(0),
            ..Quiet::default()
        };
        let execution = Execution::of(&quiet, &observed);
        assert_eq!(execution.verdict, Verdict::Unknown);
        assert!(
            execution.verdict.writes_row(false),
            "an unknown cell writes its row"
        );
        assert_eq!(execution.checks.len(), 3);
        assert!(execution.checks.iter().all(|c| c.value.is_none()));
        // With no bound declared the same blind machine gives `undeclared`.
        let none = Execution::of(&Quiet::default(), &observed);
        assert_eq!(none.verdict, Verdict::Undeclared);
        assert!(none.verdict.writes_row(false));
    }
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeMap;

    use super::*;

    /// A `/proc` the test writes: the files by path, the listing, and the errors
    /// it gives.
    struct Fake {
        files:   BTreeMap<String, io::Result<String>>,
        listing: io::Result<Vec<u32>>,
    }

    impl Fake {
        fn new() -> Self {
            Self {
                files:   BTreeMap::new(),
                listing: Ok(Vec::new()),
            }
        }

        fn with(mut self, path: &str, text: &str) -> Self {
            self.files.insert(path.to_string(), Ok(text.to_string()));
            self
        }

        fn failing(mut self, path: &str, kind: io::ErrorKind) -> Self {
            self.files
                .insert(path.to_string(), Err(io::Error::new(kind, "the test's")));
            self
        }

        fn process(mut self, pid: u32, ppid: u32, name: &str) -> Self {
            let mut pids = self.listing.unwrap_or_default();
            pids.push(pid);
            self.listing = Ok(pids);
            self.with(
                &format!("/proc/{pid}/stat"),
                &format!("{pid} ({name}) S {ppid} {pid} {pid} 0 -1 4194560 100 0 0 0"),
            )
        }
    }

    impl Procfs for Fake {
        fn read(&self, path: &str) -> io::Result<String> {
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
        let plain = "4242 (cargo) S 77 4242 4242 0 -1 4194560";
        assert_eq!(parse_stat(plain), Some(("cargo".to_string(), 77)));
        let spaced = "4242 (a b) S 77 4242 4242 0 -1 4194560";
        assert_eq!(parse_stat(spaced), Some(("a b".to_string(), 77)));
        let tricky = "4242 (a b) 1 (c) S 77 4242 4242 0 -1 4194560";
        assert_eq!(parse_stat(tricky), Some(("a b) 1 (c".to_string(), 77)));
        assert_eq!(parse_stat("4242 (x) R 1 4242"), Some(("x".to_string(), 1)));
        // Not a stat line.
        assert_eq!(parse_stat(""), None);
        assert_eq!(parse_stat("4242 cargo S 77"), None);
        assert_eq!(parse_stat("4242 (cargo)"), None);
        assert_eq!(parse_stat("4242 (cargo) S"), None);
        assert_eq!(parse_stat("4242 (cargo) S notanumber 1"), None);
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
            name_matches(listed, "a-very-long-pro"),
            "the kept fifteen bytes"
        );
        assert!(!name_matches(listed, "a-very-long-prx"), "another fifteen");
        assert!(
            !name_matches(listed, "a-very-long"),
            "fewer than fifteen kept: a different name"
        );
        assert!(name_matches("cargo", "cargo"));
        assert!(
            !name_matches("cargo", "cargo-nextest"),
            "a short name is matched whole"
        );
        assert!(!name_matches("cargo", "carg"));
        // Exactly fifteen bytes is not cut.
        assert!(
            name_matches("fifteen-bytes-xx", "fifteen-bytes-x"),
            "sixteen listed, fifteen kept"
        );
        assert!(name_matches("fifteen-bytes-x", "fifteen-bytes-x"));
        assert!(!name_matches("fifteen-bytes-x", "fifteen-bytes-y"));
        // A name with a multibyte character at the cut is compared by bytes.
        let wide = "aaaaaaaaaaaaaa\u{e5}\u{e5}";
        assert!(!name_matches(
            wide,
            std::str::from_utf8(&wide.as_bytes()[.. 14]).unwrap()
        ));
    }

    fn table(rows: &[(u32, u32, &str)]) -> Vec<Proc> {
        rows.iter()
            .map(|&(pid, ppid, name)| {
                Proc {
                    pid,
                    ppid,
                    name: name.to_string(),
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
            fake = fake.process(p.pid, p.ppid, &p.name);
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
}
