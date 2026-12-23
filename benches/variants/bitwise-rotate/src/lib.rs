//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! Rotate-based mixer. Uses rotate-left rather than logical right
//! shifts in the avalanche steps, exercising the cpu's ROT
//! instruction. Functionally distinct from the multiply-xor variant.

use mockspace_bench_core::{FfiBenchCall, abi_hash, timed};

#[inline(always)]
fn mix(input: u64) -> u64 {
    let mut x = input;
    x ^= x.rotate_left(31);
    x = x.wrapping_mul(0xBF58476D1CE4E5B9);
    x ^= x.rotate_left(17);
    x = x.wrapping_mul(0x94D049BB133111EB);
    x ^ x.rotate_left(13)
}

/// One call of the variant, timed.
///
/// # Safety
///
/// `input_ptr` points at a readable `u64` and `output_ptr` at a writable one, both aligned, for the
/// whole call. The harness hands buffers of the sizes the bench declares.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn bench_entry(
    input_ptr: *const u8,
    output_ptr: *mut u8,
    _n: usize,
) -> FfiBenchCall {
    let input = unsafe { &*(input_ptr as *const u64) };
    let output = unsafe { &mut *(output_ptr as *mut u64) };
    timed! {
        run { *output = mix(*input); }
    }
}

#[unsafe(no_mangle)]
pub extern "C" fn bench_name() -> *const u8 {
    c"bitwise-rotate".as_ptr().cast()
}

#[unsafe(no_mangle)]
pub extern "C" fn bench_abi_hash() -> u64 {
    abi_hash()
}

/// The bytes `bench_entry` writes through its output pointer, which the
/// harness checks against the routine's output buffer before calling it.
#[unsafe(no_mangle)]
pub extern "C" fn bench_output_size(_n: usize) -> usize {
    core::mem::size_of::<u64>()
}
