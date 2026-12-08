use std::ffi::OsString;
use std::path::Path;
use std::process::Command;

use super::*;

fn ended(script: &str) -> ExitStatus {
    Command::new("sh").args(["-c", script]).status().unwrap()
}

#[test]
fn the_four_codes_are_four_different_rows() {
    let rows: Vec<(CheckResult, String)> =
        ["exit 0", "exit 1", "exit 3", "exit 4"].iter().map(|s| outcome(&ended(s))).collect();
    assert_eq!(
        rows.iter().map(|r| r.0).collect::<Vec<_>>(),
        [CheckResult::Pass, CheckResult::Fail, CheckResult::Warn, CheckResult::Fail]
    );
    // The two failed rows are told apart, one saying the verb could not run.
    assert_ne!(rows[1].1, rows[3].1);
    assert!(rows[3].1.contains("could not run"), "{}", rows[3].1);
}

#[test]
fn another_code_and_a_signal_are_failed_rows_that_say_which() {
    let (r, m) = outcome(&ended("exit 2"));
    assert_eq!(r, CheckResult::Fail);
    assert!(m.contains("code 2"), "{m}");
    let (r, m) = outcome(&ended("kill -9 $$"));
    assert_eq!(r, CheckResult::Fail);
    assert!(m.contains("signal 9"), "{m}");
}

#[test]
fn the_row_never_reads_a_message_for_its_outcome() {
    // A verb that prints the words of every other outcome and ends 0 is a pass.
    let (r, _) = outcome(&ended("echo 'FAILED could not run no tree to test'; exit 0"));
    assert_eq!(r, CheckResult::Pass);
}

#[test]
fn only_the_variables_that_begin_git_are_removed() {
    let mut cmd = Command::new("true");
    without_git_variables(
        &mut cmd,
        [
            "GIT_DIR",
            "GIT_INDEX_FILE",
            "GIT_",
            "GIT_SSH_COMMAND",
            "GIT_CONFIG_PARAMETERS",
            "GIT_SSL_CAINFO",
            "PATH",
            "GITHUB_TOKEN",
            "git_dir",
            "MY_GIT_X",
        ]
        .map(OsString::from),
    );
    let mut removed: Vec<String> = cmd
        .get_envs()
        .filter(|(_, v)| v.is_none())
        .map(|(k, _)| k.to_string_lossy().into_owned())
        .collect();
    removed.sort();
    // Every variable of the family, those that carry a connection to a remote among them.
    assert_eq!(
        removed,
        ["GIT_", "GIT_CONFIG_PARAMETERS", "GIT_DIR", "GIT_INDEX_FILE", "GIT_SSH_COMMAND", "GIT_SSL_CAINFO"]
    );
    assert_eq!(cmd.get_envs().count(), 6, "no other variable is touched");
}

#[test]
fn a_connection_variable_of_the_caller_reaches_what_the_row_starts_and_a_hooks_do_not() {
    let connection = ["GIT_SSH_COMMAND", "GIT_SSH", "GIT_ASKPASS", "GIT_TERMINAL_PROMPT", "GIT_CONFIG_COUNT", "GIT_SSL_CAINFO"];
    let hook = ["GIT_DIR", "GIT_INDEX_FILE", "GIT_WORK_TREE", "GIT_REFLOG_ACTION", "GIT_AUTHOR_NAME"];
    let mut cmd = Command::new("sh");
    let names = connection.iter().chain(hook.iter());
    let script: String = names.clone().map(|n| format!("echo {n}=${{{n}-unset}};")).collect();
    cmd.args(["-c", &script]);
    for n in names.clone() {
        cmd.env(n, "set");
    }
    without_git_variables(&mut cmd, names.map(OsString::from));
    let seen = String::from_utf8(cmd.output().unwrap().stdout).unwrap();
    for n in connection {
        assert!(seen.contains(&format!("{n}=set")), "{n} did not reach it:\n{seen}");
    }
    for n in hook {
        assert!(seen.contains(&format!("{n}=unset")), "{n} reached it:\n{seen}");
    }
}

fn project(tmp: &Path) -> Config {
    std::fs::create_dir_all(tmp.join("mock")).unwrap();
    std::fs::write(
        tmp.join("mock/mockspace.toml"),
        "project_name = \"fixture\"\ncrate_prefix = \"fixture\"\n",
    )
    .unwrap();
    Config::from_dir(&tmp.join("mock"))
}

#[test]
fn a_verb_that_cannot_be_started_is_a_failed_row_that_names_the_error() {
    let tmp = mockspace_manifest::scratch::tempdir().unwrap();
    let cfg = project(tmp.path());
    // A file that is not executable stands for the engine's own executable.
    let program = tmp.path().join("engine");
    std::fs::write(&program, "not a program").unwrap();
    let (r, lines) = run_with(&program, &cfg, None);
    assert_eq!(r, CheckResult::Fail);
    assert!(lines[0].contains("could not run") && lines[0].contains("engine"), "{lines:?}");
}

/// Leaves the file of an earlier report's failures where the row reads it.
fn an_earlier_report_failed(cfg: &Config) {
    std::fs::write(
        crate::suite::read_only::path(&cfg.mock_dir),
        "tree workspace members at /earlier\ntest earlier_bin tests::earlier_case\n",
    )
    .unwrap();
}

fn names_a_failure(lines: &[String]) -> bool {
    lines.iter().any(|l| l.starts_with("failed tree:") || l.starts_with("failed test:"))
}

#[test]
fn a_verb_that_could_not_run_names_no_failure_of_an_earlier_report() {
    let tmp = mockspace_manifest::scratch::tempdir().unwrap();
    let cfg = project(tmp.path());
    an_earlier_report_failed(&cfg);
    // The verb ends 4 before its own run starts, so it writes nothing of its own.
    let script = tmp.path().join("engine.sh");
    crate::test_exec::write_executable(&script, "#!/bin/sh\nexit 4\n");
    let (r, lines) = run_with(&script, &cfg, None);
    assert_eq!(r, CheckResult::Fail);
    assert!(!names_a_failure(&lines), "an earlier report's failures named: {lines:?}");
    // Control: what the verb itself lists is named.
    let script = tmp.path().join("engine-that-lists.sh");
    crate::test_exec::write_executable(
        &script,
        &format!(
            "#!/bin/sh\necho 'test this_bin tests::this_case' > '{}'\nexit 1\n",
            crate::suite::read_only::path(&cfg.mock_dir).display()
        ),
    );
    let (_, lines) = run_with(&script, &cfg, None);
    assert!(lines.iter().any(|l| l == "failed test: tests::this_case in this_bin"), "{lines:?}");
}

#[test]
fn a_verb_that_cannot_be_started_names_no_failure_of_an_earlier_report() {
    let tmp = mockspace_manifest::scratch::tempdir().unwrap();
    let cfg = project(tmp.path());
    an_earlier_report_failed(&cfg);
    let program = tmp.path().join("engine");
    std::fs::write(&program, "not a program").unwrap();
    let (r, lines) = run_with(&program, &cfg, None);
    assert_eq!(r, CheckResult::Fail);
    assert!(!names_a_failure(&lines), "an earlier report's failures named: {lines:?}");
    // Nor does the next report, whose verb ends with a code and lists nothing of its own.
    let script = tmp.path().join("engine.sh");
    crate::test_exec::write_executable(&script, "#!/bin/sh\nexit 1\n");
    an_earlier_report_failed(&cfg);
    let (_, lines) = run_with(&script, &cfg, None);
    assert!(!names_a_failure(&lines), "an earlier report's failures named: {lines:?}");
}

#[test]
fn the_verb_gets_the_mock_directory_and_the_dependency_it_was_started_with() {
    let tmp = mockspace_manifest::scratch::tempdir().unwrap();
    let cfg = project(tmp.path());
    let cmd = command(Path::new("engine"), &cfg, Some("{ path = \"x\" }"));
    let args: Vec<String> = cmd.get_args().map(|a| a.to_string_lossy().into_owned()).collect();
    assert_eq!(args[0], "--dir");
    assert_eq!(Path::new(&args[1]), cfg.mock_dir);
    assert_eq!(&args[2 ..], ["--mockspace-lint-rules-dep", "{ path = \"x\" }", "test", "--read-only"]);
    let bare: Vec<String> = command(Path::new("engine"), &cfg, None)
        .get_args()
        .map(|a| a.to_string_lossy().into_owned())
        .collect();
    assert_eq!(&bare[2 ..], ["test", "--read-only"]);
}

#[test]
fn the_output_is_kept_in_a_file_that_each_report_rewrites() {
    let tmp = mockspace_manifest::scratch::tempdir().unwrap();
    let cfg = project(tmp.path());
    let script = tmp.path().join("engine.sh");
    crate::test_exec::write_executable(&script, "#!/bin/sh\necho out-line\necho err-line >&2\nexit 1\n");
    let (r, lines) = run_with(&script, &cfg, None);
    assert_eq!(r, CheckResult::Fail);
    let log = log_path(&cfg.mock_dir);
    assert!(lines.iter().any(|l| l.contains(&log.display().to_string())), "{lines:?}");
    let kept = std::fs::read_to_string(&log).unwrap();
    assert!(kept.contains("out-line") && kept.contains("err-line"), "{kept}");
    // A second report rewrites the file and does not append to it.
    let _ = run_with(&script, &cfg, None);
    assert_eq!(std::fs::read_to_string(&log).unwrap(), kept);
}
