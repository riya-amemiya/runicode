# runicode

Unicode 17.0.0 character data and sets of code points for Rust. It holds the general categories, scripts, binary properties, grapheme breaks, bidi classes, joining types, and case folding of every code point, builds Normalization Form C, and holds the IDNA mapping table of UTS #46. The crate has no dependencies and no `unsafe` code.

## Installation

```bash
cargo add runicode
```

## Usage

```rust
use runicode::charset::{CaseMode, CharSet};
use runicode::{
    GeneralCategory, MAX_UNICODE, Property, Script, general_category, lookup_property_name, nfc,
    property_ranges,
};

fn main() {
    assert_eq!(general_category(0x41), GeneralCategory::UppercaseLetter);
    assert_eq!(nfc("e\u{301}"), "\u{e9}");

    let property = lookup_property_name(b"greek").unwrap();
    assert_eq!(property, Property::Script(Script::Greek));
    let greek = CharSet::from_ranges(property_ranges(property));
    let folded = greek.case_closure(CaseMode {
        unicode: true,
        restrict: false,
        turkish: false,
        max: MAX_UNICODE,
    });
    assert!(folded.len() > greek.len());
}
```

Code points are `u32`. A property name is given in lowercase without spaces, hyphens, and underscores, such as `whitespace` for `White_Space`.

## Contents

| Item | Contents |
| --- | --- |
| `general_category`, `script`, `script_extensions`, `grapheme_break` | The value of a property of one code point, as a variant of `GeneralCategory`, `Script`, or `GraphemeBreak` |
| `grapheme_joins` | Whether no grapheme cluster boundary falls between two code points with the given values of `GraphemeBreak` |
| `lookup_property_name` | The `Property` that a PCRE2 name stands for |
| `lookup_property_value`, `lookup_binary_property` | The `Property` that a property and a value of Unicode stand for, such as `gc` and `nd`, and the `BinaryProperty` with a name of Unicode |
| `property_ranges` | The code point ranges of a `Property` |
| `case_set` | The code points that differ from a code point only in case |
| `decompose`, `compose` | The full canonical decomposition of a code point, and the primary composite of a pair of code points, Hangul syllables included |
| `nfc`, `is_nfc` | Normalization Form C of a string, and whether a string is in that form |
| `bidi_class`, `joining_type`, `is_virama` | The `BidiClass` and the `JoiningType` of a code point, and whether its canonical combining class is Virama |
| `idna` | The status of a code point in the IDNA mapping table of UTS #46, with the code points it maps to |
| `charset::CharSet` | Sets of code point ranges with union, negation, and case closure |

`grapheme_joins` follows the rules GB3 to GB9b and GB11 to GB13 of [UAX #29](https://www.unicode.org/reports/tr29/). Two pairs also depend on the text before them, and the caller checks it. A zero width joiner joins an Extended_Pictographic character only after another one, and two regional indicators join only when an odd number of them ends at the left one. Rule GB9c, which joins Indic conjuncts, is not part of it.

`lookup_property_value` takes the properties Age, General_Category, Grapheme_Cluster_Break, Script, Script_Extensions, Sentence_Break, and Word_Break, and every alias that Unicode gives to the property and to its value. A version of Unicode as the value of Age stands for the code points that this version or an earlier one assigned. The value Other of the three breaks and the value NA of Age have no name.

`BidiClass`, `BinaryProperty`, `GraphemeBreak`, `JoiningType`, `Property`, `Script`, `SentenceBreak`, and `WordBreak` are non-exhaustive, because a new version of Unicode can add values to them.

`lookup_property_name` takes `bidimirrored` for `BinaryProperty::BidiMirroringGlyph`, the code points that have a mirrored glyph in `BidiMirroring.txt`, as PCRE2 defines it. `lookup_binary_property` returns the Unicode property Bidi_Mirrored for the same name.

[docs/architecture.md](https://github.com/riya-amemiya/runicode/blob/main/docs/architecture.md) explains the tables, the lookups, and the generator.

## Updating the tables

`src/tables.rs` is generated from the data files of the Unicode Character Database and of UTS #46.

```bash
cargo run -p generate
```

The command downloads the data files from `https://www.unicode.org/Public/` with `curl` into `target/ucd/`, writes `src/tables.rs`, and formats it with `rustfmt`. The version of Unicode is `VERSION` in `generate/src/main.rs`. CI runs the command and fails when `src/tables.rs` differs from its output. A new version also needs its `ucd/auxiliary/GraphemeBreakTest.txt` in `tests/`.

## Benchmark

```bash
cargo bench
```

It prints the time of each lookup, of `nfc` and `is_nfc` on text of four scripts, and of the operations of `CharSet`. The `benchmark` label on a pull request runs it on the base and the head.

## Fuzzing

```bash
cargo +nightly install cargo-fuzz --locked
cargo +nightly fuzz run normalize
cargo +nightly fuzz run charset
```

`normalize` checks that `nfc` is stable, that it gives the same result for a text, for its canonical decomposition, and for its two normalized halves, and that `is_nfc` agrees with it. `charset` compares the operations of `CharSet` with the same operations on one flag for each code point.

## License

The code is under the [MIT license](LICENSE). The tables in `src/tables.rs` are made from Unicode data files, which are under the [Unicode License v3](LICENSE-UNICODE), like `tests/GraphemeBreakTest.txt`.
