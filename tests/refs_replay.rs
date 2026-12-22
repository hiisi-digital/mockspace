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
        ("a file written over", |r| {
            fs::write(r.join("kept.txt"), "other\n").unwrap()
        }),
        ("a file written over with one of its length", |r| {
            fs::write(r.join("kept.txt"), "KEPT\n").unwrap()
        }),
        ("a file gone", |r| {
            fs::remove_file(r.join("kept.txt")).unwrap()
        }),
        ("a file made", |r| {
            fs::write(r.join("dir/new.txt"), "new\n").unwrap()
        }),
        ("a mode changed", |r| {
            fs::set_permissions(r.join("kept.txt"), fs::Permissions::from_mode(0o755)).unwrap()
        }),
        ("a directory gone", |r| {
            fs::remove_dir_all(r.join("dir")).unwrap()
        }),
        ("a directory moved", |r| {
            fs::rename(r.join("dir"), r.join("moved")).unwrap()
        }),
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
        ("a lock left in the git directory", |r| {
            fs::write(r.join(".git/index.lock"), "").unwrap()
        }),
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
        assert_ne!(
            listing(&w, &c),
            start,
            "the control: {what} shows in the listing"
        );
        assert_ne!(
            moment.left(),
            untouched,
            "{what} is told apart from no change"
        );
        moment.back();
        assert_eq!(w.clock(), clock, "{what}: the commit time is put back");
        assert_eq!(listing(&w, &c), start, "{what} is put back");
        assert_eq!(moment.left(), untouched, "{what}, put back, leaves nothing");
        assert_eq!(
            c.git(&["status", "--porcelain"]),
            "",
            "{what}: git sees no change"
        );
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
    assert_eq!(
        moment.left(),
        first,
        "the times of the files do not tell the two runs apart"
    );
    moment.back();
    run(b"two\n");
    assert_ne!(
        moment.left(),
        first,
        "the control: another run is told apart"
    );
}

// Mutation: take a sign in the tick the file was put back in, and let the run begin in it. Linux since
// 6.13 stamps a file that was asked about by a finer clock, so there the wait is not what holds this.
#[test]
fn a_write_right_after_the_moment_is_told_though_nothing_but_the_bytes_moved() {
    let w = World::new();
    let c = seated(&w);
    let mut moment = Moment::of(&w);
    let untouched = moment.left();
    let mut missed = 0;
    for _ in 0 .. 50 {
        moment.back();
        fs::write(c.path("kept.txt"), "KEPT\n").unwrap();
        missed += usize::from(moment.left() == untouched);
    }
    assert_eq!(missed, 0, "of 50 writes, as long as what they wrote over");
}

/// What is left by `run` made from `moment`, which the world is put back to first.
fn left_by(moment: &mut Moment, run: impl FnOnce()) -> String {
    moment.back();
    run();
    moment.left()
}

// Mutation: leave out what an index holds. Both blobs are in the object store before the moment, so
// the index is the one file that differs.
#[test]
fn two_indexes_that_hold_other_blobs_are_told_apart() {
    let w = World::new();
    let c = seated(&w);
    let blob = |text: &str| {
        c.write("../blob", text.as_bytes());
        c.git(&["hash-object", "-w", "../blob"]).trim().to_string()
    };
    let (one, two) = (blob("one\n"), blob("two\n"));
    let mut moment = Moment::of(&w);
    let stage = |blob: &str| {
        c.git(&["update-index", "--add", "--cacheinfo", &format!("100644,{blob},staged.txt")]);
    };
    let first = left_by(&mut moment, || stage(&one));
    assert_eq!(
        left_by(&mut moment, || stage(&one)),
        first,
        "the control: the same again"
    );
    assert_ne!(left_by(&mut moment, || stage(&two)), first);
}

// Mutation: read an index by its bytes alone, which hold the times of the files.
#[test]
fn an_index_is_not_told_by_the_times_of_its_files() {
    let w = World::new();
    let c = seated(&w);
    let mut moment = Moment::of(&w);
    let index = || fs::read(c.path(".git/index")).unwrap();
    let again = || {
        c.write("kept.txt", b"kept\n");
        c.git(&["add", "kept.txt"]);
    };
    let first = left_by(&mut moment, again);
    let bytes = index();
    std::thread::sleep(std::time::Duration::from_millis(1100));
    assert_eq!(left_by(&mut moment, again), first);
    assert_ne!(index(), bytes, "the control: its bytes are others");
}

/// A file a run makes, under the world's own directory, with its text.
type Made = (&'static str, &'static str);

// Mutation: take a name for one a run makes wherever numbers stand in it, or leave the numbers in;
// or tell a stat cache by its times, or by less than the blob, the size and the name.
#[test]
fn what_the_engine_names_and_stamps_by_the_run_is_the_same_and_nothing_else_is() {
    let w = World::new();
    seated(&w);
    fs::create_dir_all(w.base().join("kept")).unwrap();
    let mut moment = Moment::of(&w);
    let mut left = |(at, text): Made| {
        left_by(&mut moment, || {
            let at = w.base().join(at);
            fs::create_dir_all(at.parent().unwrap()).unwrap();
            fs::write(at, text).unwrap();
        })
    };
    let same: [(Made, Made); 3] = [
        (
            ("kept/1797973316-21690/1/x", "x"),
            ("kept/1797973999-7/1/x", "x"),
        ),
        (
            ("a/.git/mockspace-store-28212", "x"),
            ("a/.git/mockspace-store-9", "x"),
        ),
        (
            (
                "a/cache",
                "mockspace-stat-cache 1\naa\t5\t1\t2\t3\t4\t5\t6\tdir/f\n",
            ),
            (
                "a/cache",
                "mockspace-stat-cache 1\naa\t5\t9\t9\t9\t9\t9\t9\tdir/f\n",
            ),
        ),
    ];
    for (one, two) in same {
        assert_eq!(left(one), left(two), "{one:?} and {two:?}");
    }
    let apart: [(Made, Made); 8] = [
        (("kept/1-2/1/x", "x"), ("kept/3-4/1/x", "y")),
        (("kept/1-2/1/x", "x"), ("kept/3-4/2/x", "x")),
        (("kept/one", "x"), ("kept/two", "x")),
        (("a/1-2/x", "x"), ("a/3-4/x", "x")),
        (
            ("a/.git/mockspace-store-0.blobs", "x"),
            ("a/.git/mockspace-store-1.blobs", "x"),
        ),
        (
            (
                "a/cache",
                "mockspace-stat-cache 1\naa\t5\t1\t2\t3\t4\t5\t6\tdir/f\n",
            ),
            (
                "a/cache",
                "mockspace-stat-cache 1\nbb\t5\t1\t2\t3\t4\t5\t6\tdir/f\n",
            ),
        ),
        (
            (
                "a/cache",
                "mockspace-stat-cache 1\naa\t5\t1\t2\t3\t4\t5\t6\tdir/f\n",
            ),
            (
                "a/cache",
                "mockspace-stat-cache 1\naa\t6\t1\t2\t3\t4\t5\t6\tdir/f\n",
            ),
        ),
        (
            (
                "a/cache",
                "mockspace-stat-cache 1\naa\t5\t1\t2\t3\t4\t5\t6\tdir/f\n",
            ),
            (
                "a/cache",
                "mockspace-stat-cache 1\naa\t5\t1\t2\t3\t4\t5\t6\tdir/g\n",
            ),
        ),
    ];
    for (one, two) in apart {
        assert_ne!(left(one), left(two), "{one:?} and {two:?}");
    }
}
