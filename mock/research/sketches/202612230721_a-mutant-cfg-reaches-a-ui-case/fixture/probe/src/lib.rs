pub trait Small {}
impl Small for u8 {}

#[cfg(not(probe_mutant = "bound"))]
pub fn takes<T: Small>(_: T) {}
#[cfg(probe_mutant = "bound")]
pub fn takes<T>(_: T) {}

pub fn sum(a: u32, b: u32) -> u32 {
    if cfg!(probe_mutant = "sum") { a } else { a + b + other::one() - 1 }
}

pub fn unread() -> u32 {
    if cfg!(probe_mutant = "silent") { 1 } else { 0 }
}
