use crate as ucd;

/// A set of code points, kept as ranges in ascending order with at least one code
/// point between two of them.
///
/// ```
/// use runicode::charset::CharSet;
///
/// let digits = CharSet::from_ranges(vec![(0x30, 0x39)]);
/// let letters = CharSet::from_ranges(vec![(0x61, 0x7a)]);
/// let both = letters.union(&digits);
/// assert_eq!(both.ranges(), [(0x30, 0x39), (0x61, 0x7a)]);
/// assert_eq!(both.len(), 36);
/// ```
#[derive(Clone, Debug, PartialEq, Eq, Default, Hash)]
pub struct CharSet {
    ranges: Vec<(u32, u32)>,
}

impl CharSet {
    /// Returns the empty set.
    #[must_use]
    pub fn new() -> CharSet {
        CharSet { ranges: Vec::new() }
    }

    /// Returns the set of the code points in the ranges, each from its first to its
    /// last code point.
    ///
    /// The ranges can come in any order and can overlap. A range whose first code
    /// point is above its last one is left out.
    #[must_use]
    pub fn from_ranges(mut v: Vec<(u32, u32)>) -> CharSet {
        v.retain(|range| range.0 <= range.1);
        v.sort_unstable();
        let mut out: Vec<(u32, u32)> = Vec::with_capacity(v.len());
        for (a, b) in v {
            if let Some(last) = out.last_mut()
                && last.1.saturating_add(1) >= a
            {
                if b > last.1 {
                    last.1 = b;
                }
                continue;
            }
            out.push((a, b));
        }
        CharSet { ranges: out }
    }

    /// The ranges of the set, each from its first to its last code point, in
    /// ascending order.
    #[must_use]
    pub fn ranges(&self) -> &[(u32, u32)] {
        &self.ranges
    }

    /// Returns whether the set has no code points.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.ranges.is_empty()
    }

    /// The number of code points in the set.
    #[must_use]
    pub fn len(&self) -> u64 {
        self.ranges.iter().map(|r| u64::from(r.1 - r.0) + 1).sum()
    }

    /// Returns the code point of a set that has exactly one, and `None` for any
    /// other set.
    #[must_use]
    pub fn single_char(&self) -> Option<u32> {
        if self.ranges.len() == 1 && self.ranges[0].0 == self.ranges[0].1 {
            Some(self.ranges[0].0)
        } else {
            None
        }
    }

    /// Returns the code points that are in either set.
    #[must_use]
    pub fn union(&self, other: &CharSet) -> CharSet {
        let mut v = Vec::with_capacity(self.ranges.len() + other.ranges.len());
        v.extend_from_slice(&self.ranges);
        v.extend_from_slice(&other.ranges);
        CharSet::from_ranges(v)
    }

    /// Returns the code points from 0 to `max` that are not in the set.
    #[must_use]
    pub fn negate(&self, max: u32) -> CharSet {
        let mut out = Vec::with_capacity(self.ranges.len() + 1);
        let mut next = 0u32;
        let mut done = false;
        for &(a, b) in &self.ranges {
            if a > max {
                break;
            }
            if a > next {
                out.push((next, a - 1));
            }
            if b >= max {
                done = true;
                break;
            }
            next = b + 1;
        }
        if !done && next <= max {
            out.push((next, max));
        }
        CharSet { ranges: out }
    }

    /// Returns the code points of the set up to `max`.
    #[must_use]
    pub fn clamp(&self, max: u32) -> CharSet {
        let mut out = Vec::with_capacity(self.ranges.len());
        for &(a, b) in &self.ranges {
            if a > max {
                break;
            }
            out.push((a, b.min(max)));
        }
        CharSet { ranges: out }
    }

    /// Returns the code points that are in both sets.
    #[must_use]
    pub fn intersect(&self, other: &CharSet) -> CharSet {
        let mut out = Vec::new();
        let (mut i, mut j) = (0, 0);
        while i < self.ranges.len() && j < other.ranges.len() {
            let (a1, b1) = self.ranges[i];
            let (a2, b2) = other.ranges[j];
            let lo = a1.max(a2);
            let hi = b1.min(b2);
            if lo <= hi {
                out.push((lo, hi));
            }
            if b1 < b2 {
                i += 1;
            } else {
                j += 1;
            }
        }
        CharSet { ranges: out }
    }

    /// Returns the code points of this set up to `max` that are not in the other
    /// one.
    #[must_use]
    pub fn subtract(&self, other: &CharSet, max: u32) -> CharSet {
        self.intersect(&other.negate(max))
    }

    /// Returns the code points up to `max` that are in exactly one of the two sets.
    #[must_use]
    pub fn xor(&self, other: &CharSet, max: u32) -> CharSet {
        self.subtract(other, max).union(&other.subtract(self, max))
    }

    /// Returns the set with the code points that differ from one of its members only
    /// in case, as [`caseless_equivalents`] gives them for `mode`.
    ///
    /// A set whose members have no such code point comes back unchanged. Any other
    /// result holds no code point above [`CaseMode::max`].
    ///
    /// ```
    /// use runicode::MAX_UNICODE;
    /// use runicode::charset::{CaseMode, CharSet};
    ///
    /// let k = CharSet::from_ranges(vec![(0x6b, 0x6b)]);
    /// let closed = k.case_closure(CaseMode {
    ///     unicode: true,
    ///     restrict: false,
    ///     turkish: false,
    ///     max: MAX_UNICODE,
    /// });
    /// assert_eq!(closed.ranges(), [(0x4b, 0x4b), (0x6b, 0x6b), (0x212a, 0x212a)]);
    /// ```
    #[must_use]
    pub fn case_closure(&self, mode: CaseMode) -> CharSet {
        let mut extra: Vec<(u32, u32)> = Vec::new();
        for &(a, b) in &self.ranges {
            for &(c, set_id) in ucd::case_map_range(a, b) {
                for &o in ucd::case_set_by_id(set_id) {
                    if mode.allows(c, o) {
                        extra.push((o, o));
                    }
                }
            }
            if mode.turkish {
                for c in [0x49u32, 0x69, 0x130, 0x131] {
                    if c >= a && c <= b {
                        let partner = match c {
                            0x69 => 0x130,
                            0x130 => 0x69,
                            0x49 => 0x131,
                            _ => 0x49,
                        };
                        extra.push((partner, partner));
                    }
                }
            }
        }
        if extra.is_empty() {
            return self.clone();
        }
        extra.extend_from_slice(&self.ranges);
        CharSet::from_ranges(extra).clamp(mode.max)
    }
}

/// The pairs of code points that count as equal but for their case.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct CaseMode {
    /// Whether a pair can have a code point outside ASCII. Without it, only the ASCII
    /// letters have pairs, and those of [`CaseMode::turkish`].
    pub unicode: bool,
    /// Whether to leave out the pairs of an ASCII and a non-ASCII code point, such as
    /// `k` and `U+212A`. The pairs of [`CaseMode::turkish`] stay.
    pub restrict: bool,
    /// Whether `i` pairs with `U+0130` and `I` with `U+0131`, instead of `i` with
    /// `I`.
    pub turkish: bool,
    /// The last code point that a pair can add.
    pub max: u32,
}

impl CaseMode {
    fn allows(self, c: u32, o: u32) -> bool {
        if o > self.max {
            return false;
        }
        if !self.unicode && (c >= 128 || o >= 128) {
            return false;
        }
        if self.restrict && ((c < 128) != (o < 128)) {
            return false;
        }
        if self.turkish && is_turkish_i(c) && is_turkish_i(o) {
            return false;
        }
        true
    }
}

/// Returns whether a code point is one of the four that [`CaseMode::turkish`]
/// pairs: `I`, `i`, `U+0130`, and `U+0131`.
#[must_use]
pub fn is_turkish_i(c: u32) -> bool {
    matches!(c, 0x49 | 0x69 | 0x130 | 0x131)
}

/// Returns the code points that differ from `c` only in case, as `mode` pairs
/// them, in ascending order and with `c` among them.
///
/// The pairs are those of simple case folding, and those of
/// [`CaseMode::turkish`].
#[must_use]
pub fn caseless_equivalents(c: u32, mode: CaseMode) -> Vec<u32> {
    let mut out = vec![c];
    if mode.turkish && is_turkish_i(c) {
        let p = match c {
            0x69 => 0x130,
            0x130 => 0x69,
            0x49 => 0x131,
            _ => 0x49,
        };
        if p <= mode.max {
            out.push(p);
        }
        out.sort_unstable();
        return out;
    }
    if let Some(set) = ucd::case_set(c) {
        for &o in set {
            if o != c && mode.allows(c, o) {
                out.push(o);
            }
        }
    }
    out.sort_unstable();
    out
}
