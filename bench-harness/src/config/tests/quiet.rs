//! The reading of `[quiet]` at the root and at a bench: its defaults, its
//! refusals and the merge of its levels.

use super::*;

/// A manifest that declares no `[quiet]` declares no bound, and its list of
/// names is the default one.
///
/// Mutation that fails it: a bound or a different list shipped as the default.
#[test]
fn no_bound_is_declared_by_default() {
    let m = manifest(BASE);
    let c = m.for_size("b", 0, Path::new("/root")).unwrap();
    assert_eq!(
        (c.quiet.cpu_pressure_max, c.quiet.processes_max),
        (None, None)
    );
    assert_eq!(c.quiet.processes, ["cargo", "rustc"]);
    assert_eq!(BenchConfig::default().quiet, Quiet::default());
}

/// An unknown key of `[quiet]` is refused at the root and at a bench, naming
/// the key, as every other section of the file refuses one.
///
/// Mutation that fails it: `deny_unknown_fields` taken off the table, which
/// would read a typo as no bound.
#[test]
fn an_unknown_quiet_key_is_refused() {
    let flat = |root: &str, bench: &str| {
        format!(
            "[quiet]\n{root}\n[bench.b]\ntitle = \"B\"\nworkload = \"default\"\n\
             variants = [\"a\"]\nsizes = [64]\n[bench.b.quiet]\n{bench}\n"
        )
    };
    for (what, text) in [
        ("the root", flat("cpu_pressure_maximum = 5.0", "")),
        ("a bench", flat("", "processes_mx = 1")),
    ] {
        let err = toml::from_str::<BenchManifest>(&text)
            .expect_err(&format!("{what}: an unknown key must be refused"))
            .to_string();
        assert!(err.contains("unknown field"), "{what}: {err}");
    }
    toml::from_str::<BenchManifest>(&flat("cpu_pressure_max = 5.0", "processes_max = 1"))
        .expect("the known keys load");
}

/// A negative or non-finite bound is refused when the configuration is read,
/// at the root and at a bench; zero is a bound, and an integer is a number of
/// percent.
///
/// Mutation that fails it: the check removed, `<=` for `<` refusing zero, or
/// only the root checked.
#[test]
fn a_negative_or_non_finite_bound_is_refused() {
    let at = |level: &str, line: &str| {
        let (root, bench) = if level == "root" { (line, "") } else { ("", line) };
        format!(
            "[quiet]\n{root}\n[bench.b]\ntitle = \"B\"\nworkload = \"default\"\n\
             variants = [\"a\"]\nsizes = [64]\n[bench.b.quiet]\n{bench}\n"
        )
    };
    for level in ["root", "bench"] {
        for bad in [
            "cpu_pressure_max = -0.5",
            "cpu_pressure_max = -1",
            "cpu_pressure_max = inf",
            "cpu_pressure_max = -inf",
            "cpu_pressure_max = nan",
            "processes_max = -1",
            "processes_max = 1.5",
        ] {
            assert!(
                toml::from_str::<BenchManifest>(&at(level, bad)).is_err(),
                "{level}: `{bad}` must be refused"
            );
        }
        for good in ["cpu_pressure_max = 0.0", "cpu_pressure_max = 10", "processes_max = 0"] {
            toml::from_str::<BenchManifest>(&at(level, good))
                .unwrap_or_else(|e| panic!("{level}: `{good}` loads: {e}"));
        }
    }
}

/// The levels merge key by key: a bench naming only `processes_max` keeps the
/// root's `cpu_pressure_max`; a bench naming `processes` replaces the list
/// whole; a bench naming no `processes` keeps the root's list; and the default
/// list holds only where no level names one.
///
/// Mutation that fails it: a level that resets the keys it leaves out, a list
/// merged and not replaced, or the default put in before the merge.
#[test]
fn the_levels_merge_key_by_key() {
    let cell = |root: &str, bench: &str| {
        let text = format!(
            "[quiet]\n{root}\n[bench.b]\ntitle = \"B\"\nworkload = \"default\"\n\
             variants = [\"a\"]\nsizes = [64]\n[bench.b.quiet]\n{bench}\n"
        );
        manifest(&text)
            .for_size("b", 0, Path::new("/root"))
            .unwrap()
            .quiet
    };
    let root = "cpu_pressure_max = 5.0\nprocesses_max = 2\nprocesses = [\"x\", \"y\"]";
    let q = cell(root, "processes_max = 7");
    assert_eq!((q.cpu_pressure_max, q.processes_max), (Some(5.0), Some(7)));
    assert_eq!(
        q.processes,
        ["x", "y"],
        "a level naming no list keeps the root's"
    );
    let q = cell(root, "processes = [\"z\"]");
    assert_eq!((q.cpu_pressure_max, q.processes_max), (Some(5.0), Some(2)));
    assert_eq!(
        q.processes,
        ["z"],
        "a level naming the list replaces it whole"
    );
    let q = cell(root, "");
    assert_eq!(q.processes, ["x", "y"]);
    // No level names a list: the default, and only then.
    let q = cell("cpu_pressure_max = 1.0", "processes_max = 0");
    assert_eq!(q.processes, ["cargo", "rustc"]);
    assert_eq!((q.cpu_pressure_max, q.processes_max), (Some(1.0), Some(0)));
    let q = cell("processes = [\"only\"]", "cpu_pressure_max = 3.0");
    assert_eq!(
        q.processes,
        ["only"],
        "the default never overrides a level above"
    );
    // A bench that names an empty list counts nothing: that is a list.
    let q = cell(root, "processes = []");
    assert!(q.processes.is_empty());
}
