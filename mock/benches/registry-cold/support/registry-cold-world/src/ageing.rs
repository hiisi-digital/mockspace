//! The registry index's store as it ages: after runs that each changed some of the sources, and in
//! the first open of a new generation. Each is the warm check of the world over a store made
//! older than the plain warm arm's, so the timed run weighs what the store's growth and its
//! rollover cost a run that opens it.

use std::path::{Path, PathBuf};

use crate::verdicts::IndexStore;
use crate::{World, open_store, through};

/// Rounds of edits the churned store has been through.
pub const ROUNDS: usize = 10;

/// The first word of the line each edit leaves at the end of a file, so an edit is a different
/// byte string that parses as the same rows, and the world can be put back as it was made.
const MARK: &str = "# churn ";

/// Every row file of the world, in a fixed order.
fn row_files(w: &World) -> Vec<PathBuf> {
    let mut files = Vec::new();
    let mut kinds: Vec<PathBuf> = std::fs::read_dir(w.mock_dir.join("registry"))
        .expect("the world's registry directory")
        .flatten()
        .map(|e| e.path())
        .collect();
    kinds.sort();
    for dir in kinds {
        let mut in_dir: Vec<PathBuf> = std::fs::read_dir(dir)
            .expect("a kind's directory")
            .flatten()
            .map(|e| e.path())
            .collect();
        in_dir.sort();
        files.extend(in_dir);
    }
    files
}

fn unmarked(text: &str) -> String {
    text.lines()
        .filter(|l| !l.starts_with(MARK))
        .map(|l| format!("{l}\n"))
        .collect()
}

/// Puts every row file as the world made it, with no edit left at its end.
pub fn pristine(w: &World) {
    for file in row_files(w) {
        let text = std::fs::read_to_string(&file).expect("a row file reads");
        let plain = unmarked(&text);
        if plain != text {
            std::fs::write(&file, plain).expect("a row file is put back");
        }
    }
}

/// The files round `round` edits: a tenth of them, at least one, the next tenth after the last
/// round's, so the ten rounds go over every file once and a world of fewer files goes over each.
fn edited_in(round: usize, files: usize) -> impl Iterator<Item = usize> {
    let share = (files / 10).max(1);
    (0 .. share).map(move |i| (round * share + i) % files)
}

/// Ten rounds of runs, each editing a tenth of the sources and then loading through the store,
/// opened afresh as each run opens it, so the store keeps a record for each version of a source
/// that was read. Returns how many edits were made. The world's files are left at the last
/// round's; [`pristine`] puts them back.
pub fn churn(w: &World) -> usize {
    let files = row_files(w);
    let mut edits = 0;
    for round in 0 .. ROUNDS {
        for f in edited_in(round, files.len()) {
            let text = std::fs::read_to_string(&files[f]).expect("a row file reads");
            let edited = format!("{}{MARK}{round}\n", unmarked(&text));
            std::fs::write(&files[f], edited).expect("a row file is edited");
            edits += 1;
        }
        let store = open_store(w);
        let (ok, _) = through(w, store.as_ref());
        assert!(store.is_some() && ok, "a round's load gave the registry");
    }
    edits
}

/// The check through the index in the first open of a new generation: every record the store
/// holds is found in the generation before and written again into the new one as the load
/// replays it. 1 where it gave every row, found nothing and carried no source.
pub fn registry_index_rollover(w: &World) -> u64 {
    let store = IndexStore::open_in_the_next_generation(&w.store, &w.repo);
    let (ok, reads) = through(w, store.as_ref());
    u64::from(store.is_some() && ok && reads.carried() == 0)
}

/// How many generations' files the world's store holds.
pub fn generations_held(w: &World) -> usize {
    fn packs(dir: &Path) -> usize {
        std::fs::read_dir(dir)
            .into_iter()
            .flatten()
            .flatten()
            .map(|e| {
                let p = e.path();
                if p.is_dir() {
                    packs(&p)
                } else {
                    usize::from(p.extension().is_some_and(|x| x == "pack"))
                }
            })
            .sum()
    }
    packs(&w.store)
}
