#[test]
fn a_large_one_is_refused() {
    trybuild::TestCases::new().compile_fail("tests/ui/*.rs");
}
