//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! The table carrier held to the contract every carrier is held to, from outside the crate, and
//! each law shown refusing a carrier that is the table carrier but for the one change that breaks
//! it.

use std::sync::atomic::{AtomicU32, Ordering};

use mockspace_registry::typed::contract::{self, CarrierFixture, Spec};
use mockspace_registry::typed::{Capacity, Carried, Carrier, Place, Raw, Table};

#[test]
fn the_table_carrier_keeps_every_law() {
    let report = contract::suite(&Table).unwrap_or_else(|e| panic!("{e}"));
    assert_eq!(report.ran.len(), 8, "{report:?}");
    assert!(report.not_applicable.is_empty(), "{report:?}");
}

/// The table carrier with one change to what it reads.
struct Planted(fn(&str, &[u8]) -> Carried);

impl Carrier for Planted {
    fn form(&self) -> &'static str {
        "planted table file"
    }

    fn capacity(&self) -> Capacity {
        Capacity::Many
    }

    fn read(&self, path: &str, bytes: &[u8]) -> Carried {
        (self.0)(path, bytes)
    }
}

impl CarrierFixture for Planted {
    fn write(&self, rows: &[Spec]) -> Vec<u8> {
        Table.write(rows)
    }

    fn unreadable(&self) -> Vec<u8> {
        Table.unreadable()
    }
}

/// `law` refuses `carrier`, and its refusal says `what`.
fn refuses(law: fn(&Planted) -> Result<(), String>, carrier: Planted, what: &str) {
    match law(&carrier) {
        Ok(()) => panic!("the law passed a carrier that breaks it"),
        Err(e) => assert!(e.contains(what), "refused for another reason: {e}"),
    }
}

#[test]
fn law_1_refuses_a_carrier_that_drops_a_field() {
    refuses(
        contract::round_trip,
        Planted(|p, b| {
            let mut c = Table.read(p, b);
            for r in &mut c.rows {
                r.fields.pop();
            }
            c
        }),
        "fields came back",
    );
}

#[test]
fn law_2_refuses_a_carrier_that_reads_the_file_into_the_key() {
    refuses(
        contract::file_is_no_part,
        Planted(|p, b| {
            let mut c = Table.read(p, b);
            for r in &mut c.rows {
                if p.contains('/') {
                    r.kind = format!("{}x", r.kind);
                }
            }
            c
        }),
        "under its own key from both files",
    );
}

#[test]
fn law_3_refuses_a_carrier_that_drops_a_second_row_of_one_id() {
    refuses(
        contract::second_row,
        Planted(|p, b| {
            let mut c = Table.read(p, b);
            let mut seen = Vec::new();
            c.rows.retain(|r| {
                let new = !seen.contains(&r.id);
                seen.push(r.id.clone());
                new
            });
            c
        }),
        "a second row of one id was not handed back",
    );
}

#[test]
fn law_4_refuses_a_carrier_whose_places_name_no_file() {
    refuses(
        contract::refusals_by_name,
        Planted(|p, b| {
            let mut c = Table.read(p, b);
            for r in &mut c.rows {
                r.place = Place::new("", r.place.line());
            }
            c
        }),
        "does not name its file",
    );
}

#[test]
fn law_5_refuses_a_carrier_that_swallows_an_unreadable_file() {
    refuses(
        contract::unreadable,
        Planted(|p, b| {
            let mut c = Table.read(p, b);
            c.refusals.clear();
            c
        }),
        "an unreadable file gave 0 rows and []",
    );
}

#[test]
fn law_6_refuses_a_carrier_that_reads_only_the_first_two_rows() {
    refuses(
        contract::order,
        Planted(|p, b| {
            let mut c = Table.read(p, b);
            c.rows.truncate(2);
            c
        }),
        "depend on the order written",
    );
}

static READS: AtomicU32 = AtomicU32::new(1);

#[test]
fn law_7_refuses_a_carrier_whose_places_move_between_reads() {
    refuses(
        contract::same_bytes,
        Planted(|p, b| {
            let mut c = Table.read(p, b);
            let n = READS.fetch_add(1, Ordering::Relaxed);
            for r in &mut c.rows {
                r.place = Place::new(p, n);
            }
            c
        }),
        "two reads of the same bytes differ",
    );
}

/// Reads only the rows of the first kind a file names, as a carrier that took a file for one kind
/// would. Every file the laws before law 8 write holds one kind.
fn first_kind_only(p: &str, b: &[u8]) -> Carried {
    let mut c = Table.read(p, b);
    if let Some(kind) = c.rows.first().map(|r| r.kind.clone()) {
        c.rows.retain(|r| r.kind == kind);
    }
    c
}

#[test]
fn law_8_refuses_a_carrier_that_reads_one_kind_a_file() {
    refuses(
        contract::split,
        Planted(first_kind_only),
        "depend on how they are split into files",
    );
}

/// The fault law 8 is shown on is one no other law sees, so law 8 is what stands between it and a
/// carrier that passes.
#[test]
fn every_law_before_law_8_passes_the_carrier_that_reads_one_kind_a_file() {
    let planted = Planted(first_kind_only);
    for (name, law) in contract::laws::<Planted>() {
        if name.starts_with('8') {
            continue;
        }
        law(&planted).unwrap_or_else(|e| panic!("law {name}: {e}"));
    }
}

/// Every split of `n` rows into an ordered list of files, each an ordered list of rows, is drawn
/// once: `n! * 2^(n-1)` of them, each covering the rows with none twice and no file empty, no two
/// the same, and every partition of the rows (the Bell numbers) among them in every order.
#[test]
fn every_split_is_drawn_once() {
    for (n, bell) in [(1, 1), (2, 2), (3, 5), (4, 15), (5, 52)] {
        let all = contract::splits(n);
        let factorial: usize = (1 ..= n).product();
        assert_eq!(all.len(), factorial << (n - 1), "n = {n}");
        let mut partitions = std::collections::BTreeSet::new();
        for s in &all {
            let mut members: Vec<usize> = s.iter().flatten().copied().collect();
            members.sort_unstable();
            assert_eq!(members, (0 .. n).collect::<Vec<_>>(), "{s:?}");
            assert!(s.iter().all(|f| !f.is_empty()), "{s:?}");
            let mut p: Vec<Vec<usize>> = s
                .iter()
                .map(|f| {
                    let mut f = f.clone();
                    f.sort_unstable();
                    f
                })
                .collect();
            p.sort();
            partitions.insert(p);
        }
        let mut seen = all.clone();
        seen.sort();
        seen.dedup();
        assert_eq!(seen.len(), all.len(), "n = {n}");
        assert_eq!(partitions.len(), bell, "n = {n}");
    }
}

/// The table carrier read as a carrier of one row a file is held to every order of the files.
#[test]
fn law_8_holds_a_carrier_of_one_row_a_file_to_every_order() {
    contract::split(&OneAFile).unwrap_or_else(|e| panic!("{e}"));
}

/// The table carrier, declaring one row a file.
struct OneAFile;

impl Carrier for OneAFile {
    fn form(&self) -> &'static str {
        "table file of one row"
    }

    fn capacity(&self) -> Capacity {
        Capacity::One
    }

    fn read(&self, path: &str, bytes: &[u8]) -> Carried {
        Table.read(path, bytes)
    }
}

impl CarrierFixture for OneAFile {
    fn write(&self, rows: &[Spec]) -> Vec<u8> {
        Table.write(rows)
    }

    fn unreadable(&self) -> Vec<u8> {
        Table.unreadable()
    }
}

/// Takes the machine's git environment out of this process before `main`.
#[path = "../../../../tests/common/ambient.rs"]
mod ambient;

/// A carrier of one row a file that drops the row `every::b` from the first file read. Only an
/// order of the files that puts that row first shows it.
struct DropsBFirst;

impl Carrier for DropsBFirst {
    fn form(&self) -> &'static str {
        "planted table file of one row"
    }

    fn capacity(&self) -> Capacity {
        Capacity::One
    }

    fn read(&self, path: &str, bytes: &[u8]) -> Carried {
        let mut c = Table.read(path, bytes);
        if path.ends_with("/0.x") {
            c.rows.retain(|r| r.id != Some(Raw::Str("b".into())));
        }
        c
    }
}

impl CarrierFixture for DropsBFirst {
    fn write(&self, rows: &[Spec]) -> Vec<u8> {
        Table.write(rows)
    }

    fn unreadable(&self) -> Vec<u8> {
        Table.unreadable()
    }
}

#[test]
fn law_8_refuses_a_carrier_of_one_row_a_file_that_depends_on_the_order_of_files() {
    match contract::split(&DropsBFirst) {
        Ok(()) => panic!("the law passed a carrier that breaks it"),
        Err(e) => {
            assert!(
                e.contains("depend on how they are split into files"),
                "refused for another reason: {e}"
            )
        },
    }
}
