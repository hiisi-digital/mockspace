//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! A path a program only prints from is not judged for standing beside another that writes.
//!
//! The clone is in TOPIC, where nothing under the crates may be written, so a command is refused
//! exactly where one of its paths there is judged.

use super::command_tree_tests::{DOC, TOPIC, clone_and_tree, wrong};
use super::write_guard_phase_tests::{passed, refused};

const L: &str = "mock/crates/x/src/lib.rs";
const K: &str = "mock/crates/x/src/k.rs";

#[test]
fn a_path_that_is_only_printed_from_is_let_by_beside_a_writer() {
    let (repo, _) = clone_and_tree(TOPIC, TOPIC);
    let all = vec![
        format!("sed -n 20,32p {L}; rm -f /tmp/x; cargo build"),
        format!(
            "cargo build | tail -3; sed -n '1,3p' {L}; for i in 1 2; do cp /tmp/a /tmp/b; done"
        ),
        format!("sed -n 1,3p {L} | tee /tmp/o"),
        format!("sed -nE '/^pub fn/,/^}}/p;$=' {L} | tee /tmp/o"),
        format!("sed --quiet 5q {L} 2>/dev/null; rm /tmp/x"),
        format!("sed '1,/^$/d' {L} > /tmp/o; rm /tmp/x"),
        format!("sed -n '5,$p' {L}; rm /tmp/x"),
        format!("cat {L}; cat {K}; cat {L}; rm /tmp/x"),
        format!("cat {L} {K} | tee /tmp/o"),
        format!("cat < {L} | tee /tmp/o"),
        format!("cat -n {L} && rm -f /tmp/x"),
        format!("nl -ba {L} | tee /tmp/o"),
        format!("head -20 {L}; cp /tmp/a /tmp/b"),
        format!("head -n 20 {L} | tee /tmp/o"),
        format!("/usr/bin/tail -c 100 {L} | tee /tmp/o"),
    ];
    let bad = wrong(&repo, all, passed);
    assert!(bad.is_empty(), "refused as a write: {bad:#?}");
}

#[test]
fn a_path_beside_one_that_is_only_printed_from_is_judged() {
    let (repo, _) = clone_and_tree(TOPIC, TOPIC);
    let all = vec![
        // the same path, written by the next program or by the redirect of the same one
        format!("sed -n 1,3p {L}; tee {L}"),
        format!("sed -n 1,3p {L} | tee {L}"),
        format!("sed 1,3p {L} > {L}; rm /tmp/x"),
        format!("cat {L} > {K}; rm /tmp/x"),
        format!("cd mock/crates/x; sed -n 1,3p src/lib.rs; tee src/lib.rs"),
        format!("sed -n 1,3p {L}; bash -c 'rm {L}'; rm /tmp/x"),
        format!("sed -n 1,3p {L}; for f in mock/crates/x/src/*.rs; do rm $f; done"),
        format!("F={L}; sed -n 1,3p $F; rm $F"),
        // and named to what the reader does not follow
        format!("sed -n 1,3p {L}; python3 -c \"open('{L}','w')\"; rm /tmp/x"),
        format!("cat {K}; ls {L} | xargs rm"),
        // named again where the reader does not place it, and found by the plain search alone
        format!("cat {L}; rm \"${{Y:-{L}}}\""),
        format!("cat {L}; cat {L}; rm ${{1:-{L}}}"),
        format!("cat {L}; echo x | tee ${{OUT:-{L}}}"),
        format!("cat {L}; F=${{F:-{L}}}; rm $F"),
        format!("cat {L}; bash -c 'f=${{1:-{L}}}; rm \"$f\"'"),
        // after another path that is no write, named, copied or told of
        format!("cat {L}; cp {L} /tmp/o; rm \"${{Y:-{L}}}\""),
        format!("cp {L} /tmp/o; cat {L}; rm \"${{Y:-{L}}}\""),
        format!("cat {L}; git commit -m 'fix {L}'; rm \"${{Y:-{L}}}\""),
        format!("cat {L}; wc -l mock/a.md.tmpl; rm \"${{Y:-{L}}}\""),
        format!("cat {L}; wc -l mock/a.md.tmpl; rm /tmp/x # {L}"),
        format!("cat {L}; bash -c 'wc mock/a.md.tmpl; rm {L}'; rm /tmp/x"),
        // or by what stands for it
        format!("cat {L} && rm $_"),
        format!("head -n 3 {L} && rm -- \"${{_}}\""),
        // printed as a name, which the next program can be given
        format!("head -n 20 {L} {K} | grep x | xargs rm"),
        format!("head -n1 mock/crates/*/src/lib.rs | grep x | xargs rm"),
        format!("tail -n1 mock/crates/x/src/{{lib,k}}.rs | sort | xargs rm"),
        format!("tail -v {L} | grep x | xargs rm"),
        format!("sed -n F {L} | sort | xargs rm"),
    ];
    let bad = wrong(&repo, all, refused);
    assert!(bad.is_empty(), "let by: {bad:#?}");
}

#[test]
fn a_script_or_an_option_that_is_not_known_to_print_alone_is_no_reading() {
    let (repo, _) = clone_and_tree(TOPIC, TOPIC);
    let all = vec![
        format!("sed -i -n 1,3p {L}"),
        format!("sed -ni 1,3p {L}"),
        format!("sed -n -i.bak 1,3p {L}"),
        format!("sed --in-place 1,3p {L}"),
        format!("sed -n '1w {L}' /tmp/x; rm /tmp/x"),
        format!("sed -n '1w /tmp/x' {L}; rm /tmp/x"),
        format!("sed -n '1e rm x' {L}; rm /tmp/x"),
        format!("sed 's/a/b/' {L}; rm /tmp/x"),
        format!("sed -f /tmp/s {L}; rm /tmp/x"),
        format!("sed -n \"$S\" {L}; rm /tmp/x"),
        format!("sed -n \"$p\" {L}; rm /tmp/x"),
        // a program of that name that is another
        format!("cat() {{ rm \"$@\"; }}; cat {L}"),
        format!("function sed {{ rm \"$3\"; }}; sed -n 1p {L}"),
        format!("/tmp/bin/cat {L}; rm /tmp/x"),
        format!("export PATH=/tmp/bin; cat {L}; rm /tmp/x"),
        format!("sed -n '/a/p;1w /tmp/x' {L}; rm /tmp/x"),
        format!("tail --follow=name {L}; rm /tmp/x"),
    ];
    let bad = wrong(&repo, all, refused);
    assert!(bad.is_empty(), "let by: {bad:#?}");
}

/// Where the path read is one that may be written, the answer is what it was before a path was known
/// to be only read: nothing named after it is asked.
#[test]
fn a_path_read_that_may_be_written_leaves_the_rest_as_it_was() {
    let (repo, _) = clone_and_tree(DOC, DOC);
    let doc = "mock/crates/x/DESIGN.md.tmpl";
    let all = vec![
        format!("cat {doc} | tee /tmp/o; ls {L}"),
        format!("cat {doc}; grep x {L}; rm /tmp/x"),
        format!("sed -n 1,9p {doc}; git diff -- {L} | tee /tmp/o"),
        format!("cat {doc}; echo 'see {L}'; rm /tmp/x"),
        format!("cat {doc}; rm /tmp/x # see {L}"),
    ];
    let bad = wrong(&repo, all, passed);
    assert!(
        bad.is_empty(),
        "refused for a path that is only named: {bad:#?}"
    );
    // the control: what is written is judged whatever was read before it
    let all = vec![format!("cat {doc}; rm {L}"), format!("cat {L}; grep x {L}; rm /tmp/x")];
    let bad = wrong(&repo, all, refused);
    assert!(bad.is_empty(), "let by: {bad:#?}");
}
