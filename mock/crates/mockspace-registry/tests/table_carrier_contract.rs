//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! The table carrier held to the contract every carrier is held to, from outside the crate, and
//! each law shown refusing a carrier that is the table carrier but for the one change that breaks
//! it.

use std::sync::atomic::{AtomicU32, Ordering};

use mockspace_registry::typed::contract::{self, CarrierFixture, Spec};
use mockspace_registry::typed::{Capacity, Carried, Carrier, Place, Table};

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

/// Every partition of a set of `n` into blocks is drawn once: their counts are the Bell numbers,
/// each covers the set with no member twice, and no two are the same.
#[test]
fn every_partition_is_drawn_once() {
    for (n, bell) in [(0, 1), (1, 1), (2, 2), (3, 5), (4, 15), (5, 52), (6, 203)] {
        let all = contract::partitions(n);
        assert_eq!(all.len(), bell, "n = {n}");
        for p in &all {
            let mut members: Vec<usize> = p.iter().flatten().copied().collect();
            members.sort_unstable();
            assert_eq!(members, (0 .. n).collect::<Vec<_>>(), "{p:?}");
            assert!(p.iter().all(|b| !b.is_empty()), "{p:?}");
        }
        let mut seen = all.clone();
        seen.sort();
        seen.dedup();
        assert_eq!(seen.len(), all.len(), "n = {n}");
    }
}

/// Takes the machine's git environment out of this process before `main`.
#[path = "../../../../tests/common/ambient.rs"]
mod ambient;
