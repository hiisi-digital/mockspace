//! What the registry types, refuses, folds and judges, over planted cases each with its
//! control.

use sketch_one_registry_owns_its_kinds_and_its_rows::{contract, *};

fn kinds_of(layers: &[&str]) -> (Kinds, Vec<Refusal>) {
    let layers: Vec<Layer<'_>> = layers
        .iter()
        .enumerate()
        .map(|(i, t)| {
            Layer {
                label: ["one", "two", "three"][i],
                text:  t,
            }
        })
        .collect();
    Kinds::with_builtins(&layers)
}

fn read(kinds: Kinds, files: &[(&dyn Carrier, &str, &str)]) -> Registry<Closed> {
    let mut reg = Registry::new(kinds);
    for (c, path, text) in files {
        reg.gather(&Origin::Own, *c, path, text.as_bytes());
    }
    reg.close()
}

fn kinds_found(reg: &Registry<Closed>) -> Vec<&'static str> {
    reg.refusals().iter().map(Refusal::kind).collect()
}

#[test]
fn every_type_is_typed_and_projects_to_todays_text() {
    let reg = read(contract::kinds(), &[(
        &Table,
        "a.toml",
        &String::from_utf8(Table_write()).unwrap(),
    )]);
    assert!(reg.refusals().is_empty(), "{:?}", reg.refusals());
    let row = reg.row("every", "a::b").unwrap();
    let text = |f: &str| row.field(f).unwrap().text();
    assert!(matches!(row.field("f_integer"), Some(Value::Integer(7))));
    assert!(matches!(row.field("f_date"), Some(Value::Date(_))));
    assert!(matches!(row.field("f_time"), Some(Value::Time(_))));
    assert!(matches!(row.field("f_datetime"), Some(Value::Datetime(_))));
    assert!(matches!(row.field("f_span"), Some(Value::Span(_))));
    assert!(matches!(row.field("f_ref"), Some(Value::Ref(_))));
    assert!(matches!(row.field("f_other"), Some(Value::Row(_))));
    assert_eq!(text("f_date"), "2026-02-28");
    assert_eq!(text("f_datetime"), "2026-10-27T18:49:00Z");
    assert_eq!(text("f_integer_list"), "7, 7");
    assert_eq!(text("f_string"), "a {{ templated }} text");
}

#[allow(non_snake_case)]
fn Table_write() -> Vec<u8> {
    use contract::CarrierFixture;
    Table.write(&[contract::full()])
}

#[test]
fn a_bare_date_in_a_text_field_and_a_float_anywhere_are_the_wrong_type() {
    let reg = read(contract::kinds(), &[(
        &Table,
        "a.toml",
        "[[vocab]]\nid = \"x\"\nname = 2026-01-02\nwhat = 1.5\n",
    )]);
    assert_eq!(kinds_found(&reg), vec!["wrong-type", "wrong-type"]);
    let control = read(contract::kinds(), &[(
        &Table,
        "a.toml",
        "[[vocab]]\nid = \"x\"\nname = \"2026-01-02\"\nwhat = \"1.5\"\n",
    )]);
    assert!(control.refusals().is_empty());
}

#[test]
fn a_bad_row_is_refused_and_the_good_rows_of_its_file_stay() {
    let reg = read(contract::kinds(), &[(
        &Table,
        "a.toml",
        "[[vocab]]\nid = \"x\"\nname = \"X\"\nwhat = \"y\"\n\n[[vocab]]\nid = \"z\"\nname = \"Z\"\n",
    )]);
    assert!(reg.row("vocab", "x").is_some());
    assert!(reg.row("vocab", "z").is_none());
    assert_eq!(kinds_found(&reg), vec!["missing-field"]);
}

#[test]
fn a_top_level_key_that_is_no_array_of_tables_is_refused_by_name() {
    let reg = read(contract::kinds(), &[(
        &Table,
        "a.toml",
        "[vocab]\nid = \"x\"\n",
    )]);
    assert!(matches!(reg.refusals(), [Refusal::NotRows { name, .. }] if name == "vocab"));
}

#[test]
fn a_header_carries_a_field_named_kind() {
    let doc = "+++\n[vocab]\nid = \"mode\"\nkind = \"phase\"\nname = \"Mode\"\nwhat = \"one\"\n+++\nbody\n";
    let reg = read(contract::kinds(), &[(&Header, "doc.md", doc)]);
    let row = reg.row("vocab", "mode").unwrap();
    assert_eq!(
        row.field("kind").map(|v| v.text()),
        Some("phase".to_string())
    );
    assert_eq!(
        row.place().line(),
        2,
        "the line of the `[vocab]` table, counted from the `+++` line"
    );
}

#[test]
fn one_id_from_a_table_and_a_header_is_one_row_reported_with_both_places() {
    let doc = "+++\n[vocab]\nid = \"x\"\nname = \"X\"\nwhat = \"y\"\n+++\n";
    let reg = read(contract::kinds(), &[
        (
            &Table,
            "t.toml",
            "[[vocab]]\nid = \"x\"\nname = \"X\"\nwhat = \"y\"\n",
        ),
        (&Header, "d.md", doc),
    ]);
    assert!(matches!(reg.refusals(), [Refusal::DuplicateId { places, .. }] if places.len() == 2));
}

#[test]
fn one_key_from_two_repositories_is_two_rows() {
    let mut reg = Registry::new(contract::kinds());
    let row = b"[[vocab]]\nid = \"x\"\nname = \"X\"\nwhat = \"y\"\n";
    reg.gather(&Origin::Repo("arvo".into()), &Table, "a.toml", row);
    reg.gather(&Origin::Own, &Table, "a.toml", row);
    let reg = reg.close();
    assert!(reg.refusals().is_empty());
    assert_eq!(reg.rows().count(), 2);
}

#[test]
fn a_key_that_is_a_proper_prefix_of_another_of_its_kind_is_refused() {
    let rows = "[[vocab]]\nid = \"a\"\nname = \"A\"\nwhat = \"y\"\n[[vocab]]\nid = \"a::b\"\nname = \"B\"\nwhat = \"y\"\n";
    let reg = read(contract::kinds(), &[(&Table, "a.toml", rows)]);
    assert_eq!(kinds_found(&reg), vec!["id-is-a-branch"]);
    let control = "[[vocab]]\nid = \"a\"\nname = \"A\"\nwhat = \"y\"\n[[reference]]\nid = \"a::b\"\ntitle = \"B\"\n";
    assert!(
        read(contract::kinds(), &[(&Table, "a.toml", control)])
            .refusals()
            .is_empty()
    );
}

const TICKETS: &str = r#"
[[registry.namespace]]
key = "subject"

[[registry.namespace]]
key = "ticket"
path = "subject"

[[registry.namespace.field]]
name = "subject"
type = "subject"
required = true
"#;

#[test]
fn a_key_folds_into_the_fields_its_kind_names() {
    let (kinds, r) = kinds_of(&[TICKETS]);
    assert!(r.is_empty(), "{r:?}");
    let reg = read(kinds, &[(
        &Table,
        "a.toml",
        "[[subject]]\nid = \"engine\"\n[[ticket]]\nid = \"engine::allowed\"\n",
    )]);
    assert!(reg.refusals().is_empty(), "{:?}", reg.refusals());
    let t = reg.row("ticket", "engine::allowed").unwrap();
    assert_eq!(t.field("subject"), Some(&Value::Row("engine".into())));
}

#[test]
fn a_folded_field_written_and_a_key_with_no_reading_are_refused() {
    let (kinds, _) = kinds_of(&[TICKETS]);
    let reg = read(kinds, &[(
        &Table,
        "a.toml",
        "[[subject]]\nid = \"engine\"\n[[ticket]]\nid = \"engine::a\"\nsubject = \"engine\"\n[[ticket]]\nid = \"nothing::b\"\n",
    )]);
    assert_eq!(kinds_found(&reg), vec![
        "folded-field-written",
        "unfoldable-id"
    ]);
}

#[test]
fn a_whole_value_in_braces_is_an_expression_in_every_field_and_braces_in_text_are_text() {
    let rows = "[[every]]\nid = \"x\"\nneed = \"{{ reg::a::b }}\"\nf_string = \"see {{ reg::a }} and {{ reg::b }}\"\nf_integer = \"{{ reg::a::b }}\"\nf_date_list = \"{{ reg::a::* }}\"\nf_integer_list = [1, \"{{ reg::a::n }}\"]\n";
    let reg = read(contract::kinds(), &[(&Table, "a.toml", rows)]);
    assert!(reg.refusals().is_empty(), "{:?}", reg.refusals());
    let row = reg.row("every", "x").unwrap();
    assert!(
        matches!(row.field("need"), Some(Value::Expr(_))),
        "a whole value in braces in a `string` field"
    );
    assert!(
        matches!(row.field("f_string"), Some(Value::String(_))),
        "braces among other text are text"
    );
    assert_eq!(
        row.field("need").map(|v| v.text()),
        Some("{{ reg::a::b }}".to_string())
    );
    assert!(matches!(
        row.field("f_integer_list").and_then(|v| v.as_list()),
        Some([Value::Integer(1), Value::Expr(_)])
    ));
    assert!(matches!(row.field("f_integer"), Some(Value::Expr(_))));
    assert!(matches!(row.field("f_date_list"), Some(Value::Expr(_))));
}

#[test]
fn layers_fold_key_by_key_the_higher_over_the_lower_and_lists_appended() {
    let lower = "[[registry.namespace]]\nkey = \"t\"\n[[registry.namespace.field]]\nname = \"a\"\ntype = \"string\"\nrequired = true\nvalues = [\"x\"]\n";
    let higher = "[[registry.namespace]]\nkey = \"t\"\n[[registry.namespace.field]]\nname = \"a\"\nrequired = false\nvalues = [\"y\"]\n[[registry.namespace.field]]\nname = \"b\"\ntype = \"integer\"\n";
    let (kinds, r) = kinds_of(&[lower, higher]);
    assert!(r.is_empty(), "{r:?}");
    let t = kinds.get("t").unwrap();
    assert_eq!(
        t.fields.iter().map(|f| f.name.as_str()).collect::<Vec<_>>(),
        vec!["a", "b"]
    );
    assert!(!t.fields[0].required);
    assert_eq!(t.fields[0].values, vec!["x", "y"]);
    let (alone, _) = kinds_of(&[lower]);
    assert!(
        alone.get("t").unwrap().fields[0].required,
        "the control: the lower layer alone requires `a`"
    );
}

#[test]
fn a_project_layer_adds_to_a_shipped_kind_and_removes_nothing() {
    let (kinds, r) = kinds_of(&[
        "[[registry.namespace]]\nkey = \"vocab\"\n[[registry.namespace.field]]\nname = \"extra\"\ntype = \"string\"\n",
    ]);
    assert!(r.is_empty(), "{r:?}");
    let v = kinds.get("vocab").unwrap();
    assert!(v.field("extra").is_some() && v.field("what").is_some_and(|f| f.required));
}

#[test]
fn a_key_a_declaration_does_not_take_is_reported_by_name_and_the_kind_still_reads() {
    let (kinds, r) = kinds_of(&[
        "[[registry.namespace]]\nkey = \"t\"\nprefix = \"T\"\n[[registry.namespace.field]]\nname = \"a\"\ntype = \"string\"\nsize = 3\n",
    ]);
    let said: Vec<(&str, String)> = r.iter().map(|r| (r.kind(), format!("{r:?}"))).collect();
    assert_eq!(said.len(), 2, "{said:?}");
    assert!(said.iter().all(|(k, _)| *k == "unknown-config-key"));
    assert!(
        said[0].1.contains("prefix") && said[1].1.contains("size") && said[1].1.contains("\"a\""),
        "{said:?}"
    );
    assert!(
        kinds.get("t").is_some_and(|t| t.field("a").is_some()),
        "the kind is read with the key passed over"
    );
    let (_, control) = kinds_of(&["[[registry.namespace]]\nkey = \"t\"\nconsole_direct = true\n"]);
    assert!(control.is_empty(), "{control:?}");
}

#[test]
fn two_declarations_of_one_key_in_one_layer_are_refused() {
    let (_, r) =
        kinds_of(&["[[registry.namespace]]\nkey = \"t\"\n[[registry.namespace]]\nkey = \"t\"\n"]);
    assert_eq!(r.iter().map(Refusal::kind).collect::<Vec<_>>(), vec![
        "duplicate-namespace-key"
    ]);
}

#[test]
fn every_unfit_declaration_is_refused_when_the_kinds_are_read() {
    let cases = [
        ("name = \"a\"\ntype = \"string\"\nmin = 1", "a bound"),
        (
            "name = \"a\"\ntype = \"integer\"\nmin = 5\nmax = 1",
            "above",
        ),
        (
            "name = \"a\"\ntype = \"integer\"\nvalues = [\"x\"]",
            "no `integer`",
        ),
        (
            "name = \"a\"\ntype = \"date\"\nvalues = [\"2026-02-31\"]",
            "no `date`",
        ),
        ("name = \"id\"\ntype = \"string\"", "`id`"),
        ("name = \"a\"\ntype = \"strnig\"", "neither"),
        ("name = \"a\"", "no `type`"),
    ];
    for (field, said) in cases {
        let (_, r) = kinds_of(&[&format!(
            "[[registry.namespace]]\nkey = \"t\"\n[[registry.namespace.field]]\n{field}\n"
        )]);
        assert!(
            r.iter().any(|r| format!("{r:?}").contains(said)),
            "{field}: {r:?}"
        );
    }
    let (_, control) = kinds_of(&[
        "[[registry.namespace]]\nkey = \"t\"\n[[registry.namespace.field]]\nname = \"a\"\ntype = \"integer\"\nmin = 1\nmax = 5\nvalues = [\"2\"]\n",
    ]);
    assert!(control.is_empty(), "{control:?}");
}

#[test]
fn an_undeclared_kind_names_the_nearest_declared_one() {
    let reg = read(contract::kinds(), &[(
        &Table,
        "a.toml",
        "[[vocabb]]\nid = \"x\"\n",
    )]);
    assert!(
        matches!(reg.refusals(), [Refusal::UndeclaredKind { nearest: Some(n), .. }] if n == "vocab")
    );
}

/// A value for every key the declaration types take, as serde's derive lists them. A key
/// added to a type with no value here fails the test, so the list cannot fall behind.
fn sample(key: &str) -> &'static str {
    match key {
        "key" => "\"t\"",
        "title" | "description" | "visibility" => "\"x\"",
        "value_field" | "group_by" => "\"a\"",
        "console_direct" | "required" => "true",
        "path" => "\"o\"",
        "name" => "\"a\"",
        "type" => "\"integer\"",
        "values" => "[\"1\"]",
        "min" => "0",
        "max" => "5",
        "field" => "",
        other => panic!("no sample for the declaration key `{other}`"),
    }
}

#[test]
fn every_key_a_declaration_takes_is_read_and_folded() {
    use sketch_one_registry_owns_its_kinds_and_its_rows::decl::{FieldDecl, KindDecl, fields_of};
    let (kind_keys, field_keys) = (fields_of::<KindDecl>(), fields_of::<FieldDecl>());
    assert!(
        kind_keys.contains(&"console_direct") && field_keys.contains(&"type"),
        "{kind_keys:?} {field_keys:?}"
    );
    let mut text = String::from("[[registry.namespace]]\nkey = \"o\"\n[[registry.namespace]]\n");
    for k in kind_keys.iter().filter(|k| **k != "field") {
        text.push_str(&format!("{k} = {}\n", sample(k)));
    }
    text.push_str("[[registry.namespace.field]]\n");
    for k in field_keys {
        text.push_str(&format!("{k} = {}\n", sample(k)));
    }
    text.push_str("[[registry.namespace.field]]\nname = \"o\"\ntype = \"o\"\n");
    let (kinds, r) = kinds_of(&[&text]);
    assert!(r.is_empty(), "{r:?}");
    let t = kinds.get("t").unwrap();
    assert!(t.console_direct && t.fields[0].required && t.fields[0].max == Some(5));
    let over = "[[registry.namespace]]\nkey = \"t\"\nconsole_direct = false\n[[registry.namespace.field]]\nname = \"a\"\nmax = 3\nvalues = [\"1\", \"2\"]\n";
    let (folded, r) = kinds_of(&[&text, over]);
    assert!(r.is_empty(), "{r:?}");
    let t = folded.get("t").unwrap();
    assert!(!t.console_direct && t.fields[0].max == Some(3));
    assert_eq!(
        t.fields[0].values,
        vec!["1", "1", "2"],
        "the stack appends a list; nothing of the crate takes the second out"
    );
}

#[test]
fn a_refused_row_still_counts_for_the_rules_over_the_whole_set() {
    let rows = "[[vocab]]\nid = \"x\"\nname = \"X\"\nwhat = \"y\"\n[[vocab]]\nid = \"x\"\nname = 3\nwhat = \"y\"\n";
    let reg = read(contract::kinds(), &[(&Table, "a.toml", rows)]);
    assert_eq!(kinds_found(&reg), vec!["wrong-type", "duplicate-id"]);
    assert!(
        reg.row("vocab", "x").is_none(),
        "a duplicated id gives no row"
    );
    assert_eq!(reg.withheld().map(|i| i.key()).collect::<Vec<_>>(), vec![
        "x"
    ]);
    let (kinds, _) = kinds_of(&[
        "[[registry.namespace]]\nkey = \"subject\"\n[[registry.namespace.field]]\nname = \"n\"\ntype = \"integer\"\n",
        TICKETS,
    ]);
    let reg = read(kinds, &[(
        &Table,
        "a.toml",
        "[[subject]]\nid = \"engine\"\nn = \"bad\"\n[[ticket]]\nid = \"engine::allowed\"\n",
    )]);
    assert_eq!(
        kinds_found(&reg),
        vec!["wrong-type"],
        "the ticket folds through a subject refused for a field"
    );
    assert!(reg.row("ticket", "engine::allowed").is_some());
}

#[test]
fn the_prefix_rule_finds_a_branch_past_a_key_that_sorts_between() {
    let rows = "[[vocab]]\nid = \"a\"\nname = \"A\"\nwhat = \"y\"\n[[vocab]]\nid = \"a0\"\nname = \"B\"\nwhat = \"y\"\n[[vocab]]\nid = \"a::b\"\nname = \"C\"\nwhat = \"y\"\n";
    let reg = read(contract::kinds(), &[(&Table, "a.toml", rows)]);
    assert_eq!(kinds_found(&reg), vec!["id-is-a-branch"]);
    assert!(reg.row("vocab", "a0").is_some() && reg.row("vocab", "a").is_none());
}

#[test]
fn the_text_view_gives_todays_strings() {
    use contract::CarrierFixture;
    let bytes = Table.write(&[contract::full()]);
    let reg = read(contract::kinds(), &[(
        &Table,
        "a.toml",
        std::str::from_utf8(&bytes).unwrap(),
    )]);
    let view = TextView::of(&reg);
    let (_, fields) = &view.rows[0];
    assert_eq!(fields["f_integer_list"], "7, 7");
    assert_eq!(fields["f_date"], "2026-02-28");
    assert_eq!(
        reg.row("every", "a::b")
            .and_then(|r| r.field("f_integer"))
            .and_then(|v| v.as_integer()),
        Some(7)
    );
}
