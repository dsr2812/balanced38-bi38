//! Zero-free bijective base-38 names.
//!
//! A `Bi38` is a non-empty digit string with digits in `1..=38`; it has no
//! zero value. Names display as two-digit tokens joined by hyphens
//! (`01-01` is 39). The type is `no_std` with `alloc` and has no normal
//! dependencies.

#![no_std]
#![forbid(unsafe_code)]
#![deny(missing_docs)]
extern crate alloc;

use alloc::vec::Vec;
use core::fmt;
use core::str::FromStr;

/// A zero-free bijective base-38 name.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Bi38 {
    digits: [u8; 16],
    len: usize,
}

impl Bi38 {
    /// Build from a digit vector; digits must be `1..=38`, non-empty and at
    /// most 16 long.
    pub fn new(digits_vec: Vec<u8>) -> Result<Self, &'static str> {
        Self::from_slice(&digits_vec)
    }

    /// Borrowing constructor with the same validation as [`Bi38::new`].
    pub fn from_slice(digits_slice: &[u8]) -> Result<Self, &'static str> {
        if digits_slice.is_empty() {
            return Err("Bi38 sequence cannot be empty");
        }
        if digits_slice.len() > 16 {
            return Err("Bi38 sequence exceeds 16 digits");
        }
        let mut digits = [0u8; 16];
        for (i, &d) in digits_slice.iter().enumerate() {
            if !(1..=38).contains(&d) {
                return Err("Bi38 digits must be 1..=38");
            }
            digits[i] = d;
        }
        Ok(Self { digits, len: digits_slice.len() })
    }

    /// The honest constructor: `None` for zero, `Some` for a positive `u64`.
    pub fn try_from_u64(mut n: u64) -> Option<Self> {
        if n == 0 {
            return None;
        }
        let mut buffer = [0u8; 16];
        let mut len = 0;
        while n > 0 {
            let rem = (n - 1) % 38;
            buffer[len] = (rem + 1) as u8;
            len += 1;
            n = (n - 1) / 38;
        }
        let mut digits = [0u8; 16];
        for i in 0..len {
            digits[i] = buffer[len - 1 - i];
        }
        Some(Self { digits, len })
    }

    /// Checked fold to `u64`: `None` for an empty, over-13-digit,
    /// out-of-range or overflowing value.
    pub fn checked_to_u64(&self) -> Option<u64> {
        if self.len == 0 || self.len > 13 {
            return None;
        }
        let mut n = 0u64;
        for i in 0..self.len {
            let d = self.digits[i];
            if !(1..=38).contains(&d) {
                return None;
            }
            n = n.checked_mul(38)?.checked_add(u64::from(d))?;
        }
        Some(n)
    }

    /// The digits, most significant first.
    pub fn as_slice(&self) -> &[u8] {
        &self.digits[..self.len]
    }

    /// A heap copy of the digits.
    pub fn to_vec(&self) -> Vec<u8> {
        self.as_slice().to_vec()
    }

    /// Number of tokens (always at least 1).
    pub fn len(&self) -> usize {
        self.len
    }

    /// Always `false`: the type has no empty value.
    pub fn is_empty(&self) -> bool {
        false
    }
}

impl fmt::Display for Bi38 {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        for i in 0..self.len {
            write!(f, "{:02}", self.digits[i])?;
            if i < self.len - 1 {
                write!(f, "-")?;
            }
        }
        Ok(())
    }
}

impl FromStr for Bi38 {
    type Err = &'static str;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        if s.is_empty() {
            return Err("Bi38 name cannot be empty");
        }
        let mut digits = [0u8; 16];
        let mut len = 0;
        for part in s.split('-') {
            if part.len() != 2 || !part.bytes().all(|b| b.is_ascii_digit()) {
                return Err("Bi38 tokens must be two digits");
            }
            let d: u8 = part.parse().map_err(|_| "Bi38 token is not a number")?;
            if !(1..=38).contains(&d) {
                return Err("Bi38 digits must be 1..=38");
            }
            if len == 16 {
                return Err("Bi38 sequence exceeds 16 digits");
            }
            digits[len] = d;
            len += 1;
        }
        Self::from_slice(&digits[..len])
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use alloc::string::String;
    use alloc::string::ToString;
    use alloc::vec;

    #[test]
    fn zero_has_no_name() {
        assert_eq!(Bi38::try_from_u64(0), None);
        assert!(Bi38::from_str("00").is_err());
        assert!(Bi38::from_str("0").is_err());
        assert!(Bi38::from_str("").is_err());
    }

    #[test]
    fn small_values_round_trip() {
        for n in 1..=1000u64 {
            let b = Bi38::try_from_u64(n).expect("positive");
            assert_eq!(b.checked_to_u64(), Some(n));
            assert_eq!(Bi38::from_str(&b.to_string()).expect("parse"), b);
        }
        assert_eq!(Bi38::try_from_u64(1).unwrap().to_string(), "01");
        assert_eq!(Bi38::try_from_u64(38).unwrap().to_string(), "38");
        assert_eq!(Bi38::try_from_u64(39).unwrap().to_string(), "01-01");
        assert_eq!(Bi38::try_from_u64(u64::MAX).unwrap().checked_to_u64(), Some(u64::MAX));
    }

    #[test]
    fn invalid_digits_and_lengths_are_refused() {
        assert!(Bi38::new(vec![]).is_err());
        assert!(Bi38::new(vec![0]).is_err());
        assert!(Bi38::new(vec![39]).is_err());
        assert!(Bi38::new(vec![1; 17]).is_err());
        assert!(Bi38::from_str("01-").is_err());
        assert!(Bi38::from_str("01--01").is_err());
        assert!(Bi38::from_str("1").is_err());
        assert!(Bi38::from_str("39").is_err());
    }

    #[test]
    fn wide_and_parse_limits() {
        // 16 tokens is constructible; checked_to_u64 refuses it.
        let wide = Bi38::new(vec![1; 16]).expect("16 tokens are valid");
        assert_eq!(wide.checked_to_u64(), None);

        // 17 tokens is refused by the parser.
        let mut seventeen = String::new();
        for i in 0..17 {
            if i > 0 {
                seventeen.push('-');
            }
            seventeen.push_str("01");
        }
        assert!(Bi38::from_str(&seventeen).is_err());

        // Leading zeros and empty tokens are refused.
        for bad in ["001", "00", "01-00", "0-1", "01-"] {
            assert!(Bi38::from_str(bad).is_err(), "{bad}");
        }

        // R_4 = 56,355 is the first 4-token name; 10,000 is 3 tokens.
        assert_eq!(
            Bi38::try_from_u64(10_000)
                .unwrap()
                .to_string()
                .split('-')
                .count(),
            3
        );
        let r4 = Bi38::try_from_u64(56_355).unwrap();
        assert_eq!(r4.to_string().split('-').count(), 4);
        assert_eq!(r4.checked_to_u64(), Some(56_355));
        assert!(56_355 > 10_000);
    }

    #[test]
    fn repunit_and_range() {
        let mut r = 0u64;
        for k in 1..=10u64 {
            r = r.saturating_mul(38).saturating_add(1);
            let b = Bi38::try_from_u64(r).expect("repunit is positive");
            assert_eq!(b.as_slice(), alloc::vec![1u8; k as usize].as_slice());
            assert_eq!(b.to_string().split('-').count(), k as usize);
        }

        let mut low = 0u64;
        for k in 1..=4u64 {
            low = low.saturating_mul(38).saturating_add(1);
            let high = low.saturating_mul(38); // R_{k+1} - 1
            let bhigh = Bi38::try_from_u64(high).expect("the range high is positive");
            assert_eq!(bhigh.as_slice(), alloc::vec![38u8; k as usize].as_slice());
            assert_eq!(bhigh.to_string().split('-').count(), k as usize);
            if k > 1 {
                let below = Bi38::try_from_u64(low - 1).expect("below the range is positive");
                assert!(below.to_string().split('-').count() < k as usize);
            }
            let mut count = 0u64;
            for n in low..=high {
                let b = Bi38::try_from_u64(n).expect("range is positive");
                assert_eq!(b.to_string().split('-').count(), k as usize);
                count += 1;
            }
            assert_eq!(count, 38u64.pow(k as u32));
        }
    }

    #[test]
    fn palindromes_under_10000_are_301() {
        let mut count = 0usize;
        for n in 1..=10_000u64 {
            let b = Bi38::try_from_u64(n).expect("positive");
            let s = b.to_string();
            let parts: Vec<&str> = s.split('-').collect();
            if parts.iter().eq(parts.iter().rev()) {
                count += 1;
            }
        }
        assert_eq!(count, 301);
    }
}
