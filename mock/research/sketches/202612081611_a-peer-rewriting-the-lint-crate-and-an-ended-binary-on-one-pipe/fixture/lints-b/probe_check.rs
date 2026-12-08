//! The lint file of the second worktree: declares no lint, and carries one test that fails.

#[test]
fn the_lint_file_of_the_second_worktree_fails() {
    panic!("the failing test of the second worktree");
}
