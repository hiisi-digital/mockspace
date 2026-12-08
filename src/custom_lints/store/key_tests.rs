use std::ffi::OsString;

use super::*;
use crate::custom_lints::gen_crate_name;
use crate::custom_lints::store::support::consumer;

const DEP: &str = r#"{ package = "mockspace-lint-rules", git = "https://example.invalid/m.git", rev = "aaaaaaa" }"#;
const PACK: &str = r#"{ git = "https://example.invalid/pack.git", rev = "1111111" }"#;
const TIP_A: &str = "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa";
const TIP_B: &str = "bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb";

/// One revision, for the cases about everything in the key but the revision.
const REVISION: &str = "0123456789abcdef";

/// The manifest path as a run reaches it, at one revision.
fn path_of(base: &Path, mock: &Path) -> PathBuf {
    lints_manifest_path(base, &Config::from_dir(mock), None, REVISION)
}

/// The revision as a run reaches it: the packs resolved first, once, and the
/// revision made from what that gave.
fn revision_of(
    base: &Path,
    dep: &str,
    packs: &[(String, String)],
    resolve: &dyn Fn(&str, &str) -> Result<String, String>,
) -> String {
    revision(
        dep,
        &resolve_packs(packs, &base.join(".pack-pins"), resolve),
    )
}

fn no_remote(_: &str, _: &str) -> Result<String, String> {
    panic!("a rev-pinned pack must not ask the remote")
}

#[test]
fn two_worktrees_of_one_consumer_share_one_manifest_path() {
    let c = consumer("ssh://git@example.invalid/o/consumer.git");
    let base = Path::new("/shared");
    let a = path_of(base, &c.main.join("mock"));
    let b = path_of(base, &c.other.join("mock"));
    assert_eq!(a, b);
    assert!(
        a.starts_with(base),
        "the manifest must sit outside both worktrees: {}",
        a.display()
    );
    assert!(!a.starts_with(&c.main) && !a.starts_with(&c.other));
}

#[test]
fn a_clone_at_another_path_with_the_same_remote_shares_it_too() {
    let a = consumer("https://example.invalid/o/consumer.git");
    let b = consumer("ssh://git@example.invalid/o/consumer");
    let base = Path::new("/shared");
    assert_eq!(
        path_of(base, &a.main.join("mock")),
        path_of(base, &b.main.join("mock"))
    );
}

#[test]
fn a_changed_rev_is_another_revision() {
    let base = Path::new("/shared");
    let packs = vec![("pack".to_string(), PACK.to_string())];
    let here = revision_of(base, DEP, &packs, &no_remote);
    assert_eq!(
        here,
        revision_of(base, DEP, &packs, &no_remote),
        "the control: the same revs are one revision"
    );

    let engine = DEP.replace("aaaaaaa", "bbbbbbb");
    assert_ne!(
        here,
        revision_of(base, &engine, &packs, &no_remote),
        "engine rev"
    );

    let moved = vec![("pack".to_string(), PACK.replace("1111111", "2222222"))];
    assert_ne!(here, revision_of(base, DEP, &moved, &no_remote), "pack rev");

    let none: Vec<(String, String)> = Vec::new();
    assert_ne!(here, revision_of(base, DEP, &none, &no_remote), "pack set");
}

#[test]
fn a_branch_pack_whose_tip_moved_is_another_revision() {
    let packs = vec![(
        "pack".to_string(),
        r#"{ git = "https://example.invalid/pack.git", branch = "dev" }"#.to_string(),
    )];
    // each call gets a pin cache of its own, so each reads the tip fresh: the
    // two resolvers are the remote at two moments
    let rev = |tip: &'static str| {
        let base = mockspace_manifest::scratch::tempdir().unwrap();
        revision_of(base.path(), DEP, &packs, &move |_: &str, _: &str| {
            Ok(tip.to_string())
        })
    };
    assert_ne!(rev(TIP_A), rev(TIP_B));
    assert_eq!(
        rev(TIP_A),
        rev(TIP_A),
        "the control: the same tip is the same revision"
    );
}

/// A key directory is written for one set of pins, so a moved pin names another directory, and the
/// lock cargo keeps in one is never read for the pins of another.
#[test]
fn a_moved_revision_is_another_key_directory() {
    let c = consumer("ssh://git@example.invalid/o/consumer.git");
    let cfg = Config::from_dir(&c.main.join("mock"));
    let base = Path::new("/shared");
    let packs = vec![("pack".to_string(), PACK.to_string())];
    let at = |dep: &str, packs: &[(String, String)]| {
        lints_manifest_path(base, &cfg, None, &revision_of(base, dep, packs, &no_remote))
    };
    let here = at(DEP, &packs);
    assert_eq!(
        here,
        at(DEP, &packs),
        "the control: the same revisions are the same directory"
    );
    assert_ne!(
        here,
        at(&DEP.replace("aaaaaaa", "bbbbbbb"), &packs),
        "engine rev"
    );
    let moved = vec![("pack".to_string(), PACK.replace("1111111", "2222222"))];
    assert_ne!(here, at(DEP, &moved), "pack rev");

    let branch = vec![(
        "pack".to_string(),
        r#"{ git = "https://example.invalid/pack.git", branch = "dev" }"#.to_string(),
    )];
    let at_tip = |tip: &'static str| {
        let pins = mockspace_manifest::scratch::tempdir().unwrap();
        let resolve = move |_: &str, _: &str| Ok(tip.to_string());
        lints_manifest_path(
            base,
            &cfg,
            None,
            &revision_of(pins.path(), DEP, &branch, &resolve),
        )
    };
    assert_ne!(
        at_tip(TIP_A),
        at_tip(TIP_B),
        "a branch pack whose tip moved"
    );
    assert_eq!(
        at_tip(TIP_A),
        at_tip(TIP_A),
        "the control: the same tip is the same directory"
    );
}

/// A limit of the key: a pack given by `path` is in it as that path, so what the pack's own manifest
/// pins moves no key directory, and the pack's branch dependencies are held by that directory's lock
/// alone.
#[test]
fn a_path_packs_own_manifest_is_not_in_the_key() {
    let c = consumer("ssh://git@example.invalid/o/consumer.git");
    let cfg = Config::from_dir(&c.main.join("mock"));
    let base = Path::new("/shared");
    let pack_at = |dir: &str| {
        let pack = c.main.join(dir);
        std::fs::create_dir_all(&pack).unwrap();
        let spec = format!(
            "{{ path = {} }}",
            mockspace_manifest::toml_text::basic_string(&pack.display().to_string())
        );
        (pack, vec![("pack".to_string(), spec)])
    };
    let pins = |pack: &Path, dep: &str| {
        std::fs::write(
            pack.join("Cargo.toml"),
            format!(
                "[package]\nname = \"pack\"\nversion = \"0.1.0\"\nedition = \"2024\"\n\n\
                 [dependencies]\nmockspace-registry = {dep}\n"
            ),
        )
        .unwrap();
    };
    let at = |packs: &[(String, String)]| {
        lints_manifest_path(base, &cfg, None, &revision_of(base, DEP, packs, &no_remote))
    };
    let (pack, packs) = pack_at("pack");

    pins(
        &pack,
        r#"{ git = "https://example.invalid/m.git", branch = "dev" }"#,
    );
    let here = at(&packs);
    pins(
        &pack,
        r#"{ git = "https://example.invalid/m.git", rev = "2222222" }"#,
    );
    assert_eq!(
        here,
        at(&packs),
        "a path pack whose own manifest moved its pin named another key directory"
    );

    let (elsewhere, moved) = pack_at("pack-elsewhere");
    pins(
        &elsewhere,
        r#"{ git = "https://example.invalid/m.git", rev = "2222222" }"#,
    );
    assert_ne!(
        here,
        at(&moved),
        "the control: a pack at another path is another key directory"
    );
}

#[test]
fn another_consumer_does_not_share_the_manifest_path() {
    let a = consumer("https://example.invalid/o/one.git");
    let b = consumer("https://example.invalid/o/two.git");
    let base = Path::new("/shared");
    assert_ne!(
        path_of(base, &a.main.join("mock")),
        path_of(base, &b.main.join("mock"))
    );
}

#[test]
fn the_package_name_is_the_key_and_never_the_worktree() {
    let a = gen_crate_name(Path::new("/shared/00ab12cd34ef5678"));
    assert_eq!(a, "mockspace-lints-00ab12cd34ef5678");
    assert_eq!(a, gen_crate_name(Path::new("/elsewhere/00ab12cd34ef5678")));
}

#[test]
fn distinct_keys_are_distinct_package_names() {
    // Two keys sharing a target directory are two packages only if their names
    // differ, or cargo builds one over the other.
    let a = gen_crate_name(Path::new("/shared/00ab12cd34ef5678"));
    let b = gen_crate_name(Path::new("/shared/00ab12cd34ef5679"));
    assert_ne!(a, b);
}

#[test]
fn the_name_sanitiser_changes_what_cargo_would_refuse_and_nothing_a_real_key_holds() {
    // The sanitising arm: a directory name with a dot or a space is not a valid
    // part of a package name.
    assert_eq!(
        gen_crate_name(Path::new("/shared/ab.cd ef")),
        "mockspace-lints-ab-cd-ef"
    );
    // And the reason it is safe to have: the sanitiser maps `a.b` and `a-b` to
    // one name, which would make two keys one package, so it must be the
    // identity on every key a manifest path actually carries.
    let c = consumer("ssh://git@example.invalid/o/consumer.git");
    let manifest = path_of(Path::new("/shared"), &c.main.join("mock"));
    let key = manifest
        .parent()
        .unwrap()
        .file_name()
        .unwrap()
        .to_string_lossy();
    assert!(is_key_name(&key), "{key}");
    assert_eq!(
        gen_crate_name(manifest.parent().unwrap()),
        format!("mockspace-lints-{key}")
    );
}

#[test]
fn every_spelling_of_one_remote_normalises_alike() {
    let same = [
        "https://github.com/O/R.git",
        "ssh://git@github.com/o/r",
        "git@github.com:o/r.git",
        "https://user@github.com/o/r/",
    ];
    for url in same {
        assert_eq!(normalise_remote(url), "github.com/o/r", "{url}");
    }
    assert_ne!(
        normalise_remote("https://github.com/o/other.git"),
        "github.com/o/r"
    );
}

#[test]
fn a_relative_path_pack_is_read_from_the_old_location_and_written_in_its_shortest_form() {
    let from = Path::new("/w/mock/target/mockspace-lints");
    let rel = absolutize_path_pack(r#"{ path = "../../crates/p" }"#, from);
    assert_eq!(rel, r#"{ path = "/w/mock/crates/p" }"#);
    // The control: a path with nothing to fold is joined and otherwise as it came.
    let down = absolutize_path_pack(r#"{ path = "crates/p" }"#, from);
    assert_eq!(
        down,
        r#"{ path = "/w/mock/target/mockspace-lints/crates/p" }"#
    );
    for untouched in [
        r#"{ path = "/abs/p" }"#,
        r#"{ git = "https://example.invalid/p.git", rev = "abc" }"#,
        r#""0.1""#,
    ] {
        assert_eq!(absolutize_path_pack(untouched, from), untouched);
    }
}

fn os(s: &str) -> Option<OsString> {
    Some(OsString::from(s))
}

#[test]
fn the_store_follows_a_shared_target_dir_and_a_relative_one_is_read_against_the_repo() {
    let root = Path::new("/repo");
    assert_eq!(
        base_from(os("/shared/target"), os("/cache"), os("/home/u"), root).unwrap(),
        PathBuf::from("/shared/target/mockspace-lints")
    );
    assert_eq!(
        base_from(os("build"), None, None, root).unwrap(),
        PathBuf::from("/repo/build/mockspace-lints"),
        "a relative target dir must not move with the directory the engine runs in"
    );
    // set but empty is no target dir, so the cache is used
    assert_eq!(
        base_from(os(""), os("/cache"), None, root).unwrap(),
        PathBuf::from("/cache/mockspace/lints")
    );
}

#[test]
fn without_a_target_dir_the_store_is_in_the_users_cache() {
    let root = Path::new("/repo");
    assert_eq!(
        base_from(None, os("/xdg"), os("/home/u"), root).unwrap(),
        PathBuf::from("/xdg/mockspace/lints")
    );
    assert_eq!(
        base_from(None, None, os("/home/u"), root).unwrap(),
        PathBuf::from("/home/u/.cache/mockspace/lints")
    );
    // a relative cache home is invalid under the XDG specification
    assert_eq!(
        base_from(None, os("relative"), os("/home/u"), root).unwrap(),
        PathBuf::from("/home/u/.cache/mockspace/lints")
    );
}

#[test]
fn a_machine_with_no_home_is_refused_rather_than_given_a_shared_temp_directory() {
    let root = Path::new("/repo");
    for (xdg, home) in [(None, None), (os("relative"), os("")), (None, os("relative"))] {
        let err = base_from(None, xdg, home, root).unwrap_err();
        for named in ["CARGO_TARGET_DIR", "XDG_CACHE_HOME", "HOME"] {
            assert!(err.contains(named), "the error must name {named}: {err}");
        }
    }
}

#[test]
fn a_tool_scoped_build_has_a_manifest_path_of_its_own() {
    let c = consumer("ssh://git@example.invalid/o/consumer.git");
    let cfg = Config::from_dir(&c.main.join("mock"));
    let base = Path::new("/shared");
    let whole = lints_manifest_path(base, &cfg, None, REVISION);
    let add = lints_manifest_path(base, &cfg, Some("ticket-add"), REVISION);
    let mv = lints_manifest_path(base, &cfg, Some("ticket-move"), REVISION);
    assert_ne!(
        whole, add,
        "a scoped build must not overwrite the whole one"
    );
    assert_ne!(add, mv, "two scopes are two builds");
}

#[test]
fn a_whole_build_has_the_key_of_its_repo_and_its_revision() {
    // The key names a directory that outlives the binary. A golden value, so a change to the text it hashes
    // is a failure here and not a quietly orphaned build per repository.
    let identity = "remote:example.invalid/o/consumer";
    let key = lint_crate_key(identity, Path::new("mock"), None, REVISION);
    assert_eq!(format!("{key:016x}"), GOLDEN_WHOLE_KEY);
    let scoped = lint_crate_key(identity, Path::new("mock"), Some("t"), REVISION);
    assert_ne!(key, scoped);
}
// fnv1a of "remote:example.invalid/o/consumer\nmock\nrev=0123456789abcdef\n", computed apart from the code
const GOLDEN_WHOLE_KEY: &str = "7d08e9889f649867";
