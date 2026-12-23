//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! The hooks the gate only passes on to the repository's own.
//!
//! While `core.hooksPath` points at the gate's directory, git reads no hook of the repository's
//! own directory, so a hook that belongs to one repository (the copy of the files of a data ref's
//! instance before git writes over them) is put there and reached through a hook of the gate's
//! that runs it. The gate's directory is shared by every repository on the machine, so the hook
//! names no repository and carries no policy: it finds the repository's git directory from what
//! git gives a hook, without starting a program, and hands over. An event like
//! `reference-transaction` fires on every move of a reference in every repository that points
//! here, so the hook that finds nothing to run ends at once.

use crate::gate::{MANAGED_MARKER, SHOOK_KEEPS};

/// The events the gate passes on and does nothing else with.
pub const CHAIN_HOOKS: &[&str] = &["reference-transaction", "post-checkout"];

/// The script of the gate's hook for `name`, one of [`CHAIN_HOOKS`].
#[must_use]
pub fn chain_hook(name: &str, hook_version: u32) -> String {
    format!(
        r##"#!/bin/sh
{MANAGED_MARKER}
# mockspace durable gate ({name}), v{hook_version}. Do not edit; rewritten on each
# `mock` run. Runs the repository's own hook, which git does not read while
# core.hooksPath points here, and does nothing else.
# git runs a hook in the top of the work tree, or in the git directory of a bare
# repository, with GIT_DIR set where that is not `.git` there.
gd=${{GIT_DIR:-.git}}
if [ -f "$gd" ]; then
    read -r _ gd < "$gd" || exit 0
fi
if [ -f "$gd/commondir" ]; then
    read -r common < "$gd/commondir" || exit 0
    case "$common" in /*) gd=$common ;; *) gd="$gd/$common" ;; esac
fi
own="$gd/hooks/{name}"
[ -x "$own" ] || exit 0
{SHOOK_KEEPS}
if [ -d "$gd/shook" ]; then
    if ms_shook_keeps "$gd" {name}; then
        exit 0
    fi
    # the engine's hook stands here and chains the person's, which git-shook
    # adopted and runs as an entry: the engine's hook runs, its chained run does not.
    # Only where the hook that stands here carries the data refs' exact line naming
    # the chained one: a hook of anybody else's that took its place has no chained
    # run to skip
    if grep -qxF '# chains: {name}.chained' "$own" 2>/dev/null && ms_shook_keeps_chained "$gd" {name}; then
        MOCKSPACE_CHAINED_RAN=1
        export MOCKSPACE_CHAINED_RAN
    fi
fi
exec "$own" "$@"
"##
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    // Mutation: drop the hand-over; a hook of the repository's own is then never run while the gate
    // holds the key.
    #[test]
    fn the_chain_hook_hands_over_and_names_no_repository() {
        for name in CHAIN_HOOKS {
            let h = chain_hook(name, 3);
            assert!(
                h.contains(MANAGED_MARKER),
                "the installer cannot tell it is its own"
            );
            assert!(h.contains("exec \"$own\" \"$@\""), "{h}");
            assert!(
                !h.contains("data-refs"),
                "the shared hook carries a repository's policy: {h}"
            );
            let f = std::env::temp_dir().join(format!("ms_chain_{name}_{}.sh", std::process::id()));
            std::fs::write(&f, &h).unwrap();
            let out = std::process::Command::new("sh")
                .arg("-n")
                .arg(&f)
                .output()
                .unwrap();
            let _ = std::fs::remove_file(&f);
            assert!(
                out.status.success(),
                "sh -n rejected {name}: {}",
                String::from_utf8_lossy(&out.stderr)
            );
        }
    }

    /// A clone where git-shook holds the key and adopted a `post-checkout` that is now the
    /// `.chained` file, with `hooks/post-checkout` holding `own`, which logs the variable it sees.
    /// Returns what that hook saw, `none` where it never ran.
    fn seen_by_the_hook_at_the_event(own: &str) -> String {
        let tmp = crate::scratch::tempdir().unwrap();
        let repo = tmp.path();
        let git = |args: &[&str]| {
            let out = std::process::Command::new("git")
                .args(args)
                .current_dir(repo)
                .output()
                .unwrap();
            assert!(
                out.status.success(),
                "git {args:?}: {}",
                String::from_utf8_lossy(&out.stderr)
            );
        };
        git(&["init", "-q"]);
        let shook = repo.join(".git/shook");
        for dir in ["hooks", "entries/post-checkout", "kept"] {
            std::fs::create_dir_all(shook.join(dir)).unwrap();
        }
        git(&[
            "config",
            "--local",
            "core.hooksPath",
            &shook.join("hooks").display().to_string(),
        ]);
        std::fs::write(shook.join("entries/post-checkout/00-existing"), "").unwrap();
        std::fs::write(shook.join("kept/post-checkout"), "the person's hook\n").unwrap();
        let hooks = repo.join(".git/hooks");
        std::fs::create_dir_all(&hooks).unwrap();
        std::fs::write(hooks.join("post-checkout.chained"), "the person's hook\n").unwrap();
        let log = repo.join("seen.log");
        let body = own.replace("LOG", &log.display().to_string());
        crate::exec::write_executable(&hooks.join("post-checkout"), body).unwrap();
        let script = repo.join("durable-post-checkout");
        crate::exec::write_executable(&script, chain_hook("post-checkout", 3)).unwrap();

        let out = std::process::Command::new("sh")
            .arg(&script)
            .args(["a", "b", "1"])
            .current_dir(repo)
            .output()
            .unwrap();
        assert!(
            out.status.success(),
            "{}",
            String::from_utf8_lossy(&out.stderr)
        );
        std::fs::read_to_string(&log)
            .map(|t| t.trim().to_string())
            .unwrap_or_else(|_| "none".to_string())
    }

    // Mutation: set the variable without asking whether `hooks/<event>` is the engine's hook; a hook
    // of somebody else's that took its place is then told a chained run already happened.
    #[test]
    fn the_chain_hook_tells_only_the_engines_own_hook_that_the_chained_one_ran() {
        let elses = "#!/bin/sh\necho \"seen=${MOCKSPACE_CHAINED_RAN:-unset}\" >> 'LOG'\n";
        assert_eq!(
            seen_by_the_hook_at_the_event(elses),
            "seen=unset",
            "a hook that is not the engine's is told nothing"
        );
        // control: the engine's hook names the chained one on its `# chains:` line and is told
        let engines = "#!/bin/sh\n# chains: post-checkout.chained\necho \"seen=${MOCKSPACE_CHAINED_RAN:-unset}\" >> 'LOG'\n";
        assert_eq!(seen_by_the_hook_at_the_event(engines), "seen=1");
    }

    // Mutation: match any line that starts with `# chains: `; a hook that names another file, or
    // carries the engine's words on a longer line, is then told a chained run already happened.
    #[test]
    fn a_chains_line_that_is_not_the_engines_exact_line_is_told_nothing() {
        for line in [
            "# chains: post-checkout.other",
            "# chains: post-checkout.chained and more",
            "# chains: post-checkout.chainedX",
            "  # chains: post-checkout.chained",
            "# chains: pre-commit.chained",
        ] {
            let own = format!(
                "#!/bin/sh\n{line}\necho \"seen=${{MOCKSPACE_CHAINED_RAN:-unset}}\" >> 'LOG'\n"
            );
            assert_eq!(
                seen_by_the_hook_at_the_event(&own),
                "seen=unset",
                "{line:?} is not the engine's line"
            );
        }
    }
}
