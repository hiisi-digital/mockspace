//! What a Linux process stat line gives as a process's name and its parent,
//! and how a reader must cut the line to get them right.
//!
//! The name is the second field of `/proc/<pid>/stat`, in parentheses, and
//! the parent is the fourth. A name may hold spaces and parentheses, so the
//! line is cut at its last `)`. This program sets its own name through
//! `/proc/self/comm` to names that test the cut and the length the kernel
//! keeps, reads the stat line back, and checks the parent each cut gives
//! against the `PPid:` line of `/proc/self/status`, a second source the
//! kernel writes for the same fact. It times nothing.

use std::fs;
use std::process::Command;

/// The name and the parent, cutting the line at its last `)`.
fn by_last(line: &str) -> Option<(String, u32)> {
    let open = line.find('(')?;
    let close = line.rfind(')')?;
    let name = line.get(open + 1 .. close)?.to_string();
    let mut rest = line.get(close + 1 ..)?.split_whitespace();
    let _state = rest.next()?;
    let ppid = rest.next()?.parse().ok()?;
    Some((name, ppid))
}

/// The same, cutting at the first `)`: the reading a naive parser makes.
fn by_first(line: &str) -> Option<(String, u32)> {
    let open = line.find('(')?;
    let close = line.find(')')?;
    let name = line.get(open + 1 .. close)?.to_string();
    let mut rest = line.get(close + 1 ..)?.split_whitespace();
    let _state = rest.next()?;
    let ppid = rest.next()?.parse().ok()?;
    Some((name, ppid))
}

fn status_ppid(pid: &str) -> Option<u32> {
    let text = fs::read_to_string(format!("/proc/{pid}/status")).ok()?;
    text.lines()
        .find_map(|l| l.strip_prefix("PPid:"))
        .and_then(|v| v.trim().parse().ok())
}

fn show(label: &str, written: &str) {
    let _ = fs::write("/proc/self/comm", written);
    let comm = fs::read_to_string("/proc/self/comm").unwrap_or_default();
    let stat = fs::read_to_string("/proc/self/stat").unwrap_or_default();
    let head: String = stat.chars().take(80).collect();
    let ppid = status_ppid("self");
    println!("== {label}");
    println!("written ({} bytes): {written:?}", written.len());
    println!(
        "comm    ({} bytes): {:?}",
        comm.trim_end_matches('\n').len(),
        comm.trim_end_matches('\n')
    );
    println!("stat head: {head:?}");
    println!("status PPid: {ppid:?}");
    let last = by_last(&stat);
    let first = by_first(&stat);
    println!(
        "cut at last  ')': {last:?}, parent agrees with status: {}",
        last.as_ref().map(|l| Some(l.1) == ppid).unwrap_or(false)
    );
    println!(
        "cut at first ')': {first:?}, parent agrees with status: {}",
        first.as_ref().map(|f| Some(f.1) == ppid).unwrap_or(false)
    );
}

fn main() {
    let own = fs::read_to_string("/proc/self/comm").unwrap_or_default();
    println!("own name as started: {:?}", own.trim_end_matches('\n'));
    show("a short name", "cargo");
    show("a name of 24 bytes", "a-name-of-twenty-four-by");
    show("a name with a space and parentheses", "x) 1 (y");

    // A child's stat line names this process as its parent.
    match Command::new("sleep").arg("2").spawn() {
        Ok(mut child) => {
            let pid = child.id();
            std::thread::sleep(std::time::Duration::from_millis(200));
            let stat = fs::read_to_string(format!("/proc/{pid}/stat")).unwrap_or_default();
            println!("== a child");
            println!("this process: {}", std::process::id());
            println!("child stat cut at last ')': {:?}", by_last(&stat));
            let _ = child.kill();
            let _ = child.wait();
        },
        Err(e) => println!("== a child: not spawned: {e}"),
    }
}
