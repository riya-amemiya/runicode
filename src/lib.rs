//! Unicode 18.0.0 data: general categories, scripts and script extensions,
//! binary properties, grapheme, sentence, and word breaks, ages, bidi classes,
//! joining types, case folding, canonical decomposition and composition,
//! Normalization Form C, and the IDNA mapping of UTS #46, with the property
//! names of PCRE2 and of Unicode.
//! The [`charset`] module holds sets of code point ranges built from them.
//!
//! ```
//! use runicode::charset::CharSet;
//! use runicode::{
//!     GeneralCategory, Property, Script, general_category, lookup_property_name, nfc,
//!     property_ranges,
//! };
//!
//! assert_eq!(general_category(0x41), GeneralCategory::UppercaseLetter);
//! assert_eq!(nfc("e\u{301}"), "\u{e9}");
//!
//! let property = lookup_property_name(b"greek").unwrap();
//! assert_eq!(property, Property::Script(Script::Greek));
//! let greek = CharSet::from_ranges(property_ranges(property));
//! assert!(greek.ranges().contains(&(0x3a3, 0x3e1)));
//! ```
//!
//! # Code points
//!
//! A code point is a `u32`, so a surrogate is one too, and every function
//! takes any `u32`. A value above [`MAX_UNICODE`] has no property: a function
//! returns `None`, `false`, or the default value that its documentation names.
//!
//! # Panics
//!
//! No function of this crate panics.
//!
//! # New versions of Unicode
//!
//! A new version of Unicode can add values to a property. The enums of such
//! properties are non-exhaustive, and a new variant goes to the end of its
//! enum. [`GeneralCategory`], [`CategoryGroup`], and [`Idna`] are exhaustive.

/// Sets of code point ranges, with case closure.
pub mod charset;
mod tables;
#[cfg(test)]
mod tests;
mod values;

use tables as t;
pub use tables::{BinaryProperty, Script};
pub use values::{
    Age, BidiClass, CategoryGroup, GeneralCategory, GraphemeBreak, Idna, JoiningType, Property,
    SentenceBreak, WordBreak,
};

/// The last code point, `U+10FFFF`.
pub const MAX_UNICODE: u32 = 0x10_ffff;

fn lookup<T: Copy>(table: &[(u32, u32, T)], c: u32) -> Option<T> {
    let idx = table.partition_point(|r| r.1 < c);
    match table.get(idx) {
        Some(r) if r.0 <= c => Some(r.2),
        _ => None,
    }
}

/// Returns the general category of a code point.
///
/// It is [`GeneralCategory::Unassigned`] above [`MAX_UNICODE`].
#[must_use]
pub fn general_category(c: u32) -> GeneralCategory {
    lookup(t::GENERAL_CATEGORY, c).unwrap_or(GeneralCategory::Unassigned)
}

/// Returns the script of a code point, its value of the property `Script`.
///
/// It is [`Script::Unknown`] for an unassigned, private-use, or surrogate code
/// point, and above [`MAX_UNICODE`].
#[must_use]
pub fn script(c: u32) -> Script {
    lookup(t::SCRIPT, c).unwrap_or(Script::Unknown)
}

/// Returns the scripts that use a code point, its value of the property
/// `Script_Extensions`, when `ScriptExtensions.txt` lists it.
///
/// The slice is empty for any other code point, whose only script is that of
/// [`script`].
///
/// ```
/// use runicode::{Script, script, script_extensions};
///
/// assert_eq!(script(0x30fc), Script::Common);
/// assert_eq!(script_extensions(0x30fc), [Script::Hiragana, Script::Katakana]);
/// assert_eq!(script_extensions(0x61), []);
/// ```
#[must_use]
pub fn script_extensions(c: u32) -> &'static [Script] {
    match lookup(t::SCRIPT_EXTENSIONS, c) {
        Some(i) => t::SCRIPT_EXTENSION_LISTS[usize::from(i)],
        None => &[],
    }
}

/// Returns the value of the property `Grapheme_Cluster_Break` of a code point, or
/// [`GraphemeBreak::ExtendedPictographic`] when the code point has the property
/// `Extended_Pictographic`.
///
/// It is [`GraphemeBreak::Other`] above [`MAX_UNICODE`].
#[must_use]
pub fn grapheme_break(c: u32) -> GraphemeBreak {
    lookup(t::GRAPHEME_BREAK, c).unwrap_or(GraphemeBreak::Other)
}

/// Returns whether no boundary of a grapheme cluster falls between two
/// neighbors with these values, by the rules of
/// [UAX #29](https://www.unicode.org/reports/tr29/) for extended grapheme
/// clusters without the one that joins Indic conjuncts.
///
/// Two of the pairs that join also depend on the text before them, which the
/// caller checks:
///
/// - [`GraphemeBreak::Zwj`] and [`GraphemeBreak::ExtendedPictographic`] join only
///   when the text before the joiner ends in an `Extended_Pictographic` character
///   with any number of [`GraphemeBreak::Extend`] after it.
/// - Two [`GraphemeBreak::RegionalIndicator`] join only when the run of them that
///   ends at the left one has an odd length.
///
/// ```
/// use runicode::{grapheme_break, grapheme_joins};
///
/// assert!(grapheme_joins(grapheme_break(0x65), grapheme_break(0x301)));
/// assert!(!grapheme_joins(grapheme_break(0x65), grapheme_break(0x66)));
/// ```
#[must_use]
pub fn grapheme_joins(left: GraphemeBreak, right: GraphemeBreak) -> bool {
    JOINED_AFTER[left as usize] & (1 << right as u32) != 0
}

static JOINED_AFTER: [u32; GRAPHEME_BREAKS.len()] = {
    let mut out = [0; GRAPHEME_BREAKS.len()];
    let mut left = 0;
    while left < out.len() {
        let mut right = 0;
        while right < out.len() {
            if joins(GRAPHEME_BREAKS[left], GRAPHEME_BREAKS[right]) {
                out[GRAPHEME_BREAKS[left] as usize] |= 1 << GRAPHEME_BREAKS[right] as u32;
            }
            right += 1;
        }
        left += 1;
    }
    out
};

const GRAPHEME_BREAKS: [GraphemeBreak; 15] = [
    GraphemeBreak::Cr,
    GraphemeBreak::Lf,
    GraphemeBreak::Control,
    GraphemeBreak::Extend,
    GraphemeBreak::Prepend,
    GraphemeBreak::SpacingMark,
    GraphemeBreak::L,
    GraphemeBreak::V,
    GraphemeBreak::T,
    GraphemeBreak::Lv,
    GraphemeBreak::Lvt,
    GraphemeBreak::RegionalIndicator,
    GraphemeBreak::Other,
    GraphemeBreak::Zwj,
    GraphemeBreak::ExtendedPictographic,
];

const fn joins(left: GraphemeBreak, right: GraphemeBreak) -> bool {
    use GraphemeBreak::{
        Control, Cr, Extend, ExtendedPictographic, L, Lf, Lv, Lvt, Prepend, RegionalIndicator,
        SpacingMark, T, V, Zwj,
    };
    match (left, right) {
        (Cr, Lf) => true,
        (Cr | Lf | Control, _) | (_, Cr | Lf | Control) => false,
        (L, L | V | Lv | Lvt)
        | (Lv | V, V | T)
        | (Lvt | T, T)
        | (_, Extend | Zwj | SpacingMark)
        | (Prepend, _)
        | (Zwj, ExtendedPictographic)
        | (RegionalIndicator, RegionalIndicator) => true,
        _ => false,
    }
}

/// Returns the value of the property `Bidi_Class` of a code point, with the
/// default that Unicode gives to an unassigned one.
///
/// It is [`BidiClass::LeftToRight`] above [`MAX_UNICODE`].
#[must_use]
pub fn bidi_class(c: u32) -> BidiClass {
    lookup(t::BIDI_CLASS, c).unwrap_or(BidiClass::LeftToRight)
}

/// Returns the value of the property `Joining_Type` of a code point.
///
/// It is [`JoiningType::NonJoining`] above [`MAX_UNICODE`].
#[must_use]
pub fn joining_type(c: u32) -> JoiningType {
    lookup(t::JOINING_TYPE, c).unwrap_or(JoiningType::NonJoining)
}

const IDNA_VALID: u16 = 0;
const IDNA_IGNORED: u16 = 1;
const IDNA_DISALLOWED: u16 = 2;
const IDNA_DEVIATION: u16 = 3;
const IDNA_MAPPED: u16 = 4;

/// Returns the status of a code point in the mapping table of
/// [UTS #46](https://www.unicode.org/reports/tr46/), with the code points it
/// maps to.
///
/// It is [`Idna::Disallowed`] above [`MAX_UNICODE`].
///
/// ```
/// use runicode::{Idna, idna};
///
/// assert_eq!(idna(0x41), Idna::Mapped(&[0x61]));
/// assert_eq!(idna(0x61), Idna::Valid);
/// ```
#[must_use]
pub fn idna(c: u32) -> Idna {
    match idna_value(c) {
        IDNA_VALID => Idna::Valid,
        IDNA_IGNORED => Idna::Ignored,
        IDNA_DISALLOWED => Idna::Disallowed,
        IDNA_DEVIATION => Idna::Deviation,
        mapped => {
            let id = usize::from(mapped - IDNA_MAPPED);
            Idna::Mapped(
                &t::IDNA_MAPPING[usize::from(t::IDNA_MAPPING_START[id])
                    ..usize::from(t::IDNA_MAPPING_START[id + 1])],
            )
        }
    }
}

fn idna_value(c: u32) -> u16 {
    t::IDNA_INDEX
        .get((c >> 8) as usize)
        .map_or(IDNA_DISALLOWED, |&b| {
            t::IDNA_BLOCKS[usize::from(b)][(c & 0xff) as usize]
        })
}

const S_BASE: u32 = 0xac00;
const L_BASE: u32 = 0x1100;
const V_BASE: u32 = 0x1161;
const T_BASE: u32 = 0x11a7;
const L_COUNT: u32 = 19;
const V_COUNT: u32 = 21;
const T_COUNT: u32 = 28;
const N_COUNT: u32 = V_COUNT * T_COUNT;
const S_COUNT: u32 = L_COUNT * N_COUNT;

/// The full canonical decomposition of a code point, which [`decompose`]
/// returns.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Hash)]
pub struct Decomposition {
    parts: [u32; 4],
    len: u8,
}

impl Decomposition {
    /// The code points of the decomposition, one to four, in canonical order.
    #[must_use]
    pub fn as_slice(&self) -> &[u32] {
        &self.parts[..usize::from(self.len)]
    }
}

/// Returns the full canonical decomposition of a code point, Hangul syllables
/// included, or `None` for a code point that has none.
///
/// ```
/// use runicode::decompose;
///
/// assert_eq!(decompose(0xe9).unwrap().as_slice(), [0x65, 0x301]);
/// assert_eq!(decompose(0x65), None);
/// ```
#[must_use]
pub fn decompose(c: u32) -> Option<Decomposition> {
    let s = c.wrapping_sub(S_BASE);
    if s < S_COUNT {
        let t = s % T_COUNT;
        let parts = [
            L_BASE + s / N_COUNT,
            V_BASE + s % N_COUNT / T_COUNT,
            T_BASE + t,
            0,
        ];
        let len = if t == 0 { 2 } else { 3 };
        return Some(Decomposition { parts, len });
    }
    mapping(c).map(|mapped| {
        let mut parts = [0; 4];
        parts[..mapped.len()].copy_from_slice(mapped);
        Decomposition {
            parts,
            len: mapped.len() as u8,
        }
    })
}

fn mapping(c: u32) -> Option<&'static [u32]> {
    (0..DECOMPOSITION_SLOTS)
        .map(|i| DECOMPOSITION_SLOT[(decomposition_slot(c) + i) % DECOMPOSITION_SLOTS])
        .take_while(|row| row.0 != 0)
        .find(|row| row.0 == c)
        .map(|(_, start, len)| {
            &t::DECOMPOSITION_PARTS[usize::from(start)..usize::from(start) + usize::from(len)]
        })
}

const DECOMPOSITION_SLOTS: usize = 4096;

static DECOMPOSITION_SLOT: [(u32, u16, u8); DECOMPOSITION_SLOTS] = {
    let map = t::DECOMPOSITION;
    let mut out = [(0, 0, 0); DECOMPOSITION_SLOTS];
    let mut i = 0;
    while i < map.len() {
        let mut at = decomposition_slot(map[i].0);
        while out[at].0 != 0 {
            at = (at + 1) % DECOMPOSITION_SLOTS;
        }
        out[at] = map[i];
        i += 1;
    }
    out
};

const fn decomposition_slot(c: u32) -> usize {
    c.wrapping_mul(0x9e37_79b1) as usize >> 20
}

/// Returns the primary composite of two code points, Hangul syllables included,
/// or `None` for a pair that has none.
///
/// ```
/// use runicode::compose;
///
/// assert_eq!(compose(0x65, 0x301), Some(0xe9));
/// assert_eq!(compose(0x65, 0x65), None);
/// ```
#[must_use]
pub fn compose(a: u32, b: u32) -> Option<u32> {
    let l = a.wrapping_sub(L_BASE);
    let v = b.wrapping_sub(V_BASE);
    if l < L_COUNT && v < V_COUNT {
        return Some(S_BASE + (l * V_COUNT + v) * T_COUNT);
    }
    let s = a.wrapping_sub(S_BASE);
    let t = b.wrapping_sub(T_BASE);
    if s < S_COUNT && s.is_multiple_of(T_COUNT) && (1..T_COUNT).contains(&t) {
        return Some(a + t);
    }
    composite(a, b)
}

fn composite(a: u32, b: u32) -> Option<u32> {
    (0..COMPOSITION_SLOTS)
        .map(|i| COMPOSITION_SLOT[(composition_slot(a, b) + i) % COMPOSITION_SLOTS])
        .take_while(|row| row.0 != 0)
        .find(|row| row.0 == a && row.1 == b)
        .map(|row| row.2)
}

const COMPOSITION_SLOTS: usize = 2048;

static COMPOSITION_SLOT: [(u32, u32, u32); COMPOSITION_SLOTS] = {
    let map = t::COMPOSITION;
    let mut out = [(0, 0, 0); COMPOSITION_SLOTS];
    let mut i = 0;
    while i < map.len() {
        let mut at = composition_slot(map[i].0, map[i].1);
        while out[at].0 != 0 {
            at = (at + 1) % COMPOSITION_SLOTS;
        }
        out[at] = map[i];
        i += 1;
    }
    out
};

const fn composition_slot(a: u32, b: u32) -> usize {
    (a.wrapping_mul(0x9e37_79b1) ^ b.wrapping_mul(0x85eb_ca6b)) as usize >> 21
}

/// Returns the Normalization Form C of a string, as
/// [UAX #15](https://www.unicode.org/reports/tr15/) defines it.
#[must_use]
pub fn nfc(s: &str) -> String {
    let mut text = Composer {
        out: String::with_capacity(s.len()),
        starter: None,
        marks: Vec::new(),
    };
    let mut held = None;
    for ch in s.chars() {
        let class = nfc_class(u32::from(ch));
        if class == 0 || class == NFC_SPLIT {
            match held.replace((ch, class)) {
                Some((h, _)) => text.out.push(h),
                None => text.write(),
            }
        } else {
            if let Some((h, split)) = held.take() {
                text.push(u32::from(h), split);
            }
            text.push(u32::from(ch), class);
        }
    }
    match held {
        Some((h, _)) => text.out.push(h),
        None => text.write(),
    }
    text.out
}

/// Returns whether a string is in Normalization Form C.
#[must_use]
pub fn is_nfc(s: &str) -> bool {
    s.chars()
        .all(|c| matches!(nfc_class(u32::from(c)), 0 | NFC_SPLIT))
        || nfc(s) == s
}

const NFC_JOINS: u8 = 253;
const NFC_SPLIT: u8 = 254;
const NFC_LOOKUP: u8 = 255;

fn nfc_class(c: u32) -> u8 {
    if c < 0xc0 {
        return 0;
    }
    t::NFC_CLASS_INDEX.get((c >> 8) as usize).map_or(0, |&b| {
        t::NFC_CLASS_BLOCKS[usize::from(b)][(c & 0xff) as usize]
    })
}

const VIRAMA: u8 = 9;

/// Returns whether the canonical combining class of a code point is 9, Virama.
#[must_use]
pub fn is_virama(c: u32) -> bool {
    nfc_class(c) == VIRAMA
}

struct Composer {
    out: String,
    starter: Option<u32>,
    marks: Vec<(u32, u8)>,
}

impl Composer {
    fn push(&mut self, c: u32, class: u8) {
        match class {
            0 => self.push_starter(c, false),
            NFC_JOINS => self.push_starter(c, true),
            NFC_SPLIT | NFC_LOOKUP => {
                mapping(c)
                    .into_iter()
                    .flatten()
                    .for_each(|&p| match nfc_class(p) {
                        mark @ 1..NFC_JOINS => self.marks.push((p, mark)),
                        other => self.push_starter(p, other != 0),
                    });
            }
            mark => self.marks.push((c, mark)),
        }
    }

    fn push_starter(&mut self, c: u32, joins: bool) {
        self.compose_marks();
        if joins
            && self.marks.is_empty()
            && let Some(joined) = self.starter.and_then(|s| compose(s, c))
        {
            self.starter = Some(joined);
        } else {
            self.write_cluster();
            self.starter = Some(c);
        }
    }

    fn write(&mut self) {
        self.compose_marks();
        self.write_cluster();
    }

    fn write_cluster(&mut self) {
        self.out
            .extend(self.starter.take().and_then(char::from_u32));
        self.out
            .extend(self.marks.iter().filter_map(|m| char::from_u32(m.0)));
        self.marks.clear();
    }

    fn compose_marks(&mut self) {
        if self.marks.windows(2).any(|w| w[0].1 > w[1].1) {
            self.marks.sort_by_key(|m| m.1);
        }
        let Some(mut starter) = self.starter else {
            return;
        };
        let mut kept = 0;
        let mut last = 0;
        for i in 0..self.marks.len() {
            let (c, class) = self.marks[i];
            if last < class
                && let Some(joined) = composite(starter, c)
            {
                starter = joined;
            } else {
                self.marks[kept] = (c, class);
                last = class;
                kept += 1;
            }
        }
        self.marks.truncate(kept);
        self.starter = Some(starter);
    }
}

/// Returns the code points that are equal under simple case folding, in ascending
/// order and with the given one among them, or `None` for a code point that is
/// equal only to itself.
///
/// ```
/// use runicode::case_set;
///
/// assert_eq!(case_set(0x6b), Some([0x4b, 0x6b, 0x212a].as_slice()));
/// assert_eq!(case_set(0x31), None);
/// ```
#[must_use]
pub fn case_set(c: u32) -> Option<&'static [u32]> {
    let map = t::CASE_FOLD_MAP;
    let idx = map.partition_point(|e| e.0 < c);
    match map.get(idx) {
        Some(e) if e.0 == c => Some(t::CASE_FOLD_SETS[usize::from(e.1)]),
        _ => None,
    }
}

fn case_map_range(lo: u32, hi: u32) -> &'static [(u32, u16)] {
    let map = t::CASE_FOLD_MAP;
    let a = map.partition_point(|e| e.0 < lo);
    let b = map.partition_point(|e| e.0 <= hi);
    &map[a..b]
}

fn case_set_by_id(id: u16) -> &'static [u32] {
    t::CASE_FOLD_SETS[usize::from(id)]
}

/// Returns whether PCRE2 matches a code point with `\w` when it uses Unicode
/// properties: a letter, a number, a nonspacing mark, or a connector
/// punctuation.
#[must_use]
pub fn is_word_ucp(c: u32) -> bool {
    is_word_category(general_category(c))
}

fn is_letter_or_number(category: GeneralCategory) -> bool {
    matches!(
        category.group(),
        CategoryGroup::Letter | CategoryGroup::Number
    )
}

fn is_word_category(category: GeneralCategory) -> bool {
    is_letter_or_number(category)
        || matches!(
            category,
            GeneralCategory::NonspacingMark | GeneralCategory::ConnectorPunctuation
        )
}

/// Returns the property that PCRE2 gives to a name in `\p{..}`: a general
/// category or a group of them, a script, a bidi class, a binary property, or a
/// name that only PCRE2 has, such as `any`, `l&`, and `xwd`.
///
/// The name is in lowercase and has no spaces, hyphens, or underscores. Any
/// other name gives `None`. A script name gives [`Property::Script`], and
/// `bidimirrored` gives [`BinaryProperty::BidiMirroringGlyph`], as in PCRE2.
///
/// ```
/// use runicode::{BinaryProperty, Property, lookup_property_name};
///
/// let property = lookup_property_name(b"whitespace");
/// assert_eq!(property, Some(Property::Binary(BinaryProperty::WhiteSpace)));
/// assert_eq!(lookup_property_name(b"White_Space"), None);
/// ```
#[must_use]
pub fn lookup_property_name(name: &[u8]) -> Option<Property> {
    named(t::PROPERTY_NAMES, name)
}

/// Returns the property that a property of Unicode and one of its values stand
/// for, with every alias that Unicode gives to either.
///
/// The properties are `Age`, `General_Category`, `Grapheme_Cluster_Break`,
/// `Script`, `Script_Extensions`, `Sentence_Break`, and `Word_Break`. Both names
/// are in lowercase and have no spaces, hyphens, or underscores. Any other name
/// gives `None`, and so do the value `Other` of the three breaks and the value
/// `NA` of `Age`.
///
/// ```
/// use runicode::{Age, GeneralCategory, Property, lookup_property_value};
///
/// assert_eq!(
///     lookup_property_value(b"gc", b"decimalnumber"),
///     Some(Property::GeneralCategory(GeneralCategory::DecimalNumber))
/// );
/// assert_eq!(
///     lookup_property_value(b"age", b"6.0"),
///     Some(Property::Age(Age { major: 6, minor: 0 }))
/// );
/// ```
#[must_use]
pub fn lookup_property_value(property: &[u8], value: &[u8]) -> Option<Property> {
    match property {
        b"age" => named(t::AGE_NAMES, value),
        b"gc" | b"generalcategory" => named(t::GENERAL_CATEGORY_NAMES, value),
        b"gcb" | b"graphemeclusterbreak" => named(t::GRAPHEME_BREAK_NAMES, value),
        b"sb" | b"sentencebreak" => named(t::SENTENCE_BREAK_NAMES, value),
        b"sc" | b"script" => script_name(value).map(Property::Script),
        b"scx" | b"scriptextensions" => script_name(value).map(Property::ScriptExtensions),
        b"wb" | b"wordbreak" => named(t::WORD_BREAK_NAMES, value),
        _ => None,
    }
}

/// Returns the binary property with a name of Unicode, or
/// [`BinaryProperty::Ascii`] for `ascii`.
///
/// The name is in lowercase and has no spaces, hyphens, or underscores. Any
/// other name gives `None`. `bidimirrored` gives
/// [`BinaryProperty::BidiMirrored`], the property of Unicode.
#[must_use]
pub fn lookup_binary_property(name: &[u8]) -> Option<BinaryProperty> {
    named(t::BINARY_PROPERTY_NAMES, name)
}

fn script_name(name: &[u8]) -> Option<Script> {
    match lookup_property_name(name) {
        Some(Property::Script(script)) => Some(script),
        _ => None,
    }
}

fn named<T: Copy>(names: &[(&str, T)], name: &[u8]) -> Option<T> {
    let idx = names.partition_point(|e| e.0.as_bytes() < name);
    match names.get(idx) {
        Some(e) if e.0.as_bytes() == name => Some(e.1),
        _ => None,
    }
}

fn push_range(out: &mut Vec<(u32, u32)>, a: u32, b: u32) {
    if let Some(last) = out.last_mut()
        && last.1.wrapping_add(1) >= a
    {
        if b > last.1 {
            last.1 = b;
        }
        return;
    }
    out.push((a, b));
}

fn filter_table<T: Copy>(table: &[(u32, u32, T)], mut f: impl FnMut(T) -> bool) -> Vec<(u32, u32)> {
    let mut out = Vec::new();
    for &(a, b, v) in table {
        if f(v) {
            push_range(&mut out, a, b);
        }
    }
    out
}

fn category_filter(f: impl Fn(GeneralCategory) -> bool) -> Vec<(u32, u32)> {
    filter_table(t::GENERAL_CATEGORY, f)
}

fn hspace_ranges() -> Vec<(u32, u32)> {
    vec![
        (0x09, 0x09),
        (0x20, 0x20),
        (0xa0, 0xa0),
        (0x1680, 0x1680),
        (0x180e, 0x180e),
        (0x2000, 0x200a),
        (0x202f, 0x202f),
        (0x205f, 0x205f),
        (0x3000, 0x3000),
    ]
}

fn vspace_ranges() -> Vec<(u32, u32)> {
    vec![(0x0a, 0x0d), (0x85, 0x85), (0x2028, 0x2029)]
}

/// Returns the ranges of the horizontal white space that PCRE2 matches with
/// `\h`.
#[must_use]
pub fn hspace() -> Vec<(u32, u32)> {
    hspace_ranges()
}

/// Returns the ranges of the vertical white space that PCRE2 matches with `\v`.
#[must_use]
pub fn vspace() -> Vec<(u32, u32)> {
    vspace_ranges()
}

fn merge(mut v: Vec<(u32, u32)>) -> Vec<(u32, u32)> {
    v.sort_unstable();
    let mut out: Vec<(u32, u32)> = Vec::with_capacity(v.len());
    for (a, b) in v {
        push_range(&mut out, a, b);
    }
    out
}

/// Returns the code points with a property as ranges, each from its first to its
/// last code point.
///
/// The ranges are in ascending order, and at least one code point lies between
/// two of them.
#[must_use]
pub fn property_ranges(property: Property) -> Vec<(u32, u32)> {
    match property {
        Property::Any => vec![(0, MAX_UNICODE)],
        Property::GeneralCategory(category) => category_filter(|c| c == category),
        Property::CategoryGroup(group) => category_filter(|c| c.group() == group),
        Property::CasedLetter => category_filter(|c| {
            matches!(
                c,
                GeneralCategory::LowercaseLetter
                    | GeneralCategory::TitlecaseLetter
                    | GeneralCategory::UppercaseLetter
            )
        }),
        Property::Script(script) => filter_table(t::SCRIPT, |s| s == script),
        Property::ScriptExtensions(script) => {
            let mut v = filter_table(t::SCRIPT, |s| s == script);
            for &(a, b, idx) in t::SCRIPT_EXTENSIONS {
                if t::SCRIPT_EXTENSION_LISTS[usize::from(idx)].contains(&script) {
                    v.push((a, b));
                }
            }
            merge(v)
        }
        Property::BidiClass(class) => filter_table(t::BIDI_CLASS, |b| b == class),
        Property::Binary(property) => t::BINARY_PROPERTIES[property as usize].to_vec(),
        Property::GraphemeBreak(value) => filter_table(t::GRAPHEME_BREAK, |b| b == value),
        Property::SentenceBreak(value) => filter_table(t::SENTENCE_BREAK, |b| b == value),
        Property::WordBreak(value) => filter_table(t::WORD_BREAK, |b| b == value),
        Property::Age(age) => filter_table(t::AGE, |a| a <= age),
        Property::Alphanumeric => category_filter(is_letter_or_number),
        Property::Space => {
            let mut v = category_filter(|c| c.group() == CategoryGroup::Separator);
            v.extend(hspace_ranges());
            v.extend(vspace_ranges());
            merge(v)
        }
        Property::Word => category_filter(is_word_category),
        Property::UniversalCharacterName => vec![
            (0x24, 0x24),
            (0x40, 0x40),
            (0x60, 0x60),
            (0xa0, 0xd7ff),
            (0xe000, MAX_UNICODE),
        ],
        Property::PosixGraph => {
            let v = category_filter(|c| match c.group() {
                CategoryGroup::Separator => false,
                CategoryGroup::Other => c == GeneralCategory::Format,
                _ => true,
            });
            subtract_points(v, &[(0x61c, 0x61c), (0x180e, 0x180e), (0x2066, 0x2069)])
        }
        Property::PosixPrint => {
            let v = category_filter(|c| match c.group() {
                CategoryGroup::Separator => c == GeneralCategory::SpaceSeparator,
                CategoryGroup::Other => c == GeneralCategory::Format,
                _ => true,
            });
            subtract_points(v, &[(0x61c, 0x61c), (0x2066, 0x2069)])
        }
        Property::PosixPunct => {
            let mut v = category_filter(|c| c.group() == CategoryGroup::Punctuation);
            for c in 0u32..128 {
                if general_category(c).group() == CategoryGroup::Symbol {
                    v.push((c, c));
                }
            }
            merge(v)
        }
        Property::PosixXdigit => vec![
            (0x30, 0x39),
            (0x41, 0x46),
            (0x61, 0x66),
            (0xff10, 0xff19),
            (0xff21, 0xff26),
            (0xff41, 0xff46),
        ],
    }
}

fn subtract_points(v: Vec<(u32, u32)>, remove: &[(u32, u32)]) -> Vec<(u32, u32)> {
    let mut out = Vec::with_capacity(v.len() + remove.len());
    for (mut a, b) in v {
        for &(ra, rb) in remove {
            if rb < a || ra > b {
                continue;
            }
            if ra > a {
                out.push((a, ra - 1));
            }
            a = rb.saturating_add(1);
            if a > b {
                break;
            }
        }
        if a <= b {
            out.push((a, b));
        }
    }
    merge(out)
}

/// Returns the zero of the ten decimal digits that a code point belongs to, or
/// `None` for a code point that is no decimal digit.
///
/// ```
/// use runicode::digit_set_zero;
///
/// assert_eq!(digit_set_zero(0x37), Some(0x30));
/// assert_eq!(digit_set_zero(0x667), Some(0x660));
/// ```
#[must_use]
pub fn digit_set_zero(c: u32) -> Option<u32> {
    let table = t::GENERAL_CATEGORY;
    let idx = table.partition_point(|r| r.1 < c);
    let r = table.get(idx)?;
    if r.0 > c || r.2 != GeneralCategory::DecimalNumber {
        return None;
    }
    Some(r.0 + (c - r.0) / 10 * 10)
}
