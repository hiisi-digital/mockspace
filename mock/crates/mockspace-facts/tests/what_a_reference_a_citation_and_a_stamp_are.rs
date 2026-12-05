//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! What each kind of fact reads out of a value: references by shape and by field, citations by
//! prefix and by root, stamped names by form, and the keys and values of the rows themselves.

#[path = "../../../../tests/common/ambient.rs"]
mod ambient;

#[path = "common/lines.rs"]
mod helper_lines;

#[path = "common/run.rs"]
mod helper_run;

#[path = "common/write.rs"]
mod helper_write;

use helper_lines::lines;
use helper_write::write;
use mockspace_facts::{DEFAULT_FORMS, Inlined, first_form, inline, stamp_len};
use mockspace_manifest::scratch;

fn one(rows: &str, cfg: &str) -> Vec<String> {
    let tmp = scratch::tempdir().unwrap();
    write(tmp.path(), "reg/a.toml", rows);
    write(
        tmp.path(),
        "mock/research/202611011713_renderer-roadmap.md",
        "x",
    );
    write(tmp.path(), "mock/research/t_dir/inner.md", "x");
    write(tmp.path(), "mock/research/twin.md", "x");
    write(tmp.path(), "mock/research/twin/readme.md", "x");
    write(tmp.path(), "mock/research/dup-name/x.md", "x");
    write(tmp.path(), "mock/research/dup_name/x.md", "x");
    lines(
        tmp.path(),
        &format!(
            "{cfg}\n[[source]]\nunder = \"reg\"\n[[root]]\nname = \"mock\"\nunder = \"mock\"\n"
        ),
    )
}

fn has(all: &[String], start: &str) -> bool {
    all.iter().any(|l| l.starts_with(start))
}

#[test]
fn a_hyphenated_space_and_its_underscored_spelling_are_one_space() {
    let all = one(
        "[[ikiuni-renderer]]\nid = \"x\"\n\n[[k]]\nid = \"y\"\nrelated = [\"ikiuni_renderer::x\", \"ikiuni-renderer::x\", \"ikiuni_renderer::z\"]\n",
        "",
    );
    let resolved = all
        .iter()
        .filter(|l| l.starts_with("reference\tk::y::related\t") && l.contains("state=resolved"))
        .count();
    assert_eq!(resolved, 2, "{all:?}");
    assert!(all.iter().any(|l| {
        l.starts_with("reference\tk::y::related\tikiuni_renderer::z") && l.contains("state=dead")
    }));
}

#[test]
fn a_reference_into_a_space_the_run_does_not_read_is_foreign_and_not_dead() {
    let all = one("[[k]]\nid = \"y\"\nrelated = [\"ikiuni::x\"]\n", "");
    assert!(
        has(
            &all,
            "reference\tk::y::related\tikiuni::x\tto=ikiuni::x\tstate=foreign"
        ),
        "{all:?}"
    );
}

#[test]
fn a_plain_word_is_a_reference_only_in_a_field_the_config_names() {
    let rows = "[[k]]\nid = \"y\"\nkind = \"y\"\nneeds = \"y\"\n";
    let named = one(rows, "reference_fields = [\"needs\"]\n");
    assert!(has(&named, "reference\tk::y::needs\ty\t"));
    assert!(!has(&named, "reference\tk::y::kind"));
    let unnamed = one(rows, "");
    assert!(!unnamed.iter().any(|l| l.starts_with("reference\t")));
}

#[test]
fn a_plain_id_in_two_spaces_is_ambiguous_and_in_one_is_resolved() {
    let all = one(
        "[[a]]\nid = \"same\"\n\n[[b]]\nid = \"same\"\n\n[[b]]\nid = \"only_b\"\n\n[[k]]\nid = \"y\"\nneeds = [\"same\", \"only_b\"]\n",
        "reference_fields = [\"needs\"]\n",
    );
    assert!(
        has(
            &all,
            "reference\tk::y::needs\tsame\tto=a::same\tstate=ambiguous"
        ),
        "{all:?}"
    );
    assert!(
        has(
            &all,
            "reference\tk::y::needs\tonly_b\tto=b::only_b\tstate=resolved"
        ),
        "{all:?}"
    );
}

#[test]
fn a_row_id_that_is_a_path_of_names_is_reached_by_the_rest_of_the_reference() {
    let all = one(
        "[[tenet]]\nid = \"a::b\"\n\n[[k]]\nid = \"y\"\nrelated = [\"tenet::a::b\", \"tenet::a\"]\n",
        "",
    );
    assert!(
        has(
            &all,
            "reference\tk::y::related\ttenet::a::b\tto=tenet::a::b\tstate=resolved"
        ),
        "{all:?}"
    );
    assert!(
        has(
            &all,
            "reference\tk::y::related\ttenet::a\tto=tenet::a\tstate=dead"
        ),
        "{all:?}"
    );
}

#[test]
fn a_rooted_reference_is_followed_name_by_name_through_the_fold() {
    let all = one(
        "[[k]]\nid = \"y\"\nrelated = [\"mock::research::t202611011713_renderer_roadmap::heading\", \"mock::research::t_dir::inner\", \"mock::research::nope\", \"mock::research::twin\", \"mock::research::dup_name::x\"]\n",
        "",
    );
    assert!(
        has(
            &all,
            "citation\tk::y::related\tmock::research::t202611011713_renderer_roadmap::heading\tstate=exists\tanchor=heading"
        ),
        "{all:?}"
    );
    assert!(
        has(
            &all,
            "citation\tk::y::related\tmock::research::t_dir::inner\tstate=exists"
        ),
        "{all:?}"
    );
    assert!(
        has(
            &all,
            "citation\tk::y::related\tmock::research::nope\tstate=missing"
        ),
        "{all:?}"
    );
    // `twin` is a file and a directory of one folded name: the last name is ambiguous.
    assert!(
        has(
            &all,
            "citation\tk::y::related\tmock::research::twin\tstate=ambiguous"
        ),
        "{all:?}"
    );
    // `dup-name` and `dup_name` fold to one name.
    assert!(
        has(
            &all,
            "citation\tk::y::related\tmock::research::dup_name::x\tstate=ambiguous"
        ),
        "{all:?}"
    );
}

#[test]
fn a_path_carries_its_line_apart_from_itself() {
    let all = one(
        "[[k]]\nid = \"y\"\nwhat = \"at mock/research/t_dir/inner.md:12-15, and mock/research/t_dir/inner.md.\"\ndoc = \"mock/research/t_dir/inner.md:7\"\n",
        "citation_prefixes = [\"mock/research/\"]\ncitation_fields = [\"doc\"]\n",
    );
    assert!(
        has(
            &all,
            "citation\tk::y::what\tmock/research/t_dir/inner.md\tstate=exists\tline=12-15"
        ),
        "{all:?}"
    );
    assert!(
        has(
            &all,
            "citation\tk::y::what\tmock/research/t_dir/inner.md\tstate=exists\t"
        ) && all
            .iter()
            .filter(|l| l.starts_with("citation\tk::y::what"))
            .count()
            == 2
    );
    assert!(
        has(
            &all,
            "citation\tk::y::doc\tmock/research/t_dir/inner.md\tstate=exists\tline=7"
        ),
        "{all:?}"
    );
}

#[test]
fn a_prefix_inside_a_longer_path_is_not_a_citation() {
    let all = one(
        "[[k]]\nid = \"y\"\nwhat = \"see other/mock/research/t_dir/inner.md\"\n",
        "citation_prefixes = [\"mock/research/\"]\n",
    );
    assert!(!all.iter().any(|l| l.starts_with("citation\t")), "{all:?}");
}

#[test]
fn a_stamped_name_is_found_where_it_is_written_and_carries_its_fold() {
    let all = one(
        "[[k]]\nid = \"202612050954-h2ot_round\"\nwhat = \"the 202611011713_renderer-roadmap.md note and t202611011713_x and 2026-11-04-late\"\n",
        "",
    );
    assert!(
        has(
            &all,
            "stamp\tk::202612050954-h2ot_round\t202612050954-h2ot_round\tform=1\trest=round\tfolded=t202612050954_h2ot_round"
        ),
        "{all:?}"
    );
    assert!(
        has(
            &all,
            "stamp\tk::202612050954-h2ot_round::what\t202611011713_renderer-roadmap\tform=3\trest=renderer-roadmap\tfolded=t202611011713_renderer_roadmap"
        ),
        "{all:?}"
    );
    assert!(
        has(
            &all,
            "stamp\tk::202612050954-h2ot_round::what\tt202611011713_x\tform=13\t"
        ),
        "{all:?}"
    );
    assert!(
        has(
            &all,
            "stamp\tk::202612050954-h2ot_round::what\t2026-11-04-late\tform=5\t"
        ),
        "{all:?}"
    );
}

#[test]
fn a_stamp_form_takes_a_name_it_opens_and_no_other() {
    let forms: Vec<String> = DEFAULT_FORMS.iter().map(|f| (*f).to_string()).collect();
    assert_eq!(first_form(&forms, "202611011713_a"), Some((3, 13)));
    assert_eq!(first_form(&forms, "202611011713"), Some((11, 12)));
    assert_eq!(first_form(&forms, "20261101171"), None);
    assert_eq!(first_form(&forms, "2026110117131"), None);
    assert_eq!(first_form(&forms, "20261101171355"), Some((10, 14)));
    assert_eq!(first_form(&forms, "202611011713559"), None);
    assert_eq!(first_form(&forms, "202612050954-h2ot"), Some((4, 13)));
    assert_eq!(first_form(&forms, "the-202611011713"), None);
    assert_eq!(stamp_len("NNNN-NN-NN$", "2026-11-04"), Some(10));
    assert_eq!(stamp_len("NNNN-NN-NN$", "2026-11-04-x"), None);
}

#[test]
fn the_first_form_that_matches_wins_in_the_order_the_config_gives() {
    let tmp = scratch::tempdir().unwrap();
    write(tmp.path(), "a.toml", "[[k]]\nid = \"20261101_x\"\n");
    let long_first = lines(tmp.path(), "stamp_forms = [\"NNNNNNNN_\", \"NNNNNNNN\"]\n");
    assert!(
        long_first.iter().any(|l| l.contains("form=1\trest=x")),
        "{long_first:?}"
    );
    let short_first = lines(tmp.path(), "stamp_forms = [\"NNNNNNNN\", \"NNNNNNNN_\"]\n");
    assert!(
        short_first.iter().any(|l| l.contains("form=1\trest=_x")),
        "{short_first:?}"
    );
    let none = lines(tmp.path(), "stamp_forms = []\n");
    assert!(!none.iter().any(|l| l.starts_with("stamp\t")));
}

#[test]
fn a_row_with_no_identity_is_named_by_a_digest_of_its_fields() {
    let a = one("[[move]]\nticket = \"t\"\nto = \"done\"\n", "");
    let b = one("[[move]]\nto = \"done\"\nticket = \"t\"\n", "");
    let key = |all: &[String]| all.iter().find(|l| l.starts_with("row\tmove::~")).cloned();
    assert!(key(&a).is_some(), "{a:?}");
    assert!(key(&a).unwrap().starts_with("row\tmove::~"));
    assert_ne!(
        key(&a),
        key(&b),
        "the order of the fields is part of what the row says"
    );
    assert!(!a.iter().any(|l| l.starts_with("id\tmove::")));
}

#[test]
fn two_rows_written_alike_print_an_equal_pair_of_lines() {
    let all = one("[[k]]\nid = \"a\"\n\n[[k]]\nid = \"a\"\n", "");
    assert_eq!(
        all.iter().filter(|l| l.as_str() == "row\tk::a\t1").count(),
        2
    );
}

#[test]
fn a_long_value_is_its_length_and_a_digest_and_a_short_one_is_whole() {
    let long = "x".repeat(200);
    let all = one(
        &format!("[[k]]\nid = \"a\"\nshort = \"hello\"\nlong = \"{long}\"\n"),
        "",
    );
    assert!(all.contains(&"field\tk::a::short\thello".to_string()));
    let line = all
        .iter()
        .find(|l| l.starts_with("field\tk::a::long\t"))
        .unwrap();
    assert!(
        line.contains("\tdigest=sha256") && line.ends_with("\tlen=200"),
        "{line}"
    );
    assert_eq!(inline(&long, 200), Inlined::Whole(long.clone()));
    assert_ne!(inline(&long, 199), inline(&format!("{long}y"), 199));
    let other = format!("{}y", &long[1 ..]);
    assert_ne!(inline(&long, 10), inline(&other, 10));
}

#[test]
fn every_kind_of_value_is_a_field_fact() {
    let all = one(
        "[[k]]\nid = \"a\"\nn = 3\nf = 1.5\nb = true\nd = 2026-11-04T10:00:00Z\nl = [\"x\", 2]\nt = { p = \"q\" }\n",
        "",
    );
    for want in [
        "field\tk::a::n\t3\ttype=integer",
        "field\tk::a::f\t1.5\ttype=float",
        "field\tk::a::b\ttrue\ttype=boolean",
        "field\tk::a::d\t2026-11-04T10:00:00Z\ttype=datetime",
        "field\tk::a::l\t[\"x\", 2]\ttype=array",
        "field\tk::a::t\t{p = \"q\"}\ttype=table",
    ] {
        assert!(all.contains(&want.to_string()), "{want} not in {all:?}");
    }
    assert!(all.contains(&"row\tk::a\t7".to_string()));
}

#[test]
fn a_space_in_to_is_written_folded_whichever_spelling_was_read_first() {
    let write_tree = |first: &str, second: &str| {
        let tmp = scratch::tempdir().unwrap();
        write(
            tmp.path(),
            "reg/a.toml",
            &format!("[[{first}]]\nid = \"x\"\n"),
        );
        write(
            tmp.path(),
            "reg/b.toml",
            &format!("[[{second}]]\nid = \"y\"\n"),
        );
        write(
            tmp.path(),
            "reg/c.toml",
            "[[k]]\nid = \"z\"\nneeds = \"x\"\nrelated = [\"ikiuni-renderer::y\"]\n",
        );
        lines(
            tmp.path(),
            "reference_fields = [\"needs\"]\n[[source]]\nunder = \"reg\"\n",
        )
    };
    let hyphen_first = write_tree("ikiuni-renderer", "ikiuni_renderer");
    let underscore_first = write_tree("ikiuni_renderer", "ikiuni-renderer");
    assert_eq!(
        hyphen_first
            .iter()
            .filter(|l| l.starts_with("reference\t"))
            .collect::<Vec<_>>(),
        underscore_first
            .iter()
            .filter(|l| l.starts_with("reference\t"))
            .collect::<Vec<_>>()
    );
    assert!(
        hyphen_first
            .iter()
            .any(|l| l.contains("to=ikiuni_renderer::x") && l.contains("state=resolved")),
        "{hyphen_first:?}"
    );
    assert!(
        hyphen_first
            .iter()
            .any(|l| l.contains("to=ikiuni_renderer::y") && l.contains("state=resolved")),
        "{hyphen_first:?}"
    );
}
