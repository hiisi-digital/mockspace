//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! The files a data ref holds are read for references to rows, as the files git tracks are: git
//! tracks none of them, so a run that listed only what git tracks passed them over without a word.
//!
//! A migrated repository keeps its research notes and its crate templates on data refs. A
//! template and a document of those, each naming a row no row has, turn the commit gate, the push
//! gate and a plain run red at their file and line; the control is the same files naming a row
//! that is there, which is green.

mod refs_e2e;

use refs_e2e::fixture;

const REGISTRY: &str = "\n[[registry.namespace]]\nkey = \"slot\"\ntitle = \"Slots\"\n\
                        description = \"Something a person needs.\"\n";

const TEMPLATE: &str = "mock/crates/alpha/README.md.tmpl";

#[test]
fn a_template_and_a_document_a_data_ref_holds_are_read_at_every_gate() {
    let w = fixture::migrated_remote();
    let a = fixture::seat(&w, "a");
    let mut config = String::from_utf8(a.read("mock/mockspace.toml")).unwrap();
    config.push_str(REGISTRY);
    a.write("mock/mockspace.toml", config.as_bytes());
    a.write("mock/registry/slots.toml", b"[[slot]]\nid = \"display\"\n");
    a.commit_all("chore: a registry");
    a.push();
    a.write(TEMPLATE, b"readme of alpha\nSee {{ slot::display }}.\n");
    a.write(fixture::NOTES, b"# Notes\n\nSee {{ slot::display }}.\n");
    for flag in ["--commit", "--strict"] {
        let o = a.run(&["--lint-only", flag, "--scope", "infra"]);
        assert!(!o.all().contains("unresolved-reference"), "control, {flag}: {}", o.all());
    }
    a.write(TEMPLATE, b"readme of alpha\nSee {{ slot::nosuch }}.\n");
    a.write(fixture::NOTES, b"# Notes\n\nSee {{ slot::gone }}.\n");
    for args in [
        &["--lint-only", "--commit", "--scope", "infra"][..],
        &["--lint-only", "--strict", "--scope", "infra"][..],
        &["--lint-only", "--scope", "infra"][..],
    ] {
        let o = a.run(args);
        let all = o.all();
        assert!(!o.ok, "{args:?} passed: {all}");
        for at in ["crates/alpha/README.md.tmpl:2:", "20261001_alpha/NOTES.md:3:"] {
            assert!(
                all.lines()
                    .any(|l| l.contains("ERROR [unresolved-reference]") && l.contains(at)),
                "{args:?}: nothing at {at}: {all}"
            );
        }
    }
}
