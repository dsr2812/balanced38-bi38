//! Expanded coverage for the zero-free bijective base-38 codec.
//!
//! Public-API integration tests; no dependencies. Complements the six unit
//! tests in `src/lib.rs` and the independent Python oracle.

use bi38::Bi38;
use std::collections::HashSet;
use std::str::FromStr;

fn pow38(k: u32) -> u128 {
    let mut v = 1u128;
    for _ in 0..k {
        v *= 38;
    }
    v
}

fn repunit(k: u32) -> u128 {
    (pow38(k) - 1) / 37
}

fn splitmix64(mut x: u64) -> u64 {
    x = x.wrapping_add(0x9E37_79B9_7F4A_7C15);
    let mut z = x;
    z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
    z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
    z ^ (z >> 31)
}

#[test]
fn exhaustive_single_and_two_token_names() {
    for d in 1u8..=38 {
        let b = Bi38::new(vec![d]).expect("digit 1..=38");
        assert_eq!(b.len(), 1);
        assert!(!b.is_empty());
        assert_eq!(b.as_slice(), &[d]);
        assert_eq!(b.to_vec(), vec![d]);
        assert_eq!(b.to_string(), format!("{d:02}"));
        assert_eq!(b.checked_to_u64(), Some(u64::from(d)));
        assert_eq!(Bi38::from_str(&b.to_string()).unwrap(), b);
        assert_eq!(Bi38::try_from_u64(u64::from(d)), Some(b));
    }

    for a in 1u8..=38 {
        for b in 1u8..=38 {
            let digits = vec![a, b];
            let x = Bi38::new(digits.clone()).unwrap();
            let v = u64::from(a) * 38 + u64::from(b);
            assert_eq!(x.as_slice(), digits.as_slice());
            assert_eq!(x.len(), 2);
            assert_eq!(x.to_string(), format!("{a:02}-{b:02}"));
            assert_eq!(x.checked_to_u64(), Some(v));
            assert_eq!(Bi38::try_from_u64(v), Some(x));
            assert_eq!(Bi38::from_str(&x.to_string()).unwrap(), x);
            assert_eq!(Bi38::from_slice(&digits).unwrap(), x);
            assert_eq!(x.to_vec(), digits);
        }
    }
}

#[test]
fn repunit_range_and_u64_boundaries() {
    for k in 1..=12u32 {
        let low = repunit(k);
        let high = repunit(k + 1) - 1; // maximum k-token name
        assert!(high <= u128::from(u64::MAX));
        let low_u = u64::try_from(low).unwrap();
        let high_u = u64::try_from(high).unwrap();

        let b_low = Bi38::try_from_u64(low_u).unwrap();
        assert_eq!(b_low.as_slice(), vec![1u8; k as usize].as_slice());
        assert_eq!(b_low.len(), k as usize);
        assert_eq!(b_low.checked_to_u64(), Some(low_u));

        let b_high = Bi38::try_from_u64(high_u).unwrap();
        assert_eq!(b_high.as_slice(), vec![38u8; k as usize].as_slice());
        assert_eq!(b_high.checked_to_u64(), Some(high_u));

        if k > 1 {
            let below = Bi38::try_from_u64(low_u - 1).unwrap();
            assert!(below.len() < k as usize);
        }
    }

    // R_13 is the smallest 13-token name and fits u64; the all-38 13-token
    // name exceeds u64 and checked_to_u64 must refuse rather than wrap.
    let r13 = repunit(13);
    assert!(r13 <= u128::from(u64::MAX));
    let r13_u = u64::try_from(r13).unwrap();
    let b13 = Bi38::try_from_u64(r13_u).unwrap();
    assert_eq!(b13.as_slice(), &[1u8; 13]);
    assert_eq!(b13.len(), 13);
    assert_eq!(b13.checked_to_u64(), Some(r13_u));

    let all38_12 = Bi38::new(vec![38u8; 12]).unwrap();
    assert_eq!(
        all38_12.checked_to_u64(),
        Some(u64::try_from(repunit(13) - 1).unwrap())
    );
    let all38_13 = Bi38::new(vec![38u8; 13]).unwrap();
    assert_eq!(all38_13.checked_to_u64(), None);
    assert!(pow38(13) > u128::from(u64::MAX));

    // u64 extremes round-trip through 13 tokens.
    for n in [1u64, 38, 39, u64::MAX - 1, u64::MAX] {
        let b = Bi38::try_from_u64(n).unwrap();
        assert_eq!(b.checked_to_u64(), Some(n));
        assert_eq!(Bi38::from_str(&b.to_string()).unwrap(), b);
    }
    assert_eq!(Bi38::try_from_u64(u64::MAX).unwrap().len(), 13);
}

#[test]
fn deterministic_random_round_trips() {
    let mut state = 0x1234_5678_9ABC_DEF0u64;
    let mut seen = HashSet::new();
    let mut count = 0u32;
    for i in 0..100_000u32 {
        state = splitmix64(state);
        if state == 0 {
            continue;
        }
        let b = Bi38::try_from_u64(state).expect("positive");
        assert_eq!(b.checked_to_u64(), Some(state));
        let s = b.to_string();
        let parsed = Bi38::from_str(&s).unwrap();
        assert_eq!(parsed, b);
        assert_eq!(b.len(), s.split('-').count());
        assert!(b.len() <= 13);
        assert!(b.as_slice().iter().all(|d| (1..=38).contains(d)));
        assert_eq!(Bi38::new(b.to_vec()).unwrap(), b);
        assert_eq!(Bi38::from_slice(b.as_slice()).unwrap(), b);
        if i < 1000 {
            assert!(seen.insert(s));
        }
        count += 1;
    }
    assert_eq!(count, 100_000);
}

#[test]
fn parser_refusal_and_limit_matrix() {
    let bad = [
        "", "-", "--", "0", "00", "000", "0001", "39", "99", "001", "01-", "-01",
        "01--01", "01-00", "00-01", "01-39", "38-01-", "1", "1-1", "01-1",
        "1-01", "+01", "01+02", " 01", "01 ", "01\t02", "01\n", "01_02",
        "01.02", "０１", "0１", "01-0１", "001-01", "01-001",
    ];
    for &s in &bad {
        assert!(Bi38::from_str(s).is_err(), "accepted bad name: {s:?}");
    }

    for s in ["01", "38", "01-01", "38-38", "01-38", "38-01"] {
        let b = Bi38::from_str(s).unwrap();
        assert_eq!(b.to_string(), s);
        assert!(b.checked_to_u64().is_some());
    }

    let sixteen = std::iter::repeat("01").take(16).collect::<Vec<_>>().join("-");
    let b16 = Bi38::from_str(&sixteen).unwrap();
    assert_eq!(b16.len(), 16);
    assert_eq!(b16.checked_to_u64(), None);
    assert_eq!(b16.to_string(), sixteen);

    let seventeen = std::iter::repeat("01").take(17).collect::<Vec<_>>().join("-");
    assert!(Bi38::from_str(&seventeen).is_err());

    let wide38 = std::iter::repeat("38").take(16).collect::<Vec<_>>().join("-");
    let b38 = Bi38::from_str(&wide38).unwrap();
    assert_eq!(b38.as_slice(), &[38u8; 16]);
    assert_eq!(b38.checked_to_u64(), None);
    assert_eq!(b38.to_string(), wide38);
}

#[test]
fn constructors_and_api_edges() {
    for bad in [
        vec![],
        vec![0],
        vec![39],
        vec![255],
        vec![1; 17],
    ] {
        assert!(Bi38::new(bad.clone()).is_err());
        assert!(Bi38::from_slice(&bad).is_err());
    }

    for good in [vec![1], vec![38], vec![1; 16], vec![38; 16]] {
        let a = Bi38::new(good.clone()).unwrap();
        let b = Bi38::from_slice(&good).unwrap();
        assert_eq!(a, b);
        assert_eq!(a.as_slice(), good.as_slice());
        assert_eq!(a.to_vec(), good);
        assert!(!a.is_empty());
        assert_eq!(a.len(), good.len());
        assert_eq!(a.to_string().split('-').count(), good.len());
    }

    let a = Bi38::try_from_u64(1445).unwrap();
    let b = a;
    let c = a.clone();
    assert_eq!(a, b);
    assert_eq!(a, c);
    assert_eq!(a.to_string(), "38-01");
    assert_eq!(a.checked_to_u64(), Some(1445));
    assert_eq!(Bi38::try_from_u64(0), None);
}

#[test]
fn wide_and_over_u64_limits() {
    // 13-token [2;13] already exceeds u64 (2 * R_13 > u64::MAX).
    let b2 = Bi38::new(vec![2u8; 13]).unwrap();
    assert_eq!(b2.checked_to_u64(), None);
    let b1_14 = Bi38::new(vec![1u8; 14]).unwrap();
    assert_eq!(b1_14.checked_to_u64(), None);
    let b1_16 = Bi38::new(vec![1u8; 16]).unwrap();
    assert_eq!(b1_16.checked_to_u64(), None);
    assert_eq!(b1_16.len(), 16);
    assert!(!b1_16.is_empty());
    assert_eq!(b1_16.to_string().split('-').count(), 16);
    assert_eq!(Bi38::from_str(&b1_16.to_string()).unwrap(), b1_16);
}
