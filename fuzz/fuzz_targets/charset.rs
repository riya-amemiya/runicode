#![no_main]

use libfuzzer_sys::fuzz_target;
use runicode::charset::{CaseMode, CharSet, caseless_equivalents};

const MAX: u32 = 0x2fff;

fn set(bytes: &[u8]) -> CharSet {
    CharSet::from_ranges(
        bytes
            .as_chunks()
            .0
            .iter()
            .map(|&[low, high, length]| {
                let start = u32::from(u16::from_le_bytes([low, high])) & MAX;
                (start, (start + u32::from(length)).min(MAX))
            })
            .collect(),
    )
}

fn members(set: &CharSet) -> Vec<bool> {
    assert!(set.ranges().iter().all(|range| range.0 <= range.1));
    assert!(
        set.ranges()
            .windows(2)
            .all(|pair| pair[0].1 + 1 < pair[1].0)
    );
    let mut found = vec![false; MAX as usize + 1];
    for &(start, end) in set.ranges() {
        found[start as usize..=end as usize].fill(true);
    }
    assert_eq!(
        set.len(),
        found.iter().filter(|&&member| member).count() as u64
    );
    found
}

fn check(result: &CharSet, left: &[bool], right: &[bool], rule: fn(bool, bool) -> bool) {
    let expected: Vec<bool> = left.iter().zip(right).map(|(&a, &b)| rule(a, b)).collect();
    assert_eq!(members(result), expected);
}

fuzz_target!(|bytes: &[u8]| {
    let Some((&flags, rest)) = bytes.split_first() else {
        return;
    };
    let (left, right) = rest.split_at(rest.len() / 2);
    let (left, right) = (set(left), set(right));
    let (in_left, in_right) = (members(&left), members(&right));
    check(&left.union(&right), &in_left, &in_right, |a, b| a || b);
    check(&left.intersect(&right), &in_left, &in_right, |a, b| a && b);
    check(&left.subtract(&right, MAX), &in_left, &in_right, |a, b| {
        a && !b
    });
    check(&left.xor(&right, MAX), &in_left, &in_right, |a, b| a != b);
    check(&left.negate(MAX), &in_left, &in_right, |a, _| !a);

    let mode = CaseMode {
        unicode: flags & 1 != 0,
        restrict: flags & 2 != 0,
        turkish: flags & 4 != 0,
        max: MAX,
    };
    let mut closed = in_left.clone();
    for c in (0..=MAX).filter(|&c| in_left[c as usize]) {
        for other in caseless_equivalents(c, mode) {
            closed[other as usize] = true;
        }
    }
    assert_eq!(members(&left.case_closure(mode)), closed);
});
