//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! What the write guard makes of a here-document that a command only stores.
//!
//! The clone and its worktree are both in TOPIC, where nothing under the crates may be written, so a
//! command is refused wherever its path is placed. Each table holds the answers of the guard before
//! it told a stored text from one that runs: [`stored`] was refused and is let by, and
//! [`run_or_written`] was refused and still is.

use super::command_tree_tests::{TOPIC, clone_and_tree, wrong};
use super::write_guard_phase_tests::refused;

const L: &str = "mock/crates/x/src/lib.rs";

/// A here-document whose text removes the source file, given to `command`.
fn given(command: &str) -> String {
    format!("{command} <<'EOF'\nrm {L}\nEOF")
}

/// Commands that put a text naming the source file somewhere and do nothing else with it.
fn stored() -> Vec<String> {
    let script = given("cat > /tmp/s.sh");
    vec![
        script.clone(),
        given("cat >> /tmp/s.sh"),
        given("tee /tmp/s.sh"),
        given("tee /tmp/s.sh > /dev/null"),
        format!("cat <<'EOF' > /tmp/s.sh\nrm {L}\nEOF"),
        format!("cat <<'EOF' | tee /tmp/s.sh\nrm {L}\nEOF"),
        format!("cat <<-\\EOF > /tmp/s.sh\n\trm {L}\n\tEOF"),
        format!("cat > /tmp/s.sh <<EOF\nrm $HOME/{L}\nEOF"),
        format!(
            "cat > /tmp/s.py <<'EOF'\nimport os\n# rm it, and write it again\nopen('{L}', 'w')\nEOF"
        ),
        format!(
            "cat > /tmp/n.md <<'EOF'\nIt isn't \"done\": ` rm {L} ` and $( rm {L} ) are left.\nEOF"
        ),
        format!("mkdir -p /tmp/d && {script}\nchmod +x /tmp/s.sh && ls -l /tmp/s.sh"),
        format!("rm -f /tmp/old; cd /tmp && {}", given("cat > s.sh")),
        format!("F=/tmp/s.sh\n{}", given("cat > \"$F\"")),
        format!("(cd /tmp && {}\n)", given("cat > s.sh")),
        format!("{script}\n{}", given("cat > /tmp/t.sh")),
        format!("cat > /tmp/a <<'A'; cat > /tmp/b <<'B'\nrm {L}\nA\nmv {L} /tmp\nB"),
    ]
}

/// Commands that run such a text, take a word from it, or write the file beside it.
fn run_or_written() -> Vec<String> {
    let script = given("cat > /tmp/s.sh");
    let list = format!("cat > /tmp/l <<'EOF'\n{L}\nEOF");
    let mut all = vec![
        // the text is run where it is given
        given("bash"),
        given("sh -s"),
        given("cat | bash"),
        given("tee /tmp/s.sh | sh"),
        given("sudo bash"),
        format!("cat <<'EOF' | python3 -\nimport os; os.remove('{L}') # rm\nEOF"),
        format!("{script}\n{}", given("bash")),
        // or where the shell expands it
        format!("cat > /tmp/s <<EOF\n$( rm {L} )\nEOF"),
        format!("cat > /tmp/s <<EOF\n` rm {L} `\nEOF"),
        format!("cat > /tmp/s <<EOF\n$\\\n( rm {L} )\nEOF"),
        // or put in a substitution
        format!("bash -c \"$(cat <<'EOF'\nrm {L}\nEOF\n)\""),
        format!("X=$(cat <<'EOF'\nrm {L}\nEOF\n); eval \"$X\""),
        format!("$(cat <<'EOF'\nrm {L}\nEOF\n)"),
        format!("rm $(cat <<'EOF'\n{L}\nEOF\n)"),
        // it holds no end the reader finds
        format!("cat > /tmp/s <<'EOF'\nrm {L}\n"),
        format!("cat > /tmp/s <<'E F'\nx\nE F\nrm {L}"),
        // the file is written as well, by the text's own command or by another
        format!("cat > {L} <<'EOF'\nrm {L}\nEOF"),
        format!("tee {L} <<'EOF'\nrm {L}\nEOF"),
        format!("cd mock/crates/x && {}", given("cat > src/lib.rs")),
    ];
    // a later step runs the file, or takes its words
    for then in [
        "bash /tmp/s.sh",
        "/tmp/s.sh",
        "chmod +x /tmp/s.sh && /tmp/s.sh",
        "cd /tmp && ./s.sh",
        "cd /tmp && sh s.sh",
        ". /tmp/s.sh",
        "source /tmp/s.sh",
        "sh < /tmp/s.sh",
        "cat /tmp/s.sh | sh",
        "for f in /tmp/*.sh; do bash \"$f\"; done",
        "find /tmp -name 's.sh' -exec sh {} ';'",
        "timeout 5 bash /tmp/s.sh",
        "env -i sh /tmp/s.sh",
        "env -S'bash /tmp/s.sh' cat",
        "SUDO_ASKPASS=/tmp/s.sh sudo -A cat /tmp/x",
        "bash /tmp/s.sh &",
        "trap 'sh /tmp/s.sh' EXIT",
        "echo x > >(bash /tmp/s.sh)",
        "echo ${X:-$(bash /tmp/s.sh)}",
        "echo $(( $(bash /tmp/s.sh) + 1 ))",
        "echo $((bash /tmp/s.sh) ); (( 1 ))",
        "((bash /tmp/s.sh) ); (( 1 ))",
        "P='$(bash /tmp/s.sh)'; echo \"${P@P}\"",
        "I='a[$(bash /tmp/s.sh)]'; echo ${A[I]}",
        "I='a[$(bash /tmp/s.sh)]'; echo $[I]",
        "printf -v 'a[$(bash /tmp/s.sh)]' x",
        "eval \"$(cat /tmp/s.sh)\"",
        "$(cat /tmp/s.sh)",
        "`cat /tmp/s.sh`",
        "python3 /tmp/other.py",
        "make",
        "git apply /tmp/s.sh",
        "git commit -m x",
        "cp /tmp/s.sh /tmp/d/ls && PATH=/tmp/d:$PATH ls",
    ] {
        all.push(format!("{script}\n{then}"));
    }
    for then in [
        "xargs rm < /tmp/l",
        "rm $(cat /tmp/l)",
        "rm `cat /tmp/l`",
        "rm $(</tmp/l)",
        "while read -r p; do rm \"$p\"; done < /tmp/l",
        "mapfile -t P < /tmp/l; rm \"${P[@]}\"",
    ] {
        all.push(format!("{list}\n{then}"));
    }
    for then in [
        format!("rm {L}"),
        format!("cp /tmp/s.sh {L}"),
        format!("echo x > {L}"),
        "cd mock/crates/x && rm src/lib.rs".to_string(),
    ] {
        all.push(format!("{script}\n{then}"));
    }
    all.push(format!("cat() {{ bash; }}\n{script}"));
    all.push(given("cat > /tmp/d/ls").to_string() + "\nPATH=/tmp/d:$PATH ls");
    all.push(given("cat > .git/hooks/post-commit") + "\ngit commit --allow-empty -m x");
    all
}

#[test]
fn a_text_a_command_only_stores_is_not_judged() {
    let (repo, _) = clone_and_tree(TOPIC, TOPIC);
    let bad = wrong(&repo, stored(), |o| !refused(o));
    assert!(
        bad.is_empty(),
        "refused for a word of a stored text: {bad:#?}"
    );
}

#[test]
fn a_text_that_may_run_or_be_read_back_is_judged_as_before() {
    let (repo, _) = clone_and_tree(TOPIC, TOPIC);
    let bad = wrong(&repo, run_or_written(), refused);
    assert!(bad.is_empty(), "let through: {bad:#?}");
}
