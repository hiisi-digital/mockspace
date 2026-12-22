//! What the interrupted migrations rest on: a world put back to a moment is the world of that
//! moment, and what a run left reads the same for two runs exactly when they left the same.

#[path = "common/ambient.rs"]
mod ambient;
mod refs_e2e;

use std::fs;
use std::os::unix::fs::{PermissionsExt, symlink};
use std::path::Path;

use refs_e2e::replay::Moment;
use refs_e2e::{Clone, World};

/// A world with one clone of files of every kind the replay puts back.
fn seated(w: &World) -> Clone<'_> {
    let c = w.first_clone("a");
    c.write("kept.txt", b"kept\n");
    c.write("dir/inner.txt", b"inner\n");
    c.write("dir/deeper/last.txt", b"last\n");
    symlink("kept.txt", c.path("link")).unwrap();
    c.commit_all("chore: the start");
    c
}

/// Every entry of the clone and of its `.git`, by content, mode and link, as `diff` and `find` see them.
fn listing(w: &World, c: &Clone) -> String {
    let find = "find . -mindepth 1 -printf '%P %y %m %l\\n' | sort; find . -type f -not -path './.git/index' -print0 | sort -z | xargs -0 sha256sum";
    let o = w.sh(&c.root, "sh", &["-c", find]);
    assert!(o.ok, "{}", o.all());
    o.stdout
}

/// What a change is called, and the change made under a root.
type Change = (&'static str, fn(&Path));

/// Every way a run can change an entry, each made on its own.
fn changes() -> Vec<Change> {
    vec![
        ("a file written over", |r| fs::write(r.join("kept.txt"), "other\n").unwrap()),
        ("a file written over with one of its length", |r| {
            fs::write(r.join("kept.txt"), "KEPT\n").unwrap()
        }),
        ("a file gone", |r| fs::remove_file(r.join("kept.txt")).unwrap()),
        ("a file made", |r| fs::write(r.join("dir/new.txt"), "new\n").unwrap()),
        ("a mode changed", |r| {
            fs::set_permissions(r.join("kept.txt"), fs::Permissions::from_mode(0o755)).unwrap()
        }),
        ("a directory gone", |r| fs::remove_dir_all(r.join("dir")).unwrap()),
        ("a directory moved", |r| fs::rename(r.join("dir"), r.join("moved")).unwrap()),
        ("a file where a directory was", |r| {
            fs::remove_dir_all(r.join("dir")).unwrap();
            fs::write(r.join("dir"), "a file\n").unwrap();
        }),
        ("a directory where a file was", |r| {
            fs::remove_file(r.join("kept.txt")).unwrap();
            fs::create_dir(r.join("kept.txt")).unwrap();
            fs::write(r.join("kept.txt/in"), "in\n").unwrap();
        }),
        ("a link to elsewhere", |r| {
            fs::remove_file(r.join("link")).unwrap();
            symlink("dir/inner.txt", r.join("link")).unwrap();
        }),
        ("a link to a directory where a directory was", |r| {
            fs::rename(r.join("dir"), r.join("real")).unwrap();
            symlink("real", r.join("dir")).unwrap();
        }),
        ("a lock left in the git directory", |r| fs::write(r.join(".git/index.lock"), "").unwrap()),
    ]
}

// Mutation: leave a kind of change out of `Moment::touched`, or put an entry back without its mode.
#[test]
fn a_world_put_back_after_any_change_is_the_world_of_the_moment() {
    let w = World::new();
    let c = seated(&w);
    let mut moment = Moment::of(&w);
    let (start, clock) = (listing(&w, &c), moment.at());
    let untouched = moment.left();
    for (what, change) in changes() {
        change(&c.root);
        assert_ne!(listing(&w, &c), start, "the control: {what} shows in the listing");
        assert_ne!(moment.left(), untouched, "{what} is told apart from no change");
        moment.back();
        assert_eq!(w.clock(), clock, "{what}: the commit time is put back");
        assert_eq!(listing(&w, &c), start, "{what} is put back");
        assert_eq!(moment.left(), untouched, "{what}, put back, leaves nothing");
        assert_eq!(c.git(&["status", "--porcelain"]), "", "{what}: git sees no change");
    }
}

#[test]
fn a_run_made_twice_from_one_moment_leaves_the_same_and_another_run_does_not() {
    let w = World::new();
    let c = seated(&w);
    let mut moment = Moment::of(&w);
    let run = |body: &[u8]| {
        c.write("dir/inner.txt", body);
        c.commit_all("chore: a run");
    };
    run(b"one\n");
    let first = moment.left();
    moment.back();
    std::thread::sleep(std::time::Duration::from_millis(1100));
    run(b"one\n");
    assert_eq!(moment.left(), first, "the times of the files do not tell the two runs apart");
    moment.back();
    run(b"two\n");
    assert_ne!(moment.left(), first, "the control: another run is told apart");
}

// Mutation: read an index by its bytes alone, or leave what it holds out.
#[test]
fn an_index_is_told_by_what_it_holds() {
    let w = World::new();
    let c = seated(&w);
    let mut moment = Moment::of(&w);
    c.write("staged.txt", b"staged\n");
    let unstaged = moment.left();
    c.git(&["add", "staged.txt"]);
    c.git(&["rm", "-q", "--cached", "staged.txt"]);
    c.write("kept.txt", b"held\n");
    c.git(&["add", "kept.txt"]);
    c.write("kept.txt", b"kept\n");
    let staged = moment.left();
    assert_ne!(staged, unstaged, "a file staged with other bytes than the tree has");
    moment.back();
}
