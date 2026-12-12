// The same, with the module's source under a directory named for the included file, as a
// non-`mod.rs` module file has it: `inc/holder/nested.rs`.
#[path = "inc/holder.rs"]
mod holder;

fn main() {
    holder::f();
}
