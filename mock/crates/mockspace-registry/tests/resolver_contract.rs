//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! The resolver held to the contract every resolver is held to, from outside the crate, and each
//! law shown refusing a resolver that is the resolver but for the one change that breaks it.

use std::collections::BTreeMap;

use mockspace_registry::resolver::contract::{self, OneResolver, ResolverFixture};
use mockspace_registry::resolver::{Citing, Miss, PlainIds, Resolve, Resolver, Target};
use mockspace_registry::typed::{Closed, Origin, Refusal, Registry, Resolved, RowRef, Value};

type Fields = BTreeMap<String, Value<Resolved>>;
type Found<'r> = Result<Target<'r>, Miss>;

#[test]
fn the_resolver_keeps_every_law() {
    let report = contract::suite(&OneResolver).unwrap_or_else(|e| panic!("{e}"));
    assert_eq!(report.ran.len(), 10, "{report:?}");
}

/// The one change a planted resolver makes to the resolver's answers.
#[derive(Clone, Copy, Default)]
struct Change {
    resolve: Option<for<'r> fn(&Resolver<'r>, &Origin, &str, Found<'r>) -> Found<'r>>,
    answer: Option<
        for<'r> fn(RowRef<'r>, Result<Fields, Vec<Refusal>>) -> Result<Fields, Vec<Refusal>>,
    >,
    rule:    Option<PlainIds>,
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
        rule: PlainIds,
        roots: &[&str],
    ) -> Made<'r> {
        Made {
            inner:  Resolver::new(registry, own, self.0.rule.unwrap_or(rule), roots),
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

/// An id is a path of the standard, so a resolver that folds what the standard refuses into a
/// name answers what is no id.
#[test]
fn the_law_that_an_id_is_a_path_of_the_standard_refuses_a_resolver_folding_bad_names() {
    refuses(
        contract::id_is_a_path,
        Change {
            resolve: Some(|r, from, text, found| {
                match found {
                    Err(Miss::NotAnId(_)) => {
                        r.resolve(from, &text.to_lowercase().replace('-', "_"))
                    },
                    other => other,
                }
            }),
            ..Change::default()
        },
        "where no id is owed",
    );
}

/// An id answers one row, so a resolver that answers a withheld id, a second row of one id, with
/// the row of the same key in another space is refused.
#[test]
fn the_law_that_an_id_answers_one_row_refuses_a_resolver_standing_in_for_a_second_row_of_one_id() {
    refuses(
        contract::one_row,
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
        },
        "where withheld is owed",
    );
}

/// A plain id means the space the rule names, so a resolver reading every plain id in the space
/// doing the reading, whatever the rule, is refused.
#[test]
fn the_law_that_a_plain_id_means_the_space_the_rule_names_refuses_a_resolver_ignoring_the_rule() {
    refuses(
        contract::plain_rule,
        Change {
            rule: Some(PlainIds::WhereRead),
            ..Change::default()
        },
        "`note::a` from Named",
    );
}

/// A reference into another space carries that space's name, so a resolver finding a plain id's
/// row in any space is refused.
#[test]
fn the_law_that_a_reference_into_another_space_carries_its_name_refuses_a_resolver_searching_every_space()
 {
    refuses(
        contract::prefix,
        Change {
            resolve: Some(|r, _, text, found| {
                match found {
                    Err(Miss::NoRow(id)) => {
                        let names: Vec<&str> = text.split("::").collect();
                        anywhere(r, names[0], &names[1 ..].join("::"))
                            .map(Target::Row)
                            .ok_or(Miss::NoRow(id))
                    },
                    other => other,
                }
            }),
            ..Change::default()
        },
        "where no row is owed",
    );
}

/// Nothing a space read by another writes reaches another space, so a resolver that reads a
/// crossing reference as the reading space would is refused.
#[test]
fn the_law_that_nothing_reaches_up_or_across_refuses_a_resolver_letting_a_space_cross() {
    refuses(
        contract::downward,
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
        },
        "where crossing spaces is owed",
    );
}

/// A space is named once and never like a kind or a root, so a resolver that refuses nothing of
/// its spaces is refused.
#[test]
fn the_law_that_a_space_is_named_once_refuses_a_resolver_that_says_nothing_of_its_spaces() {
    refuses(
        contract::named_once,
        Change {
            quiet: true,
            ..Change::default()
        },
        "among the refusals",
    );
}

/// After a kind come a key and at most one field, so a resolver taking the first of several names
/// after a key as a field is refused.
#[test]
fn the_law_that_a_key_takes_at_most_one_field_refuses_a_resolver_dropping_the_names_after_it() {
    refuses(
        contract::key_then_field,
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
        },
        "where no field is owed",
    );
}

/// An id does not depend on the file that holds its row, so a resolver that answers no row held
/// in a file under a directory is refused.
#[test]
fn the_law_that_an_id_does_not_depend_on_its_file_refuses_a_resolver_reading_the_directory() {
    refuses(
        contract::no_file,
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
        },
        "in one layout",
    );
}

/// `refsto` lists exactly the rows citing a row through every relation field, so a resolver
/// leaving out the citations in a `ref` field is refused.
#[test]
fn the_law_that_refsto_lists_every_citing_row_refuses_a_resolver_skipping_ref_fields() {
    refuses(
        contract::citing,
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
        },
        "refsto(note::b)",
    );
}

/// An expression answers a value of its field's type, so a resolver that passes an answer of the
/// wrong type over as no field is refused.
#[test]
fn the_law_that_an_expression_answers_its_fields_type_refuses_a_resolver_passing_a_wrong_type() {
    refuses(
        contract::answers,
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
        },
        "`answer-of-wrong-type` is owed",
    );
}
