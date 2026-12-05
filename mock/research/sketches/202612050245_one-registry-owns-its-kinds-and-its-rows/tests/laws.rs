//! Both carriers pass the suite from outside the crate, and each law refuses a carrier that
//! breaks it.

use std::cell::Cell;

use sketch_one_registry_owns_its_kinds_and_its_rows::contract::{self, CarrierFixture, Spec};
use sketch_one_registry_owns_its_kinds_and_its_rows::{
    Capacity,
    Carried,
    Carrier,
    Header,
    Place,
    Raw,
    Table,
};

#[test]
fn the_table_carrier_keeps_every_law() {
    let report = contract::suite(&Table).unwrap();
    assert_eq!(report.ran.len(), 7, "{report:?}");
}

#[test]
fn the_header_carrier_keeps_every_law_its_capacity_allows() {
    let report = contract::suite(&Header).unwrap();
    assert_eq!(report.ran.len(), 6, "{report:?}");
    assert_eq!(report.not_applicable, vec![
        "3 a second row of one id is handed back"
    ]);
}

/// A carrier that is [`Table`] but for one change to what it reads.
struct Broken<F: Fn(&str, Carried) -> Carried>(F);

impl<F: Fn(&str, Carried) -> Carried> Carrier for Broken<F> {
    fn form(&self) -> &'static str {
        "broken"
    }

    fn capacity(&self) -> Capacity {
        Capacity::Many
    }

    fn read(&self, path: &str, bytes: &[u8]) -> Carried {
        (self.0)(path, Table.read(path, bytes))
    }
}

impl<F: Fn(&str, Carried) -> Carried> CarrierFixture for Broken<F> {
    fn write(&self, rows: &[Spec]) -> Vec<u8> {
        Table.write(rows)
    }

    fn unreadable(&self) -> Vec<u8> {
        Table.unreadable()
    }
}

fn texty(r: Raw) -> Raw {
    match r {
        Raw::Array(items) => Raw::Array(items.into_iter().map(texty).collect()),
        Raw::Str(s) => Raw::Str(s),
        other => Raw::Str(format!("{other:?}")),
    }
}

fn fails<F: Fn(&str, Carried) -> Carried>(
    law: fn(&Broken<F>) -> Result<(), String>,
    broken: &Broken<F>,
) -> String {
    law(broken).expect_err("the law refuses the carrier that breaks it")
}

#[test]
fn law_1_refuses_a_carrier_that_turns_values_to_text() {
    let b = Broken(|_: &str, mut c: Carried| {
        for r in &mut c.rows {
            r.fields = r.fields.drain(..).map(|(k, v)| (k, texty(v))).collect();
        }
        c
    });
    let e = fails(contract::round_trip, &b);
    assert!(e.contains("refused"), "{e}");
}

#[test]
fn law_2_refuses_a_carrier_that_builds_the_key_from_the_path() {
    let b = Broken(|path: &str, mut c: Carried| {
        let stem = path
            .rsplit('/')
            .next()
            .unwrap_or("")
            .split('.')
            .next()
            .unwrap_or("")
            .to_string();
        for r in &mut c.rows {
            if let Some(Raw::Str(k)) = &r.id {
                r.id = Some(Raw::Str(format!("{stem}::{k}")));
            }
        }
        c
    });
    let e = fails(contract::file_is_no_part, &b);
    assert!(e.contains("own key") || e.contains("two rows"), "{e}");
}

#[test]
fn law_3_refuses_a_carrier_that_drops_a_second_row_of_one_id() {
    let b = Broken(|_: &str, mut c: Carried| {
        let mut seen = Vec::new();
        c.rows.retain(|r| {
            let id = format!("{}{:?}", r.kind, r.id);
            let first = !seen.contains(&id);
            seen.push(id);
            first
        });
        c
    });
    let e = fails(contract::second_row, &b);
    assert!(e.contains("not handed back"), "{e}");
}

#[test]
fn law_4_refuses_a_carrier_that_skips_a_row_with_no_key() {
    let b = Broken(|_: &str, mut c: Carried| {
        c.rows.retain(|r| r.id.is_some());
        c
    });
    let e = fails(contract::refusals_by_name, &b);
    assert!(e.contains("missing-id"), "{e}");
}

#[test]
fn law_5_refuses_a_carrier_that_is_silent_on_an_unreadable_file() {
    let b = Broken(|_: &str, _c: Carried| Carried::default());
    let e = fails(contract::unreadable, &b);
    assert!(e.contains("0 rows"), "{e}");
}

#[test]
fn law_6_refuses_a_carrier_whose_rows_depend_on_their_order() {
    let b = Broken(|_: &str, mut c: Carried| {
        c.rows.truncate(1);
        c
    });
    let e = fails(contract::order, &b);
    assert!(e.contains("order"), "{e}");
}

#[test]
fn law_7_refuses_a_carrier_that_reads_the_same_bytes_two_ways() {
    let clock = Cell::new(0u32);
    let b = Broken(move |path: &str, mut c: Carried| {
        clock.set(clock.get() + 1);
        for r in &mut c.rows {
            r.place = Place::new(path, r.place.line() + clock.get());
        }
        c
    });
    let e = fails(contract::same_bytes, &b);
    assert!(e.contains("differ"), "{e}");
}

#[test]
fn each_law_holds_for_the_unbroken_carrier() {
    for (name, law) in contract::laws::<Table>() {
        law(&Table).unwrap_or_else(|e| panic!("{name}: {e}"));
    }
}
