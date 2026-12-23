//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------
use super::*;

#[test]
fn a_binary_nextest_names_is_the_target_it_was_built_from() {
    for (id, want) in [
        ("probe", Some(Target::Lib)),
        ("probe::it", Some(Target::Test("it".to_string()))),
        ("probe::proc-macro/probe", Some(Target::Lib)),
        ("probe::bin/tool", Some(Target::Bin("tool".to_string()))),
        ("probe::bench/fast", Some(Target::Bench("fast".to_string()))),
        (
            "probe::example/shown",
            Some(Target::Example("shown".to_string())),
        ),
        ("probe::other/kind", None),
        ("probes", None),
        ("other", None),
    ] {
        assert_eq!(Target::of_binary("probe", id), want, "{id}");
    }
}

#[test]
fn an_artifact_cargo_reports_is_the_target_its_kind_says() {
    let named = |of: fn(String) -> Target| of("it".to_string());
    for (kind, want) in [
        ("lib", Target::Lib),
        ("proc-macro", Target::Lib),
        ("cdylib", Target::Lib),
        ("test", named(Target::Test)),
        ("bin", named(Target::Bin)),
        ("example", named(Target::Example)),
        ("bench", named(Target::Bench)),
    ] {
        assert_eq!(Target::of_kind(kind, "it"), want, "{kind}");
    }
}

fn shown(features: Option<&str>) -> Shown {
    Shown {
        features: features.map(str::to_string),
        witness:  Witness {
            target: Target::Test("it".to_string()),
            test:   Some("holds".to_string()),
        },
    }
}

#[test]
fn a_record_reads_back_as_it_was_written_and_one_that_does_not_read_is_empty() {
    let state = mockspace_manifest::scratch::held();
    let mut record = Record::load(&state);
    assert_eq!(record.last("probe", "mutant_x"), None);
    record.note("probe", "mutant_x", shown(None));
    record.note("probe", "m=\"y\"", shown(Some("a,b")));
    record.note("probe", "mutant_x", shown(Some("c")));
    record.save().unwrap();
    let again = Record::load(&state);
    assert_eq!(again.last("probe", "mutant_x"), Some(&shown(Some("c"))));
    assert_eq!(again.last("probe", "m=\"y\""), Some(&shown(Some("a,b"))));
    assert_eq!(again.last("other", "mutant_x"), None);
    std::fs::write(state.join("mutants-shown.json"), "{ half").unwrap();
    assert_eq!(Record::load(&state).last("probe", "mutant_x"), None);
}
