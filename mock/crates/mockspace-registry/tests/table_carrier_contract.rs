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
    assert_eq!(report.ran.len(), 7, "{report:?}");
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

/// Takes the machine's git environment out of this process before `main`.
#[path = "../../../../tests/common/ambient.rs"]
mod ambient;
