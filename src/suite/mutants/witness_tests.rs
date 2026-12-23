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
        ("probe::bench/fast", None),
        ("probes", None),
        ("other", None),
    ] {
        assert_eq!(Target::of_binary("probe", id), want, "{id}");
    }
}

#[test]
fn a_file_cargo_runs_is_the_target_it_was_built_from() {
    for (what, want) in [
        ("unittests src/lib.rs", Some(Target::Lib)),
        ("tests/it.rs", Some(Target::Test("it".to_string()))),
        ("tests/it/main.rs", Some(Target::Test("it".to_string()))),
        // a file cargo was pointed at names no target
        ("tests/deep/it.rs", None),
        ("checks/it.rs", None),
        ("unittests src/main.rs", None),
    ] {
        assert_eq!(Target::of_running(what), want, "{what}");
    }
}

fn shown(features: Option<&str>) -> Shown {
    Shown {
        features: features.map(str::to_string),
        witness:  Witness {
            target: Target::Test("it".to_string()),
            test:   "holds".to_string(),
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
