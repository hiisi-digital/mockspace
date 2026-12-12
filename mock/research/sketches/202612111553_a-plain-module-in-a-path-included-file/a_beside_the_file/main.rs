// A file compiled in by `#[path]` declares a plain `mod nested;`. Here the module's source sits
// beside the included file: `inc/nested.rs`.
#[path = "inc/holder.rs"]
mod holder;

fn main() {
    holder::f();
}
