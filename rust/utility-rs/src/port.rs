//! The Rust port of `Loowpy/UI/Utility/`.
//!
//! Replace each `unimplemented!` with the port of the source function. Return `Err` where
//! the source throws or raises: the caller gets an error there too. After changing a
//! signature, run `rust-anything refresh` to regenerate the bindings. `rust-anything diff` checks
//! behavior against what the source recorded.

#![forbid(unsafe_code)]

/// Port of `GetScaledNumber` (`Loowpy/UI/Utility/WindowScaling.cs:10`).
pub fn get_scaled_number(number: i64) -> Result<i64, String> {
    let _ = &number;
    unimplemented!("port `GetScaledNumber` from Loowpy/UI/Utility/WindowScaling.cs")
}
