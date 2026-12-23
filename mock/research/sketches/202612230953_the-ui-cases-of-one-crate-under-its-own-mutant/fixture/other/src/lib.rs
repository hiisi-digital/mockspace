pub trait Small {}
impl Small for u8 {}

#[cfg(not(ws_mutant = "shared"))]
pub fn takes<T: Small>(_: T) {}
#[cfg(ws_mutant = "shared")]
pub fn takes<T>(_: T) {}
