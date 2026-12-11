//! What the processor pressure total says over one second, and which pressure
//! file a process can read: the kernel's own and its control group's.
//!
//! Part 1 finds the two files: `/proc/pressure/cpu`, and `cpu.pressure` of the
//! process's own control group under `/sys/fs/cgroup`, as `/proc/self/cgroup`
//! names it.
//!
//! Part 2 reads the `some` total of each file eleven times, one second apart,
//! and prints the ten differences, so a reader sees whether a one-second mean
//! taken from two totals is a value or a run of zeros, and what the smallest
//! step the total moved by was.
//!
//! Part 3 reads the load average beside the processors this process may use,
//! and reads a malformed pressure text, which must read as absent and never as
//! zero.
//!
//! Nothing here is timed: the process sleeps between reads and every number
//! printed is one the kernel wrote.

use std::path::PathBuf;

/// The `some` line's running total in microseconds, or `None` where the text
/// has no such line in the shape the kernel writes.
fn some_total(text: &str) -> Option<u64> {
    let line = text.lines().find(|l| l.starts_with("some "))?;
    let field = line.split_whitespace().find(|f| f.starts_with("total="))?;
    field.strip_prefix("total=")?.parse().ok()
}

/// The control group's own pressure file, where the unified hierarchy names one.
fn cgroup_pressure_path() -> Option<PathBuf> {
    let text = std::fs::read_to_string("/proc/self/cgroup").ok()?;
    let rel = text.lines().find_map(|l| l.strip_prefix("0::"))?;
    let rel = rel.trim().trim_start_matches('/');
    let path = if rel.is_empty() {
        PathBuf::from("/sys/fs/cgroup/cpu.pressure")
    } else {
        PathBuf::from("/sys/fs/cgroup")
            .join(rel)
            .join("cpu.pressure")
    };
    Some(path)
}

fn read_total(path: &PathBuf) -> Option<u64> {
    some_total(&std::fs::read_to_string(path).ok()?)
}

fn main() {
    println!("== part 1: the pressure files ==");
    let system = PathBuf::from("/proc/pressure/cpu");
    let cgroup = cgroup_pressure_path();
    println!(
        "/proc/self/cgroup unified line: {:?}",
        std::fs::read_to_string("/proc/self/cgroup")
            .ok()
            .and_then(|t| t.lines().find(|l| l.starts_with("0::")).map(str::to_string))
    );
    println!(
        "system file {} readable: {}",
        system.display(),
        read_total(&system).is_some()
    );
    match &cgroup {
        Some(p) => {
            println!(
                "group file  {} readable: {}",
                p.display(),
                read_total(p).is_some()
            )
        },
        None => println!("group file: no unified hierarchy line"),
    }

    println!("\n== part 2: the some total, eleven reads one second apart ==");
    let mut files: Vec<(&str, PathBuf)> = vec![("system", system.clone())];
    if let Some(p) = cgroup.clone() {
        files.push(("group", p));
    }
    let mut series: Vec<Vec<Option<u64>>> = vec![Vec::new(); files.len()];
    for i in 0 .. 11 {
        for (k, (_, p)) in files.iter().enumerate() {
            series[k].push(read_total(p));
        }
        if i < 10 {
            std::thread::sleep(std::time::Duration::from_secs(1));
        }
    }
    for (k, (name, _)) in files.iter().enumerate() {
        let vals: Vec<u64> = series[k].iter().flatten().copied().collect();
        if vals.len() < 2 {
            println!("{name}: fewer than two totals read");
            continue;
        }
        let deltas: Vec<u64> = vals.windows(2).map(|w| w[1].saturating_sub(w[0])).collect();
        let fell = vals.windows(2).any(|w| w[1] < w[0]);
        let pct: Vec<String> = deltas
            .iter()
            .map(|d| format!("{:.2}", *d as f64 / 10_000.0))
            .collect();
        let zeros = deltas.iter().filter(|d| **d == 0).count();
        let smallest = deltas.iter().copied().filter(|d| *d > 0).min();
        println!("{name}: deltas us {deltas:?}");
        println!("{name}: one-second means in percent {pct:?}");
        println!(
            "{name}: zero deltas {zeros} of {}, smallest non-zero {smallest:?}, ever fell: {fell}",
            deltas.len()
        );
    }

    println!("\n== part 3: the load average, the processors, a malformed text ==");
    println!(
        "/proc/loadavg: {:?}",
        std::fs::read_to_string("/proc/loadavg")
            .ok()
            .map(|s| s.trim().to_string())
    );
    println!(
        "processors this process may use: {:?}",
        std::thread::available_parallelism().ok()
    );
    let malformed = "some 12.0 3.0 1.0 9\nfull avg10=0.00\n";
    println!(
        "a malformed pressure text reads as: {:?}",
        some_total(malformed)
    );
    let well_formed = "some avg10=1.00 avg60=2.00 avg300=3.00 total=0\n";
    println!(
        "a well-formed text with a zero total reads as: {:?}",
        some_total(well_formed)
    );
}
