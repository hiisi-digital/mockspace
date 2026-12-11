//! Where a process finds its own control group's `cpu.pressure`.
//!
//! The unified hierarchy is not always mounted at `/sys/fs/cgroup`: on a host
//! that mounts the older per-controller hierarchies beside it, it sits under a
//! directory of its own. This sketch reads the mount points of every `cgroup2`
//! file system from `/proc/self/mountinfo`, the process's group from the
//! `0::` line of `/proc/self/cgroup`, and tries `cpu.pressure` at the group's
//! path under each mount, and at each mount's root.
//!
//! It also parses fixture texts of both files, so the rule is shown to pick the
//! right path where this machine has no such file.
//!
//! Nothing here is timed.

use std::path::PathBuf;

/// The mount point of every `cgroup2` file system in a mountinfo text. The
/// fifth field is the mount point; the file system type follows the ` - `
/// separator.
fn cgroup2_mounts(mountinfo: &str) -> Vec<PathBuf> {
    mountinfo
        .lines()
        .filter_map(|l| {
            let (left, right) = l.split_once(" - ")?;
            let fstype = right.split_whitespace().next()?;
            if fstype != "cgroup2" {
                return None;
            }
            Some(PathBuf::from(left.split_whitespace().nth(4)?))
        })
        .collect()
}

/// The group path of the unified hierarchy in a `/proc/self/cgroup` text.
fn unified_group(cgroup: &str) -> Option<String> {
    cgroup
        .lines()
        .find_map(|l| l.strip_prefix("0::"))
        .map(|p| p.trim().trim_start_matches('/').to_string())
}

/// Every candidate path of the group's pressure file, in the order tried.
fn candidates(mountinfo: &str, cgroup: &str) -> Vec<PathBuf> {
    let Some(group) = unified_group(cgroup) else {
        return Vec::new();
    };
    cgroup2_mounts(mountinfo)
        .into_iter()
        .map(|m| {
            if group.is_empty() {
                m.join("cpu.pressure")
            } else {
                m.join(&group).join("cpu.pressure")
            }
        })
        .collect()
}

fn main() {
    println!("== this machine ==");
    let mountinfo = std::fs::read_to_string("/proc/self/mountinfo").unwrap_or_default();
    let cgroup = std::fs::read_to_string("/proc/self/cgroup").unwrap_or_default();
    for l in mountinfo.lines().filter(|l| l.contains(" - cgroup")) {
        let (left, right) = l.split_once(" - ").unwrap_or((l, ""));
        let mount = left.split_whitespace().nth(4).unwrap_or("?");
        let fstype = right.split_whitespace().next().unwrap_or("?");
        println!("mount {mount} type {fstype}");
    }
    // Only the unified line and a count of the others: a group path of an older
    // hierarchy can name the machine's own services, which a record never holds.
    println!(
        "cgroup lines: {} of older hierarchies, unified line {:?}",
        cgroup.lines().filter(|l| !l.starts_with("0::")).count(),
        cgroup.lines().find(|l| l.starts_with("0::"))
    );
    println!("unified group: {:?}", unified_group(&cgroup));
    let c = candidates(&mountinfo, &cgroup);
    if c.is_empty() {
        println!("no candidate path");
    }
    for p in &c {
        let read = std::fs::read_to_string(p);
        println!("candidate {} readable: {}", p.display(), read.is_ok());
        if let Err(e) = read {
            println!("  error: {e}");
        }
    }

    println!("\n== the group file beside the kernel's, three reads one second apart ==");
    let some_line = |p: &std::path::Path| {
        std::fs::read_to_string(p).ok().and_then(|t| {
            t.lines()
                .find(|l| l.starts_with("some "))
                .map(str::to_string)
        })
    };
    let system = PathBuf::from("/proc/pressure/cpu");
    for i in 0 .. 3 {
        println!("system: {:?}", some_line(&system));
        for p in &c {
            println!("group : {:?}", some_line(p));
        }
        if i < 2 {
            std::thread::sleep(std::time::Duration::from_secs(1));
        }
    }

    println!("\n== fixtures ==");
    let systemd_unified = "30 23 0:26 / /sys/fs/cgroup rw,nosuid,nodev,noexec,relatime shared:4 - cgroup2 cgroup2 rw,nsdelegate\n";
    let hybrid = "31 23 0:27 / /sys/fs/cgroup/unified rw,nosuid shared:5 - cgroup2 cgroup2 rw,nsdelegate\n\
                  32 23 0:28 / /sys/fs/cgroup/cpu,cpuacct rw,nosuid shared:6 - cgroup cgroup rw,cpu,cpuacct\n";
    let v1_only = "32 23 0:28 / /sys/fs/cgroup/cpu,cpuacct rw,nosuid shared:6 - cgroup cgroup rw,cpu,cpuacct\n";
    let scope = "0::/user.slice/user-1000.slice/session-2.scope\n";
    let root = "0::/\n12:cpu,cpuacct:/\n";
    println!(
        "unified host, scope group : {:?}",
        candidates(systemd_unified, scope)
    );
    println!(
        "hybrid host, scope group  : {:?}",
        candidates(hybrid, scope)
    );
    println!("hybrid host, root group   : {:?}", candidates(hybrid, root));
    println!(
        "v1 only, scope group      : {:?}",
        candidates(v1_only, scope)
    );
    println!(
        "no 0:: line               : {:?}",
        candidates(systemd_unified, "12:cpu,cpuacct:/\n")
    );
}
