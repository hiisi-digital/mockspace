//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! The law of the registry index on a ref: the registry loaded through a kept index equals the
//! registry loaded from nothing, after any run of edits of a directory mounted on a ref, which
//! moves its tip at every edit. Each seed writes and removes files of the mounted directory, and
//! after each step the registry loaded through the keeper that saw every earlier step, through a
//! fresh keeper and with none equals the registry read from the remote's tip by this test's own
//! reading, a partial load holds the same rows of its kinds, and a load again reads no source and
//! carries none. A keeper that finds an entry by its path alone is held to the same law and must
//! break it. The directory half of the law is in `the_index_rebuilds_equal`.

use std::collections::BTreeSet;

use mockspace_registry::test_world::{self, World};
use mockspace_registry::{
    Closed,
    Kinds,
    Origin,
    Registry,
    RegistryEnv as _,
    RegistryStores,
    RegistryWriter,
    Table,
    load_registry_kept,
};

#[path = "../../../../tests/common/ambient.rs"]
mod ambient;

#[path = "support/index_law.rs"]
mod law;

use law::{Draw, Keeper, agree};

/// The files a ref's seeds write, under the mounted directory.
const REF_NAMES: [&str; 4] = ["ticket/a.toml", "ticket/b.toml", "ticket/s/c.toml", "ticket/d.toml"];

/// The text of one file of tickets: rows from a small pool of ids, so ids repeat.
fn tickets(d: &mut Draw) -> String {
    const IDS: [&str; 4] = ["t1", "t2", "t3", "t4"];
    (0 .. 1 + d.below(3))
        .map(|_| {
            format!(
                "[[ticket]]\nid = \"{}\"\ntitle = \"T {}\"\n\n",
                d.pick(&IDS),
                d.below(5)
            )
        })
        .collect()
}

/// The registry from nothing for a ref: the files at the remote's tip, read through git by this
/// test and gathered one at a time, under the places the clone gives them.
fn from_nothing_on_a_ref(w: &World, stores: &RegistryStores, kinds: &Kinds) -> Registry<Closed> {
    let mut reg = Registry::new(kinds.clone());
    let mut files: Vec<&str> = REF_NAMES.to_vec();
    files.sort_by(|a, b| a.split('/').cmp(b.split('/')));
    for rel in files {
        let inside = rel.strip_prefix("ticket/").unwrap();
        let Some(text) = w.remote_file(inside) else { continue };
        let place = stores.source_of(rel).to_string_lossy().into_owned();
        reg.gather(&Origin::Own, &Table, &place, text.as_bytes());
    }
    reg.close()
}

/// The law over one seed on a ref: each edit writes or removes a file of the mounted directory, so
/// the tip moves at every step.
fn law_on_a_ref(seed: u64, by_path_alone: bool) -> Result<(), String> {
    let w = World::new();
    let cfg = w.env_of("a", true);
    let stores = test_world::stores(&cfg);
    let kinds = Kinds::from_layers(&cfg.declarations()).0;
    let mut d = Draw(seed.wrapping_mul(0x9E37_79B9_7F4A_7C15) | 1);
    let keeper = Keeper::new(by_path_alone);
    for step in 0 .. 6 {
        let rel = d.pick(&REF_NAMES);
        let edit = if d.below(4) == 0 {
            vec![(rel.to_string(), None)]
        } else {
            test_world::put(rel, &tickets(&mut d))
        };
        // a write the registry's checks refuse changes nothing, and the step goes on
        let _ = RegistryWriter::new(&cfg, &stores).write(&edit, "m");
        let truth = from_nothing_on_a_ref(&w, &stores, &kinds);
        let wanted: BTreeSet<String> = ["ticket".to_string()].into();
        agree(
            &stores,
            &kinds,
            &truth,
            &wanted,
            &keeper,
            "fixture",
            &format!("ref seed {seed}, step {step}"),
        )?;
        let (_, reads) =
            load_registry_kept(&stores, &kinds, None, Some(&keeper)).expect("the registry loads");
        if reads.read() != 0 || reads.carried() != 0 || reads.kept() != reads.listed() {
            return Err(format!(
                "ref seed {seed}, step {step}: a load again of a ref read {} and carried {}: {reads}",
                reads.read(),
                reads.carried()
            ));
        }
    }
    Ok(())
}

#[test]
fn the_registry_of_a_ref_through_a_kept_index_equals_the_registry_rebuilt_from_nothing() {
    for seed in 0 .. 8 {
        if let Err(why) = law_on_a_ref(seed, false) {
            panic!("{why}");
        }
    }
}

#[test]
fn a_keeper_finding_an_entry_by_its_path_alone_breaks_the_law_on_a_ref() {
    let broken = (0 .. 8).filter(|s| law_on_a_ref(*s, true).is_err()).count();
    assert!(
        broken > 0,
        "the planted keeper passed every seed on a ref, so the law tests nothing"
    );
}
