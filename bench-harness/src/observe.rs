//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! Readers of how busy the machine is.
//!
//! Each reading is a function over text or bytes, or over a [`Procfs`] a caller
//! hands in, so a test controls what the machine says. Two items read the
//! machine this process runs on, `LinuxProcfs` and [`LiveMachine`], and no
//! unit test calls them. The kernel's pressure total, the processes `/proc`
//! lists to the driver and their names and parents are read on Linux only; a
//! value that is not read, from a file that is missing, that fails to read or
//! that holds no total, is `None`, and zero is a value.

use std::io;

use serde::{Deserialize, Serialize};

/// The files of `/proc` a reading is made from. A test implements it with the
/// text it wants the machine to give.
pub trait Procfs {
    /// The bytes of the file at `path`, or the error reading it gave. A file is
    /// read as bytes: the kernel cuts a process name at fifteen bytes, which can
    /// be inside a multibyte character, and the cut is not text.
    fn read(&self, path: &str) -> io::Result<Vec<u8>>;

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
    /// The name the kernel keeps, at most fifteen bytes of it, which are not
    /// always text: the cut can fall inside a multibyte character.
    pub name: Vec<u8>,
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
pub fn parse_stat(line: &[u8]) -> Option<(Vec<u8>, u32)> {
    let open = line.iter().position(|&b| b == b'(')?;
    let close = line.iter().rposition(|&b| b == b')')?;
    if close < open {
        return None;
    }
    // What follows the name is text: a state and numbers.
    let after = std::str::from_utf8(&line[close + 1 ..]).ok()?;
    let mut after = after.split_whitespace();
    let _state = after.next()?;
    let ppid = after.next()?.parse().ok()?;
    Some((line[open + 1 .. close].to_vec(), ppid))
}

/// Whether the name the kernel keeps for a process is the listed name. The
/// kernel keeps fifteen bytes of a name, so a listed name longer than that is
/// compared on its first fifteen bytes, whether or not the cut falls inside a
/// multibyte character.
#[must_use]
pub fn name_matches(listed: &str, kept: &[u8]) -> bool {
    /// The bytes of a name the kernel keeps: sixteen with the terminator.
    const KEPT: usize = 15;
    let listed = listed.as_bytes();
    let wanted = if listed.len() > KEPT { &listed[.. KEPT] } else { listed };
    wanted == kept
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
pub fn read_pressure(files: &impl Procfs) -> Option<u64> {
    files
        .read(CPU_PRESSURE_FILE)
        .ok()
        .and_then(|bytes| pressure_total(&String::from_utf8_lossy(&bytes)))
}

/// Every process `/proc` lists, with its name and parent. A process whose stat
/// cannot be read has gone between the listing and the read and is left out;
/// `None` where `/proc` cannot be listed.
#[must_use]
pub fn read_table(files: &impl Procfs) -> Option<Vec<Proc>> {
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
pub fn read_processes(files: &impl Procfs, list: &[&str], driver: u32) -> Option<u64> {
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
    if window_s.is_nan() || window_s <= 0.0 || end < start {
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
    fn read(&self, path: &str) -> io::Result<Vec<u8>> {
        std::fs::read(path)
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
/// a test replaces. The three values of a [`Reading`] are read apart, so the
/// pressure total can be read beside a stamp of the clock and the slower scan
/// of the processes outside the window.
pub trait Machine {
    /// The `some` total of the cpu pressure, in microseconds.
    fn cpu_pressure_total_us(&self) -> Option<u64>;

    /// The one-minute load average.
    fn load_1m(&self) -> Option<f64>;

    /// The processes named in `list` outside the driver's tree.
    fn processes(&self, list: &[String]) -> Option<u64>;
}

/// A monotonic clock, in seconds from a point of its own.
pub trait Clock {
    /// The seconds now.
    fn seconds(&self) -> f64;
}

/// The window `body` runs in: a reading, `body`, a reading, with the clock
/// stamped right after the first reading's pressure total and right before the
/// second's, so the window is `body` and nothing else, and the growth of the
/// pressure total is the growth over that window. `body` is where the timed
/// worker processes run. The slower reads, the load and the scan of the
/// processes, are taken outside the two pressure reads and stamps.
pub fn observe<T>(
    machine: &impl Machine,
    clock: &impl Clock,
    list: &[String],
    body: impl FnOnce() -> T,
) -> (T, Observed) {
    let start_processes = machine.processes(list);
    let start_load = machine.load_1m();
    let start_pressure = machine.cpu_pressure_total_us();
    let from = clock.seconds();
    let out = body();
    let to = clock.seconds();
    let end_pressure = machine.cpu_pressure_total_us();
    let end_load = machine.load_1m();
    let end_processes = machine.processes(list);
    let start = Reading {
        cpu_pressure_total_us: start_pressure,
        load_1m:               start_load,
        processes:             start_processes,
    };
    let end = Reading {
        cpu_pressure_total_us: end_pressure,
        load_1m:               end_load,
        processes:             end_processes,
    };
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
    fn cpu_pressure_total_us(&self) -> Option<u64> {
        #[cfg(target_os = "linux")]
        return read_pressure(&LinuxProcfs);
        #[cfg(not(target_os = "linux"))]
        None
    }

    fn load_1m(&self) -> Option<f64> {
        crate::env::load_1m()
    }

    fn processes(&self, list: &[String]) -> Option<u64> {
        #[cfg(target_os = "linux")]
        {
            let list: Vec<&str> = list.iter().map(String::as_str).collect();
            read_processes(&LinuxProcfs, &list, std::process::id())
        }
        #[cfg(not(target_os = "linux"))]
        {
            let _ = list;
            None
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

    /// The calls the seam makes, in order: the reads of the machine, the stamps
    /// of the clock, and the work the window is made around.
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

    /// A machine that gives the pressure totals it is given, one for each read,
    /// a load of one and no process on the list, and says when it was asked.
    struct Scripted<'a> {
        log:       &'a Log,
        pressures: RefCell<Vec<u64>>,
    }

    impl Machine for Scripted<'_> {
        fn cpu_pressure_total_us(&self) -> Option<u64> {
            self.log.push("pressure");
            Some(self.pressures.borrow_mut().remove(0))
        }

        fn load_1m(&self) -> Option<f64> {
            self.log.push("load");
            Some(1.0)
        }

        fn processes(&self, list: &[String]) -> Option<u64> {
            self.log.push(&format!("processes({})", list.join(",")));
            Some(0)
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

    /// The start reading comes before the work the timed worker processes are and
    /// the end reading after it, and the pressure total is read right beside the
    /// stamp of the clock, the slower reads of the load and of the processes
    /// outside the two.
    ///
    /// Mutation that fails it: a reading taken after the work begins or before
    /// it ends, both taken before it, or a pressure read with another read
    /// between it and its stamp.
    #[test]
    fn the_start_reading_is_taken_before_the_first_timed_worker_and_the_end_after_the_last() {
        let log = Log::default();
        let machine = Scripted {
            log:       &log,
            pressures: RefCell::new(vec![10, 20]),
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
            "processes(cargo,rustc)",
            "load",
            "pressure",
            "stamp",
            "worker 1",
            "worker 2",
            "stamp",
            "pressure",
            "load",
            "processes(cargo,rustc)"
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
            log:       &log,
            pressures: RefCell::new(vec![1_000_000, 2_000_000]),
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
            log:       &log,
            pressures: RefCell::new(vec![1, 2]),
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

    /// A machine and a clock that share one time, over which the pressure total
    /// grows at a constant rate of a whole second a second, and in which a scan
    /// of the processes takes ten seconds.
    struct Shared {
        now: std::cell::Cell<f64>,
    }

    impl Machine for Shared {
        fn cpu_pressure_total_us(&self) -> Option<u64> {
            Some((self.now.get() * 1_000_000.0) as u64)
        }

        fn load_1m(&self) -> Option<f64> {
            None
        }

        fn processes(&self, _: &[String]) -> Option<u64> {
            self.now.set(self.now.get() + 10.0);
            Some(0)
        }
    }

    impl Clock for Shared {
        fn seconds(&self) -> f64 {
            self.now.get()
        }
    }

    /// The mean pressure divides the growth of the total over the window, so the
    /// total is read where the window starts and where it ends and the slow scan
    /// of the processes is outside both: with a total growing as fast as time
    /// does, the mean is one hundred percent whatever the scan takes.
    ///
    /// Mutation that fails it: the pressure read before the scan of the start
    /// reading or after the scan of the end reading, so that the growth spans
    /// the scans and the window does not.
    #[test]
    fn the_window_is_what_the_pressure_mean_divides() {
        let shared = Shared {
            now: std::cell::Cell::new(100.0),
        };
        let (_, observed) = observe(&shared, &shared, &[], || {
            shared.now.set(shared.now.get() + 4.0);
        });
        assert_eq!(observed.window_s, 4.0, "the work alone");
        assert_eq!(
            observed.window_cpu_pressure,
            Some(100.0),
            "the growth of the total over the window and nothing before or after it"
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
            fn cpu_pressure_total_us(&self) -> Option<u64> {
                None
            }

            fn load_1m(&self) -> Option<f64> {
                None
            }

            fn processes(&self, _: &[String]) -> Option<u64> {
                None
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
        assert_eq!(execution.verdict(), Verdict::Unknown);
        assert!(
            execution.verdict().writes_row(false),
            "an unknown cell writes its row"
        );
        assert_eq!(execution.checks().len(), 3);
        assert!(execution.checks().iter().all(|c| !c.has_value()));
        // With no bound declared the same blind machine gives `undeclared`.
        let none = Execution::of(&Quiet::default(), &observed);
        assert_eq!(none.verdict(), Verdict::Undeclared);
        assert!(none.verdict().writes_row(false));
    }
}

#[cfg(test)]
mod tests;
