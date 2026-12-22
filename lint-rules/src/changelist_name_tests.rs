//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! The grammar of a changelist's name, the phase table and the order of the deprecated ones.

use std::path::Path;

use super::*;

const ID: &str = "202612110755";
const TAGGED: &str = "202612110755-eomj";

fn deprecated(n: u32) -> ClStatus {
    ClStatus::Deprecated(DeprecationNo::new(n).unwrap())
}

/// A design_rounds directory holding the named files, and what the phase reader says of it.
fn reads(names: &[&str]) -> (Phase, Vec<ParsedChangelist>) {
    let tmp = mockspace_manifest::scratch::tempdir().unwrap();
    let rounds = tmp.path().join("design_rounds");
    std::fs::create_dir_all(&rounds).unwrap();
    for name in names {
        std::fs::write(rounds.join(name), "# x\n").unwrap();
    }
    let reading = crate::Reading::new(tmp.path());
    let view = reading.view();
    (
        current_phase(&view, Path::new(&rounds)),
        find_changelists(&view, &rounds),
    )
}

/// Every kind, status and number the grammar spells, over an old id and a tagged one: each name
/// written reads back as the id, kind and status it was written from, and writes the same name
/// again.
#[test]
fn a_changelist_name_reads_back_as_written_for_every_kind_status_and_number() {
    let numbers = [2, 3, 9, 10, 11, 99, 100, 101, 1_000_000, u32::MAX];
    let mut statuses = vec![ClStatus::Active, ClStatus::Locked, ClStatus::FIRST_DEPRECATED];
    statuses.extend(numbers.map(deprecated));
    for id in [ID, TAGGED] {
        for kind in [ClKind::Doc, ClKind::Src] {
            for status in &statuses {
                let name = ChangelistName::new(id, kind, *status).unwrap();
                let written = name.file_name();
                let read = ChangelistName::parse(&written)
                    .unwrap_or_else(|| panic!("{written} does not read back"));
                assert_eq!(read, name, "{written}");
                assert_eq!(read.id(), id, "{written}");
                assert_eq!((read.kind(), read.status()), (kind, *status), "{written}");
                assert_eq!(read.file_name(), written, "{written}");
                assert_eq!(read.to_string(), written, "{written}");
                let expected_end = match status {
                    ClStatus::Active => "md".to_string(),
                    ClStatus::Locked => "lock.md".to_string(),
                    ClStatus::Deprecated(no) if no.is_first() => "deprecated.md".to_string(),
                    ClStatus::Deprecated(no) => format!("deprecated.{}.md", no.get()),
                };
                assert_eq!(
                    written,
                    format!("{id}_changelist.{}.{expected_end}", kind.word())
                );
            }
        }
    }
    assert!(ChangelistName::new("2026", ClKind::Doc, ClStatus::Active).is_none());
    assert!(ChangelistName::new("202612110755_x", ClKind::Doc, ClStatus::Active).is_none());
}

/// The first deprecated changelist has no number in its name and a numbered name starts at two:
/// `deprecated.0`, `deprecated.1`, `deprecated.01` and every other spelling that is not a decimal
/// number without a leading zero are no names.
#[test]
fn a_bare_deprecated_name_is_the_first_and_a_numbered_one_starts_at_two() {
    for kind in ["doc", "src"] {
        let name = |end: &str| format!("{ID}_changelist.{kind}.{end}");
        let bare = ChangelistName::parse(&name("deprecated.md")).unwrap();
        assert_eq!(bare.status(), ClStatus::FIRST_DEPRECATED);
        assert_eq!(bare.status(), deprecated(1));
        let second = ChangelistName::parse(&name("deprecated.2.md")).unwrap();
        assert_eq!(second.status(), deprecated(2));
        assert_eq!(
            ChangelistName::parse(&name("deprecated.17.md"))
                .unwrap()
                .status(),
            deprecated(17)
        );
        for refused in [
            "deprecated.0.md",
            "deprecated.1.md",
            "deprecated.01.md",
            "deprecated.02.md",
            "deprecated.002.md",
            "deprecated.x.md",
            "deprecated.2x.md",
            "deprecated.+2.md",
            "deprecated.-2.md",
            "deprecated.2.0.md",
            "deprecated.2.2.md",
            "deprecated..md",
            "deprecated.2",
            "deprecated.2.lock.md",
            "deprecated.99999999999.md",
            "lock.2.md",
            "2.md",
        ] {
            assert_eq!(
                ChangelistName::parse(&name(refused)),
                None,
                "{refused} is read as a name"
            );
        }
    }
    assert!(DeprecationNo::new(0).is_none());
    assert!(DeprecationNo::FIRST.is_first());
    assert!(!DeprecationNo::new(2).unwrap().is_first());
    assert!(DeprecationNo::FIRST < DeprecationNo::new(2).unwrap());
}

/// The number a name takes goes up to `u32::MAX` and no further: the largest is read back as that
/// number and writes the same name, and the next, and every longer number, is no name.
#[test]
fn the_largest_number_a_name_takes_is_read_and_the_next_one_is_refused() {
    let name = |n: u64| format!("{ID}_changelist.src.deprecated.{n}.md");
    let largest = u64::from(u32::MAX);
    assert_eq!(largest, 4_294_967_295);
    for n in [largest - 1, largest] {
        let read = ChangelistName::parse(&name(n)).unwrap_or_else(|| panic!("{n} is no name"));
        assert_eq!(read.status(), deprecated(u32::try_from(n).unwrap()));
        assert_eq!(read.file_name(), name(n));
    }
    for n in [largest + 1, largest + 2, 4_999_999_999, 10_000_000_000, 42_949_672_950] {
        assert_eq!(
            ChangelistName::parse(&name(n)),
            None,
            "{n} is read as a name"
        );
    }
    assert_eq!(
        next_deprecation_no(&[parse_changelist(&name(largest)).unwrap()], ClKind::Src),
        None,
        "the number after the largest is spent"
    );
}

/// Each combination of the four facts, with the phase the rule gives it written out by hand, so
/// the table is read against the rule it declares and not against itself.
#[test]
fn the_phase_table_gives_each_combination_its_phase() {
    for facts in Facts::ALL {
        let has = |fact: Facts| facts.holds(fact);
        let expected = if has(Facts::LOCKED_DOC) && has(Facts::LOCKED_SRC) {
            Phase::Done
        } else if has(Facts::LOCKED_DOC) && has(Facts::ACTIVE_SRC) {
            Phase::Src
        } else if has(Facts::LOCKED_DOC) {
            Phase::SrcPlan
        } else if has(Facts::ACTIVE_DOC) {
            Phase::Doc
        } else {
            Phase::Topic
        };
        assert_eq!(phase_of(facts), expected, "{facts:?}");
    }
    let distinct: std::collections::HashSet<Facts> = Facts::ALL.into_iter().collect();
    assert_eq!(distinct.len(), 16);
    assert_eq!(PHASE_TABLE.last().map(|row| row.0), Some(Facts::NONE));
}

/// A deprecated changelist of any number, either kind, any id, changes the phase of no
/// combination of the four facts.
#[test]
fn the_phase_reading_ignores_every_deprecated_number() {
    let deprecated_names = [
        "202611010000_changelist.doc.deprecated.md",
        "202611010000_changelist.src.deprecated.md",
        "202611020000_changelist.doc.deprecated.2.md",
        "202611020000_changelist.src.deprecated.2.md",
        "202611030000_changelist.doc.deprecated.3.md",
        "202611030000_changelist.src.deprecated.17.md",
    ];
    for facts in Facts::ALL {
        let present: Vec<&str> = Facts::SINGLES
            .iter()
            .filter(|(fact, ..)| facts.holds(*fact))
            .map(|(fact, ..)| {
                match *fact {
                    Facts::ACTIVE_DOC => "202612010000_changelist.doc.md",
                    Facts::LOCKED_DOC => "202612010000_changelist.doc.lock.md",
                    Facts::ACTIVE_SRC => "202612010000_changelist.src.md",
                    _ => "202612010000_changelist.src.lock.md",
                }
            })
            .collect();
        let (alone, _) = reads(&present);
        for take in [1, 2, 3, 4, 6] {
            let mut names = present.clone();
            names.extend(&deprecated_names[.. take]);
            let (with, cls) = reads(&names);
            assert_eq!(with, alone, "{facts:?} with {take} deprecated");
            assert_eq!(
                Facts::of_all(&cls),
                facts,
                "{facts:?} with {take} deprecated"
            );
        }
        assert_eq!(alone, phase_of(facts), "{facts:?}");
    }
}

/// Several deprecated changelists of one number and different ids are ordered by id; a lower
/// number comes before a higher whatever the ids, and the kinds are kept apart.
#[test]
fn a_round_with_several_bare_deprecated_names_of_different_ids_orders_them_by_id() {
    let (_, cls) = reads(&[
        "202612010900_changelist.doc.deprecated.md",
        "202612010800_changelist.doc.deprecated.md",
        "202611302300_changelist.doc.deprecated.md",
        "202612010100_changelist.doc.deprecated.2.md",
        "202611010100_changelist.doc.deprecated.3.md",
        "202612020000_changelist.src.deprecated.md",
        "202612010900_changelist.doc.md",
        "202612010900_changelist.doc.lock.md",
    ]);
    let order = |kind| -> Vec<String> {
        deprecated_in_order(&cls, kind)
            .into_iter()
            .map(|cl| cl.name().file_name())
            .collect()
    };
    assert_eq!(order(ClKind::Doc), [
        "202611302300_changelist.doc.deprecated.md",
        "202612010800_changelist.doc.deprecated.md",
        "202612010900_changelist.doc.deprecated.md",
        "202612010100_changelist.doc.deprecated.2.md",
        "202611010100_changelist.doc.deprecated.3.md",
    ]);
    assert_eq!(order(ClKind::Src), [
        "202612020000_changelist.src.deprecated.md"
    ]);
}

/// The next number of a kind is one past the highest of that kind in the round, whatever the ids
/// of the changelists that hold it, whatever their other statuses, and the other kind's numbers
/// count for nothing.
#[test]
fn the_next_number_is_one_past_the_highest_of_its_kind_whatever_the_ids() {
    let next = |names: &[&str], kind| {
        let (_, cls) = reads(names);
        next_deprecation_no(&cls, kind).map(|no| no.get())
    };
    // None of the kind yet: the first, which has no number in its name.
    assert_eq!(next(&[], ClKind::Doc), Some(1));
    assert_eq!(
        next(
            &["202612010900_changelist.doc.md", "202612010900_changelist.doc.lock.md"],
            ClKind::Doc
        ),
        Some(1)
    );
    // The first exists: the second.
    assert_eq!(
        next(&["202612010900_changelist.doc.deprecated.md"], ClKind::Doc),
        Some(2)
    );
    // The highest of the kind decides, under another id and whatever its place in the listing.
    assert_eq!(
        next(
            &[
                "202612010900_changelist.doc.deprecated.md",
                "202611010100_changelist.doc.deprecated.7.md",
                "202612030000_changelist.doc.deprecated.3.md",
            ],
            ClKind::Doc
        ),
        Some(8)
    );
    // The other kind's numbers are not counted.
    assert_eq!(
        next(
            &["202612010900_changelist.src.deprecated.5.md"],
            ClKind::Doc
        ),
        Some(1)
    );
    assert_eq!(
        next(
            &["202612010900_changelist.src.deprecated.5.md"],
            ClKind::Src
        ),
        Some(6)
    );
    // Numbers spent: none.
    assert_eq!(
        next(
            &["202612010900_changelist.doc.deprecated.4294967295.md"],
            ClKind::Doc
        ),
        None
    );
}
