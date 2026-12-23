//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! What the write guard makes of a here-document that a command only stores.
//!
//! The clone and its worktree are both in TOPIC, where nothing under the crates may be written, so a
//! command is refused wherever its path is placed. The guard refused every command here before it
//! knew a stored text. The ones in [`stored`] pass now, and all the others are refused as they were.

use std::os::unix::fs::symlink;
use std::process::Command;

use super::command_hooks_tests::{programs, run_with};
use super::command_tree_tests::{TOPIC, clone_and_tree, wrong};
use super::write_guard_phase_tests::{bash_payload, guard_for, refused};

const L: &str = "mock/crates/x/src/lib.rs";

/// A here-document whose text removes the source file, given to `command`.
fn given(command: &str) -> String {
    format!("{command} <<'EOF'\nrm {L}\nEOF")
}

/// Commands of the form the guide gives, each with a text that names the source file beside `rm`.
fn stored() -> Vec<String> {
    let script = given("cat > /tmp/zz/s.sh");
    vec![
        script.clone(),
        given("cat >> /tmp/zz/s.sh"),
        given("cat>/tmp/zz/s.sh"),
        given("cat"),
        given("cat > /dev/null"),
        given("tee /tmp/zz/s.sh"),
        given("tee -a /tmp/zz/s.sh /tmp/zz/t.sh > /dev/null"),
        given("cat > '/tmp/zz/my notes.md'"),
        given("cat > \"/tmp/zz/a+b=c,d@e%f:g.md\""),
        format!("cat <<'EOF' > /tmp/zz/s.sh\nrm {L}\nEOF"),
        format!("cat <<\"EOF\" | tee /tmp/zz/s.sh\nrm {L}\nEOF"),
        format!("cat <<EOF>/tmp/zz/s.sh\nrm {L}\nEOF\n"),
        format!(
            "cat > /tmp/zz/n.md <<'EOF'\nIt isn't \"done\": `rm {L}` and $( rm {L} ) are \\\n left.\n EOF\nEOF"
        ),
        format!(
            "mkdir -p /tmp/zz/d && {script}\nchmod +x /tmp/zz/s.sh && ls -l /tmp/zz/s.sh; wc -l /tmp/zz/s.sh"
        ),
        format!(
            "{script}\n\n{}\necho 'both are written'",
            given("cat > /tmp/zz/t.sh")
        ),
        format!("{script}\nchmod -R u+x,go-w /tmp/zz"),
        format!("{script}\nls mock/crates"),
    ]
}

/// Commands that run such a text or take a word from it.
fn run_or_read_back() -> Vec<String> {
    let script = given("cat > /tmp/zz/s.sh");
    let list = format!("cat > /tmp/zz/l <<'EOF'\n{L} rm {L}\nEOF");
    let mut all = vec![
        given("bash"),
        given("sh -s"),
        given("cat | bash"),
        given("tee /tmp/zz/s.sh | sh"),
        given("sudo bash"),
        format!("cat <<'EOF' | python3 -\nimport os; os.remove('{L}') # rm it\nEOF"),
        format!("{script}\n{}", given("bash")),
        format!("cat > /tmp/zz/s <<EOF\n$( rm {L} )\nEOF"),
        format!("cat > /tmp/zz/s <<EOF\n` rm {L} `\nEOF"),
        format!("cat > /tmp/zz/s <<EOF\n$\\\n( rm {L} )\nEOF"),
        format!("bash -c \"$(cat <<'EOF'\nrm {L}\nEOF\n)\""),
        format!("X=$(cat <<'EOF'\nrm {L}\nEOF\n); eval \"$X\""),
        format!("rm $(cat <<'EOF'\n{L}\nEOF\n)"),
        format!("cat() {{ bash; }}\n{script}"),
        // a mark the shell reads as another
        format!("cat > /tmp/zz/x <<EO\\\nF\nEOF\nrm {L}\nEO"),
        format!("cat > /tmp/zz/x <<\"E'OF\"\nE'OF\nrm {L}\nEOF"),
        format!("cat > /tmp/zz/x <<\"E\\OF\"\nE\\OF\nrm {L}\nEOF"),
        format!("cat > /tmp/zz/x <<'E F'\\\nx\nE Fx\nrm {L}"),
        format!("cat > /tmp/zz/x <<'E F'\nx\nE F\nrm {L}"),
        format!("cat > /tmp/zz/x <<E\"O\"F\nEOF\nrm {L}\nEOF"),
        format!("cat > /tmp/zz/x <<'EOF' <<'END'\nEOF\nEND\nrm {L}"),
        // a program that is a variable
        format!("C=bash\nC=cat exec\n$C <<'EOF'\nrm {L}\nEOF"),
        format!("C=bash\nlocal C=cat\n$C <<'EOF'\nrm {L}\nEOF"),
        format!("C=bash\nC=cat command\n$C <<'EOF'\nrm {L}\nEOF"),
    ];
    for then in [
        "bash /tmp/zz/s.sh",
        "/tmp/zz/s.sh",
        "chmod +x /tmp/zz/s.sh && /tmp/zz/s.sh",
        "cd /tmp/zz && ./s.sh",
        ". /tmp/zz/s.sh",
        "source /tmp/zz/s.sh",
        "sh < /tmp/zz/s.sh",
        "cat /tmp/zz/s.sh | sh",
        "cat /tmp/zz/s.sh |\nsh",
        "echo x &&\nsh /tmp/zz/s.sh",
        "for f in /tmp/zz/*.sh; do bash \"$f\"; done",
        "find /tmp/zz -name 's.sh' -exec sh {} ';'",
        "timeout 5 bash /tmp/zz/s.sh",
        "env -S'bash /tmp/zz/s.sh' cat",
        "SUDO_ASKPASS=/tmp/zz/s.sh sudo -A cat /tmp/zz/x",
        "cat /tmp/zz/x & bash /tmp/zz/s.sh",
        "trap 'sh /tmp/zz/s.sh' EXIT",
        "echo x > >(bash /tmp/zz/s.sh)",
        "echo ${X:-$(bash /tmp/zz/s.sh)}",
        "echo $((bash /tmp/zz/s.sh) ); (( 1 ))",
        "P='$(sh /tmp/zz/s.sh)'; echo \"${P@P}\"",
        "I='a[$(sh /tmp/zz/s.sh)]'; echo ${A[I]} $[I]",
        "RANDOM='a[$(sh /tmp/zz/s.sh)]'",
        "printf -v 'a[$(sh /tmp/zz/s.sh)]' x",
        "$(cat /tmp/zz/s.sh)",
        "`cat /tmp/zz/s.sh`",
        "exec < /tmp/zz/s.sh",
        "make",
        "git commit -m x",
        "cp /tmp/zz/s.sh /tmp/zz/d/ls && PATH=/tmp/zz/d:$PATH ls",
        "cp /tmp/zz/{s.sh,d/ls}\nPATH=/tmp/zz/d:$PATH\nls",
        "ls() (\"rm\" \"$@\")\nls mock/crates/x/src/lib.rs",
    ] {
        all.push(format!("{script}\n{then}"));
    }
    for then in [
        "xargs rm < /tmp/zz/l",
        "rm $(cat /tmp/zz/l)",
        "rm `cat /tmp/zz/l`",
        "while read -r p; do rm \"$p\"; done < /tmp/zz/l",
        "mapfile -t P < /tmp/zz/l; rm \"${P[@]}\"",
    ] {
        all.push(format!("{list}\n{then}"));
    }
    all
}

/// Commands that write or remove the source file themselves, most in a way only the text gives away.
fn written_beside() -> Vec<String> {
    let script = given("cat > /tmp/zz/s.sh");
    let mut all = vec![
        given(&format!("cat > {L}")),
        given(&format!("tee {L}")),
        given("cat > \"$PWD/mock/crates/x/src/lib.rs\""),
        given("cat > moc?/crates/x/src/lib.rs"),
        given("cat > mo${U}ck/crates/x/src/lib.rs"),
        given("cat > $'\\x6dock'/crates/x/src/lib.rs"),
        given("cat > \"${OUT}mo\"ck/crates/x/src/lib.rs"),
        given("cat > ~+/mock/crates/x/src/lib.rs"),
        given("cd mock/crates/x && cat > src/lib.rs"),
        given("cd moc* && cat > crates/x/src/lib.rs"),
        given("HOME=$PWD/mock/crates/x\ncd\ncat > src/lib.rs"),
        given("OLDPWD=$PWD/mock/crates/x\ncd -\ncat > src/lib.rs"),
        given("pushd mock/crates/x\npushd /tmp/zz\npushd\ncat > src/lib.rs"),
        given("mkdir 2\ncat >&2/../mock/crates/x/src/lib.rs"),
        given("cp -l mock/crates/x/src/lib.rs /tmp/zz/l\ncat > /tmp/zz/l"),
        given("ln -s \"$PWD\"/mock/crates/x/src/lib.rs /tmp/zz/l\ncat > /tmp/zz/l"),
    ];
    for then in [
        &format!("rm {L}"),
        &format!("cp /tmp/zz/s.sh {L}"),
        &format!("echo x > {L}"),
        "rm -r moc*",
        "rm -r *",
        "mv /tmp/zz/other .",
        "cp /tmp/zz/s.sh {,}moc[k]/crates/x/src/lib.rs",
        "cd mock/crates/x && rm src/lib.rs",
    ] {
        all.push(format!("{script}\n{then}"));
    }
    all
}

/// For each condition of the form, a command outside it by that one alone.
fn one_step_outside() -> Vec<String> {
    let script = given("cat > /tmp/zz/s.sh");
    let mut all = vec![
        // the programs
        given("/bin/cat > /tmp/zz/s"),
        given("\"cat\" > /tmp/zz/s"),
        given("> /tmp/zz/s cat"),
        given("A=b cat > /tmp/zz/s"),
        // the words
        given("cat > /tmp/zz/$X"),
        given("cat > /tmp/zz/*"),
        given("cat > /tmp/zz/{a,b}"),
        given("cat > /tmp/zz/a\\ b"),
        given("cat > /tmp/zz/a'b'"),
        given("cat > \"/tmp/zz/$X\""),
        given("cat ~ > /tmp/zz/s"),
        given("cat 'a\nb' > /tmp/zz/s"),
        given("cat > /tmp/zz/a\\b"),
        given("cat '/tmp/zz/a\\b' > /tmp/zz/s"),
        given("cat \"/tmp/zz/a\\b\" > /tmp/zz/s"),
        given("cat \"/tmp/zz/a`b\" > /tmp/zz/s"),
        given("cat /tmp/zz/a#b > /tmp/zz/s"),
        given("cat /tmp/zz/a!b > /tmp/zz/s"),
        given("cat /tmp/zz/a^b > /tmp/zz/s"),
        given("cat /tmp/zz/a?b > /tmp/zz/s"),
        given("cat /tmp/zz/a[b > /tmp/zz/s"),
        given("cat /tmp/zz/a]b > /tmp/zz/s"),
        // the redirects
        given("cat 2> /tmp/zz/s"),
        given("cat >| /tmp/zz/s"),
        given("cat &> /tmp/zz/s"),
        given("cat < /tmp/zz/x > /tmp/zz/s"),
        // the paths
        given("cat > notes.md"),
        given("tee notes.md"),
        given("tee -i /tmp/zz/s"),
        given("cat > /tmp/zz/../s"),
        given("cat > /tmp/zz/mock/crates/s.rs"),
        given("cat > /tmp/zz/MOCK/crates/s.rs"),
        given("cat > /tmp/zz/"),
        given("cat > /dev/fd/1"),
        given("cat > /dev/shm/s"),
        given("cat > /proc/self/fd/1"),
        given("cat > /proc/self/cwd/s"),
        given("cat > //dev/fd/1"),
        given("mkdir d && cat > /tmp/zz/s"),
        given("mkdir -p /tmp/zz/mock/crates/d && cat > /tmp/zz/s"),
        given("mkdir -p /tmp/zz/../d && cat > /tmp/zz/s"),
        given("chmod +x s && cat > /tmp/zz/s"),
        given("chmod $M /tmp/zz/s && cat > /tmp/zz/s"),
        given("chmod s.sh /tmp/zz/s && cat > /tmp/zz/s"),
        given("mkdir -m 755 /tmp/zz/d && cat > /tmp/zz/s"),
        // the operators
        format!("cat > /tmp/zz/s <<'EOF' || true\nrm {L}\nEOF"),
        format!("cat > /tmp/zz/s <<'EOF' &\nrm {L}\nEOF"),
        format!("cat > /tmp/zz/s <<'EOF' &&\nrm {L}\nEOF\nls"),
        format!("(cat > /tmp/zz/s <<'EOF'\nrm {L}\nEOF\n)"),
        format!("{{ cat > /tmp/zz/s <<'EOF'\nrm {L}\nEOF\n}}"),
        format!("{script}\n# a remark"),
        format!("{script}\n; ls"),
        format!("{script}\nlsx /tmp/zz"),
        format!("{script}\nxcat /tmp/zz/s.sh"),
        format!("cat > /tmp/zz/s <<EOF\nrm {L} \\x\nEOF"),
        // the here-document
        format!("cat > /tmp/zz/s <<-'EOF'\n\trm {L}\n\tEOF"),
        format!("cat > /tmp/zz/s <<\\EOF\nrm {L}\nEOF"),
        format!("cat > /tmp/zz/s <<'END-1'\nrm {L}\nEND-1"),
        format!("cat > /tmp/zz/s 3<<'EOF'\nrm {L}\nEOF"),
        format!("cat > /tmp/zz/s <<'EOF'\nrm {L}"),
        format!("cat > /tmp/zz/s <<'EOF'\nrm {L}\nEOF "),
        format!("cat > /tmp/zz/s <<EOF\nrm $HOME/{L}\nEOF"),
        format!("cat > /tmp/zz/s <<EOF\nrm {L} `\nEOF"),
        format!("cat > /tmp/zz/s <<EOF\nrm {L} \\\nEOF\nEOF"),
        format!("cat > /tmp/zz/a <<'A'; cat > /tmp/zz/b <<'B'\nrm {L}\nA\nB"),
    ];
    for program in ["rm -f", "mv", "cp", "ln -s", "touch", "cd", "sed -n p", "head", "tail", "env"]
    {
        all.push(format!("{script}\n{program} /tmp/zz/a /tmp/zz/b"));
    }
    // a file by the name of a program of the form
    for name in ["cat", "tee", "mkdir", "chmod", "ls", "wc", "echo"] {
        all.push(given(&format!("cat > /tmp/zz/{name}")));
        all.push(given(&format!("cat > /tmp/zz/{}", name.to_uppercase())));
    }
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
    let bad = wrong(&repo, run_or_read_back(), refused);
    assert!(bad.is_empty(), "let through: {bad:#?}");
}

#[test]
fn a_write_the_text_gives_away_is_refused_as_before() {
    let (repo, _) = clone_and_tree(TOPIC, TOPIC);
    let bad = wrong(&repo, written_beside(), refused);
    assert!(bad.is_empty(), "let through: {bad:#?}");
}

#[test]
fn a_command_one_step_outside_the_form_is_judged_as_before() {
    let (repo, _) = clone_and_tree(TOPIC, TOPIC);
    let bad = wrong(&repo, one_step_outside(), refused);
    assert!(bad.is_empty(), "let through: {bad:#?}");
}

#[test]
fn a_file_that_is_not_only_where_its_name_says_is_judged_as_before() {
    let (repo, _) = clone_and_tree(TOPIC, TOPIC);
    let source = repo.join(L);
    std::fs::create_dir_all(source.parent().unwrap()).unwrap();
    std::fs::write(&source, "// source\n").unwrap();
    let place = mockspace_manifest::scratch::held();
    std::fs::create_dir_all(place.join("plain")).unwrap();
    std::fs::write(place.join("old.md"), "old\n").unwrap();
    symlink(&source, place.join("link.md")).unwrap();
    symlink(place.join("nowhere"), place.join("dangling.md")).unwrap();
    symlink(repo.join("mock"), place.join("into")).unwrap();
    std::fs::hard_link(&source, place.join("second.md")).unwrap();
    symlink("/proc", place.join("proc")).unwrap();
    symlink("/dev", place.join("dev")).unwrap();
    // A directory that is the mock one on a disk that does not tell case apart.
    std::fs::create_dir_all(place.join("Mock/crates")).unwrap();
    symlink(place.join("Mock/crates"), place.join("cased")).unwrap();
    // One that can be run may be a program of the form by another name.
    crate::test_exec::write_executable(&place.join("run.sh"), "#!/bin/sh\n");
    let pipe = Command::new("mkfifo").arg(place.join("pipe")).status();
    assert!(pipe.unwrap().success(), "a pipe is made");
    let to = |name: &str| given(&format!("cat > {}", place.join(name).display()));

    let good = vec![to("old.md"), to("new.md"), to("plain/new.md"), to("made/here/new.md")];
    let bad = wrong(&repo, good, |o| !refused(o));
    assert!(bad.is_empty(), "the control, files of one name: {bad:#?}");

    let mut elsewhere: Vec<String> = [
        "link.md",
        "dangling.md",
        "second.md",
        "plain",
        "into/new.md",
        "into/crates/x/src/lib.rs",
        "into/not/there/new.md",
        "dangling.md/new.md",
        "proc/new.md",
        "dev/new.md",
        "cased/new.md",
        "run.sh",
        "pipe",
    ]
    .iter()
    .map(|name| to(name))
    .collect();
    for program in ["mkdir -p", "chmod +x"] {
        elsewhere.push(given(&format!(
            "{program} {} && cat > {}",
            place.join("into/crates").display(),
            place.join("new.md").display()
        )));
    }
    let bad = wrong(&repo, elsewhere, refused);
    assert!(bad.is_empty(), "let through: {bad:#?}");
}

#[test]
fn a_place_no_tool_can_tell_is_judged_as_before() {
    let (repo, _) = clone_and_tree(TOPIC, TOPIC);
    let place = mockspace_manifest::scratch::held();
    std::fs::create_dir_all(&place).unwrap();
    std::fs::write(place.join("old.md"), "old\n").unwrap();
    let command = given(&format!("cat > {}", place.join("old.md").display()));
    let says = |failing: &str| {
        let bin = programs(&[(failing, "exit 1")]);
        run_with(&repo, &bin, &guard_for(&repo), &bash_payload(&command))
    };
    assert!(!refused(&says("no-such-tool")), "the control");
    // Without awk the whole guard lets everything by, as it did.
    for tool in ["tr", "find"] {
        assert!(refused(&says(tool)), "let by without {tool}");
    }
}
