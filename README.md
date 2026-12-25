# runicode

Unicode 17.0.0 character data and sets of code points for Rust. It holds the general categories, scripts, binary properties, grapheme breaks, bidi classes, joining types, and case folding of every code point, builds Normalization Form C, and holds the IDNA mapping table of UTS #46. The crate has no dependencies and no `unsafe` code.

## Installation

```bash
cargo add runicode
```

## Usage

```rust
use runicode::charset::{CaseMode, CharSet};
use runicode::{LU, MAX_UNICODE, general_category, lookup_property_name, nfc, property_ranges};

fn main() {
    assert_eq!(general_category(0x41), LU);
    assert_eq!(nfc("e\u{301}"), "\u{e9}");

    let (kind, value) = lookup_property_name(b"greek").unwrap();
    let greek = CharSet::from_ranges(property_ranges(kind, value));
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
| `general_category`, `script`, `script_extensions`, `grapheme_break` | The value of a property of one code point |
| `GB_TABLE` | The Grapheme_Cluster_Break values that a code point may have to join the one before it, one set for each value of the one before it |
| `lookup_property_name`, `property_ranges` | The property that a PCRE2 name stands for, and its code point ranges |
| `case_set`, `case_map_range`, `case_set_by_id` | The code points that differ from a code point only in case |
| `decompose`, `compose` | The full canonical decomposition of a code point, and the primary composite of a pair of code points, Hangul syllables included |
| `nfc`, `is_nfc` | Normalization Form C of a string, and whether a string is in that form |
| `bidi_class`, `joining_type`, `is_virama` | The Bidi_Class and the Joining_Type of a code point, and whether its canonical combining class is Virama |
| `idna` | The status of a code point in the IDNA mapping table of UTS #46, with the code points it maps to |
| `charset::CharSet` | Sets of code point ranges with union, negation, and case closure |

`GB_TABLE` is built from the rules GB3 to GB9b and GB11 to GB13 of [UAX #29](https://www.unicode.org/reports/tr29/). Its index is the value of the left code point, and bit `n` of an entry stands for the value `n` of the right one. Two pairs also depend on the text before them, and the caller checks it. A zero width joiner joins an Extended_Pictographic character only after another one, and two regional indicators join only when an odd number of them ends at the left one. Rule GB9c, which joins Indic conjuncts, is not in the table.

The property `bidimirrored` holds the code points that have a mirrored glyph in `BidiMirroring.txt`, as PCRE2 defines it, and not every code point with the Unicode property.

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
