//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! The resolver held to the contract every resolver is held to, from outside the crate, and each
//! law shown refusing a resolver that is the resolver but for the one change that breaks it.

/// Takes the machine's git environment out of this process before `main`.
#[path = "../../../../tests/common/ambient.rs"]
mod ambient;

use std::collections::BTreeMap;

use mockspace_registry::resolver::contract::{self, OneResolver, ResolverFixture};
use mockspace_registry::resolver::{Citing, Miss, Resolve, Resolver, Target};
use mockspace_registry::typed::{Closed, Origin, Refusal, Registry, Resolved, RowRef, Value};

type Fields = BTreeMap<String, Value<Resolved>>;
type Found<'r> = Result<Target<'r>, Miss>;

#[test]
fn the_resolver_keeps_every_law() {
    let report = contract::suite(&OneResolver).unwrap_or_else(|e| panic!("{e}"));
    assert_eq!(report.ran.len(), 10, "{report:?}");
}

/// What the resolver answers for a row it read.
type Read = Result<Fields, Vec<Refusal>>;

/// A change of what a text resolves to.
type ChangeFound = for<'r> fn(&Resolver<'r>, &Origin, &str, Found<'r>) -> Found<'r>;

/// A change of what a row reads as.
type ChangeRead = for<'r> fn(RowRef<'r>, Read) -> Read;

/// The one change a planted resolver makes to the resolver's answers.
#[derive(Clone, Copy, Default)]
struct Change {
    resolve: Option<ChangeFound>,
    answer:  Option<ChangeRead>,
    quiet:   bool,
}

struct Planted(Change);

struct Made<'r> {
    inner:  Resolver<'r>,
    change: Change,
}

impl ResolverFixture for Planted {
    type Made<'r> = Made<'r>;

    fn make<'r>(
        &self,
        registry: &'r Registry<Closed>,
        own: Option<&str>,
        roots: &[&str],
    ) -> Made<'r> {
        Made {
            inner:  Resolver::new(registry, own, roots),
            change: self.0,
        }
    }
}

impl<'r> Resolve<'r> for Made<'r> {
    fn resolve(&self, from: &Origin, text: &str) -> Found<'r> {
        let found = self.inner.resolve(from, text);
        match self.change.resolve {
            Some(change) => change(&self.inner, from, text, found),
            None => found,
        }
    }

    fn answer(&self, row: RowRef<'r>) -> Result<Fields, Vec<Refusal>> {
        let answered = self.inner.answer(row);
        match self.change.answer {
            Some(change) => change(row, answered),
            None => answered,
        }
    }

    fn refusals(&self) -> &[Refusal] {
        if self.change.quiet { &[] } else { self.inner.refusals() }
    }
}

/// `law` refuses the planted resolver, and its refusal says `what`.
fn refuses(law: fn(&Planted) -> Result<(), String>, change: Change, what: &str) {
    match law(&Planted(change)) {
        Ok(()) => panic!("the law passed a resolver that breaks it"),
        Err(e) => assert!(e.contains(what), "refused for another reason: {e}"),
    }
}

/// The first row of `kind` and `key` in any space, as a resolver reading every space would find.
fn anywhere<'r>(r: &Resolver<'r>, kind: &str, key: &str) -> Option<RowRef<'r>> {
    r.registry()
        .rows()
        .find(|row| row.id().kind() == kind && row.id().key() == key)
}

/// A resolver folding what the standard refuses into a name, so it answers what is no id.
fn folds_bad_names() -> Change {
    Change {
        resolve: Some(|r, from, text, found| {
            match found {
                Err(Miss::NotAnId(_)) => r.resolve(from, &text.to_lowercase().replace('-', "_")),
                other => other,
            }
        }),
        ..Change::default()
    }
}

/// A resolver answering a withheld id, a second row of one id, with the row of the same key in
/// another space.
fn stands_in_for_a_withheld_id() -> Change {
    Change {
        resolve: Some(|r, _, _, found| {
            match found {
                Err(Miss::Withheld(id)) => {
                    anywhere(r, id.kind(), id.key())
                        .map(Target::Row)
                        .ok_or(Miss::Withheld(id))
                },
                other => other,
            }
        }),
        ..Change::default()
    }
}

/// A resolver reading a plain id written in a space read by another in the space reading it.
fn reads_a_plain_id_where_it_is_read() -> Change {
    Change {
        resolve: Some(|r, from, text, found| {
            let first = text.split("::").next().unwrap_or_default();
            let plain = !text.starts_with("refsto(") && r.spaces().named(first).is_none();
            if plain && matches!(from, Origin::Named(_)) {
                r.resolve(&Origin::Own, text)
            } else {
                found
            }
        }),
        ..Change::default()
    }
}

/// A resolver finding a plain id written in the space the registry is of in any space it read.
fn searches_every_space() -> Change {
    Change {
        resolve: Some(|r, from, text, found| {
            match found {
                Err(Miss::NoRow(id)) if *from == Origin::Own => {
                    let names: Vec<&str> = text.split("::").collect();
                    anywhere(r, names[0], &names[1 ..].join("::"))
                        .map(Target::Row)
                        .ok_or(Miss::NoRow(id))
                },
                other => other,
            }
        }),
        ..Change::default()
    }
}

/// A resolver reading a crossing reference as the space the registry is of would.
fn lets_a_space_cross() -> Change {
    Change {
        resolve: Some(|r, _, text, found| {
            match found {
                Err(Miss::CrossesSpaces {
                    ..
                }) => r.resolve(&Origin::Own, text),
                other => other,
            }
        }),
        ..Change::default()
    }
}

/// A resolver that refuses nothing of its spaces.
fn says_nothing_of_its_spaces() -> Change {
    Change {
        quiet: true,
        ..Change::default()
    }
}

/// A resolver taking the first of several names after a key as a field.
fn drops_the_names_after_a_field() -> Change {
    Change {
        resolve: Some(|r, from, _, found| {
            match found {
                Err(Miss::NoField {
                    row,
                    field,
                }) if field.contains("::") => {
                    let first = field.split("::").next().unwrap_or_default().to_string();
                    r.registry()
                        .row_of(from, row.kind(), row.key())
                        .map(|found| Target::Field(found, first))
                        .ok_or(Miss::NoField {
                            row,
                            field,
                        })
                },
                other => other,
            }
        }),
        ..Change::default()
    }
}

/// A resolver that answers no row held in a file under a directory.
fn reads_the_directory() -> Change {
    Change {
        resolve: Some(|_, _, text, found| {
            match found {
                Ok(Target::Row(row)) if row.place().file().matches('/').count() > 1 => {
                    Err(Miss::NoRow(text.to_string()))
                },
                other => other,
            }
        }),
        ..Change::default()
    }
}

/// A resolver leaving out the citations in a `ref` field.
fn skips_ref_fields() -> Change {
    Change {
        resolve: Some(|_, _, _, found| {
            match found {
                Ok(Target::Citing(all)) => {
                    Ok(Target::Citing(
                        all.into_iter()
                            .filter(|c: &Citing<'_>| c.field != "rel")
                            .collect(),
                    ))
                },
                other => other,
            }
        }),
        ..Change::default()
    }
}

/// A resolver passing an answer of the wrong type over as no field.
fn passes_a_wrong_type() -> Change {
    Change {
        answer: Some(|_, answered| {
            match answered {
                Err(why) if why.iter().all(|w| w.kind() == "answer-of-wrong-type") => {
                    Ok(Fields::new())
                },
                other => other,
            }
        }),
        ..Change::default()
    }
}

/// A resolver passing an answer that breaks its field's bounds over as no field.
fn ignores_a_fields_bounds() -> Change {
    Change {
        answer: Some(|_, answered| {
            match answered {
                Err(why) if why.iter().all(|w| w.kind() == "value-out-of-bounds") => {
                    Ok(Fields::new())
                },
                other => other,
            }
        }),
        ..Change::default()
    }
}

/// A resolver answering into fields of only some scalar types: it drops every moment and span.
fn answers_only_some_scalars() -> Change {
    Change {
        answer: Some(|_, answered| {
            answered.map(|fields| {
                fields
                    .into_iter()
                    .filter(|(_, v)| {
                        !matches!(
                            v,
                            Value::Date(_) | Value::Time(_) | Value::Datetime(_) | Value::Span(_)
                        )
                    })
                    .collect()
            })
        }),
        ..Change::default()
    }
}

#[test]
fn the_law_that_an_id_is_a_path_of_the_standard_refuses_a_resolver_folding_bad_names() {
    refuses(
        contract::id_is_a_path,
        folds_bad_names(),
        "where no id is owed",
    );
}

#[test]
fn the_law_that_an_id_answers_one_row_refuses_a_resolver_standing_in_for_a_second_row_of_one_id() {
    refuses(
        contract::one_row,
        stands_in_for_a_withheld_id(),
        "where withheld is owed",
    );
}

#[test]
fn the_law_that_a_plain_id_means_the_space_it_is_written_in_refuses_a_resolver_reading_it_where_read()
 {
    refuses(
        contract::plain_rule,
        reads_a_plain_id_where_it_is_read(),
        "`note::a` from Named",
    );
}

#[test]
fn the_law_that_a_reference_into_another_space_carries_its_name_refuses_a_resolver_searching_every_space()
 {
    refuses(
        contract::prefix,
        searches_every_space(),
        "where no row is owed",
    );
}

#[test]
fn the_law_that_nothing_reaches_up_or_across_refuses_a_resolver_letting_a_space_cross() {
    refuses(
        contract::downward,
        lets_a_space_cross(),
        "where crossing spaces is owed",
    );
}

#[test]
fn the_law_that_a_space_is_named_once_refuses_a_resolver_that_says_nothing_of_its_spaces() {
    refuses(
        contract::named_once,
        says_nothing_of_its_spaces(),
        "among the refusals",
    );
}

#[test]
fn the_law_that_a_key_takes_at_most_one_field_refuses_a_resolver_dropping_the_names_after_it() {
    refuses(
        contract::key_then_field,
        drops_the_names_after_a_field(),
        "where no field is owed",
    );
}

#[test]
fn the_law_that_an_id_does_not_depend_on_its_file_refuses_a_resolver_reading_the_directory() {
    refuses(contract::no_file, reads_the_directory(), "in one layout");
}

#[test]
fn the_law_that_refsto_lists_every_citing_row_refuses_a_resolver_skipping_ref_fields() {
    refuses(contract::citing, skips_ref_fields(), "refsto(note::b)");
}

#[test]
fn the_law_that_an_expression_answers_its_fields_type_refuses_a_resolver_passing_a_wrong_type() {
    refuses(
        contract::answers,
        passes_a_wrong_type(),
        "`answer-of-wrong-type` is owed",
    );
}

#[test]
fn the_law_that_an_expression_answers_its_fields_bounds_refuses_a_resolver_ignoring_them() {
    refuses(
        contract::answers,
        ignores_a_fields_bounds(),
        "`value-out-of-bounds` is owed",
    );
}

#[test]
fn the_law_that_an_expression_answers_every_scalar_refuses_a_resolver_answering_only_some() {
    refuses(contract::answers, answers_only_some_scalars(), "a `date`");
}

/// Every plant, what it does, and the laws that refuse it by their number. A plant is refused by
/// its own law; the plant of law 3 by law 5 too, since a plain id read in the space reading it is
/// a reach upward, which law 5 refuses over every text of a space read by another. The plants of
/// laws 1 and 7 are refused by law 5 too, since a text the standard refuses and a key followed by two
/// names are among the texts law 5 reads
/// from a space read by another, and it holds each to its own miss.
fn plants() -> Vec<(&'static str, Change, &'static [usize])> {
    vec![
        ("folds bad names", folds_bad_names(), &[1, 5]),
        (
            "stands in for a withheld id",
            stands_in_for_a_withheld_id(),
            &[2],
        ),
        (
            "reads a plain id where it is read",
            reads_a_plain_id_where_it_is_read(),
            &[3, 5],
        ),
        ("searches every space", searches_every_space(), &[4]),
        ("lets a space cross", lets_a_space_cross(), &[5]),
        (
            "says nothing of its spaces",
            says_nothing_of_its_spaces(),
            &[6],
        ),
        (
            "drops the names after a field",
            drops_the_names_after_a_field(),
            &[5, 7],
        ),
        ("reads the directory", reads_the_directory(), &[8]),
        ("skips ref fields", skips_ref_fields(), &[9]),
        ("passes a wrong type", passes_a_wrong_type(), &[10]),
        ("ignores a field's bounds", ignores_a_fields_bounds(), &[10]),
        ("answers only some scalars", answers_only_some_scalars(), &[
            10,
        ]),
    ]
}

#[test]
fn every_plant_is_refused_by_exactly_the_laws_named_for_it_and_passed_by_the_rest() {
    let laws = contract::laws::<Planted>();
    let planted: std::collections::BTreeSet<usize> = plants()
        .iter()
        .flat_map(|(_, _, want)| want.iter().copied())
        .collect();
    assert_eq!(
        planted,
        (1 ..= laws.len()).collect(),
        "a plant for every law"
    );
    for (what, change, want) in plants() {
        let refusing: Vec<usize> = laws
            .iter()
            .enumerate()
            .filter(|(_, (_, law))| law(&Planted(change)).is_err())
            .map(|(at, _)| at + 1)
            .collect();
        assert_eq!(refusing, want, "the laws refusing the plant that {what}");
    }
}
