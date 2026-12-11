//! What a Linux machine offers as a reading of how busy it is, and what each
//! reading looks like where it does not exist.
//!
//! Reads, parses and prints:
//! - the pressure file, `some` and `full` lines, with the running total;
//! - the load average, which counts the reader's own runnable work;
//! - the aggregate line of the cpu counters, with the steal field;
//! - the process names visible, matched against compiler and linker names.
//!
//! And reads a file that does not exist, to show which error an absent reading
//! gives. Nothing here is timed.

use std::fs;
use std::io::ErrorKind;

#[derive(Debug, Clone, Copy)]
struct Pressure {
    avg10:    f64,
    avg60:    f64,
    avg300:   f64,
    total_us: u64,
}

fn parse_line(line: &str) -> Option<Pressure> {
    let mut p = Pressure {
        avg10:    f64::NAN,
        avg60:    f64::NAN,
        avg300:   f64::NAN,
        total_us: 0,
    };
    let mut seen = 0;
    for field in line.split_whitespace().skip(1) {
        let (k, v) = field.split_once('=')?;
        match k {
            "avg10" => {
                p.avg10 = v.parse().ok()?;
                seen += 1
            },
            "avg60" => {
                p.avg60 = v.parse().ok()?;
                seen += 1
            },
            "avg300" => {
                p.avg300 = v.parse().ok()?;
                seen += 1
            },
            "total" => {
                p.total_us = v.parse().ok()?;
                seen += 1
            },
            _ => {},
        }
    }
    (seen == 4).then_some(p)
}

/// `Ok(None)` where the file is absent or refuses a read, which is how a
/// platform with no pressure reading answers; `Err` where the text is not the
/// documented shape.
fn pressure(path: &str) -> Result<Option<(Pressure, Option<Pressure>)>, String> {
    let text = match fs::read_to_string(path) {
        Ok(t) => t,
        Err(e) if matches!(e.kind(), ErrorKind::NotFound | ErrorKind::PermissionDenied) => {
            return Ok(None);
        },
        Err(e) => return Err(format!("{path}: {e}")),
    };
    let mut some = None;
    let mut full = None;
    for line in text.lines() {
        if line.starts_with("some ") {
            some = Some(parse_line(line).ok_or_else(|| format!("{path}: bad some line `{line}`"))?);
        } else if line.starts_with("full ") {
            full = Some(parse_line(line).ok_or_else(|| format!("{path}: bad full line `{line}`"))?);
        }
    }
    Ok(some.map(|s| (s, full)))
}

fn main() {
    println!("== pressure ==");
    match pressure("/proc/pressure/cpu") {
        Ok(Some((some, full))) => {
            println!("some: {some:?}");
            println!("full: {full:?}");
            let again = pressure("/proc/pressure/cpu").unwrap().unwrap().0;
            println!(
                "second read, total never goes down: {}",
                again.total_us >= some.total_us
            );
            println!(
                "total delta between the two reads: {} us",
                again.total_us - some.total_us
            );
        },
        Ok(None) => println!("no pressure reading here"),
        Err(e) => println!("pressure text not as documented: {e}"),
    }
    println!(
        "an absent file reads as: {:?}",
        pressure("/proc/pressure/does-not-exist").map(|o| o.is_none())
    );
    println!("an unsupported shape reads as: {:?}", {
        let l = "some avg10=1.00";
        parse_line(l).is_some()
    });

    println!("\n== load average ==");
    let la = fs::read_to_string("/proc/loadavg").unwrap_or_default();
    println!("{}", la.trim());
    let cpus = std::thread::available_parallelism().map_or(0, |n| n.get());
    println!("logical cpus: {cpus}");

    println!("\n== cpu counters ==");
    let stat = fs::read_to_string("/proc/stat").unwrap_or_default();
    if let Some(line) = stat.lines().next() {
        let f: Vec<&str> = line.split_whitespace().collect();
        println!(
            "aggregate line has {} numbers; user nice system idle iowait irq softirq steal: {:?}",
            f.len() - 1,
            &f[1 .. f.len().min(9)]
        );
    }

    println!("\n== processes visible ==");
    let names = [
        "cargo", "rustc", "cc", "cc1", "cc1plus", "clang", "ld", "lld", "ld.lld", "rust-lld",
        "link", "gcc", "g++", "c++",
    ];
    let mut visible = 0usize;
    let mut found: Vec<String> = Vec::new();
    if let Ok(rd) = fs::read_dir("/proc") {
        for e in rd.flatten() {
            let n = e.file_name().to_string_lossy().into_owned();
            if n.bytes().all(|b| b.is_ascii_digit()) {
                if let Ok(c) = fs::read_to_string(e.path().join("comm")) {
                    visible += 1;
                    let c = c.trim().to_string();
                    if names.contains(&c.as_str()) {
                        found.push(c);
                    }
                }
            }
        }
    }
    found.sort();
    println!("processes visible: {visible}");
    println!("compiler or linker names among them: {found:?}");
}
