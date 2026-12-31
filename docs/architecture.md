# Unicode data

`runicode` holds the Unicode 18.0.0 data of every code point: general
categories, scripts and script extensions, binary properties, grapheme
breaks, bidi classes, joining types, case folding, the canonical
decompositions and compositions, and the IDNA mapping of UTS #46, with the
property names of PCRE2 and of Unicode. Its `charset` module builds sets of
code points from them, also by the values of Sentence_Break, Word_Break, and
Age. The crate has no dependencies and no `unsafe`. Its functions
take a code point as a `u32`, and `nfc` and `is_nfc` take a `&str`.

The workspace has a second member, `generate`, which writes the tables from
the data files of Unicode and is not published.

| File                            | Contents                                                             |
| ------------------------------- | -------------------------------------------------------------------- |
| `src/lib.rs`                    | The functions that read the tables                                   |
| `src/values.rs`                 | `Property` and the enums of the property values                      |
| `src/charset.rs`                | `CharSet`, `CaseMode`, and `caseless_equivalents`                    |
| `src/tables.rs`                 | The tables, `Script`, and `BinaryProperty`, written by `generate`    |
| `src/tests.rs`                  | Tests of the functions and of the private tables                     |
| `tests/grapheme_break_test.rs`  | `grapheme_joins` against `tests/GraphemeBreakTest.txt` of Unicode    |
| `generate/src/main.rs`          | The Unicode version, and the run that writes `src/tables.rs`         |
| `generate/src/source.rs`        | The download and the reading of the data files                       |
| `generate/src/tables.rs`        | The rules that turn the data files into tables                       |
| `generate/src/write.rs`         | The text of a table and of an enum                                   |
| `generate/src/tests.rs`         | Tests of the reading, the joining of ranges, and the written text    |

```mermaid
classDiagram
    class tables {
        GENERAL_CATEGORY
        SCRIPT
        SCRIPT_EXTENSIONS
        SCRIPT_EXTENSION_LISTS
        GRAPHEME_BREAK
        BIDI_CLASS
        BINARY_PROPERTIES
        SENTENCE_BREAK
        WORD_BREAK
        AGE
        CASE_FOLD_MAP
        CASE_FOLD_SETS
        PROPERTY_NAMES
        GENERAL_CATEGORY_NAMES
        GRAPHEME_BREAK_NAMES
        SENTENCE_BREAK_NAMES
        WORD_BREAK_NAMES
        AGE_NAMES
        BINARY_PROPERTY_NAMES
        DECOMPOSITION
        DECOMPOSITION_PARTS
        COMPOSITION
        NFC_CLASS_INDEX
        NFC_CLASS_BLOCKS
        JOINING_TYPE
        IDNA_INDEX
        IDNA_BLOCKS
        IDNA_MAPPING_START
        IDNA_MAPPING
    }
    class lookups {
        general_category(c) GeneralCategory
        script(c) Script
        script_extensions(c) list
        grapheme_break(c) GraphemeBreak
        grapheme_joins(left, right) bool
        case_set(c) list
        case_map_range(lo, hi) list
        case_set_by_id(id) list
        lookup_property_name(name) Property
        lookup_property_value(property, value) Property
        lookup_binary_property(name) BinaryProperty
        property_ranges(property) list
        decompose(c) Decomposition
        compose(a, b) u32
        nfc(s) String
        is_nfc(s) bool
        bidi_class(c) BidiClass
        joining_type(c) JoiningType
        is_virama(c) bool
        idna(c) Idna
    }
    class CharSet {
        ranges
        from_ranges(ranges)
        union(other)
        negate(max)
        intersect(other)
        subtract(other, max)
        xor(other, max)
        case_closure(mode)
    }
    class CaseMode {
        unicode
        restrict
        turkish
        max
    }
    generate ..> tables : writes
    lookups ..> tables : read
    CharSet ..> lookups : case_map_range, case_set_by_id
    CharSet ..> CaseMode : filters the case forms
```

## Tables

`src/tables.rs` holds the data as static slices, and `lib.rs` holds the
functions that read them. The tables of one value for each code point are
slices of `(first, last, value)` rows, sorted by code point, with inclusive
ranges. `GENERAL_CATEGORY`, `SCRIPT`, `GRAPHEME_BREAK`, and `BIDI_CLASS`
start at 0 and end at `0x10FFFF`, and unassigned code points have rows of
their own, with the category `Unassigned` and the script `Unknown`. `lookup`
finds the row of a code point with `partition_point` on the last code point
of each row, so a lookup costs a binary search and no allocation.

| Table                    | Row                           | Rows  | Read by                                         |
| ------------------------ | ----------------------------- | ----- | ----------------------------------------------- |
| `GENERAL_CATEGORY`       | `(u32, u32, GeneralCategory)` | 4202  | `general_category`, `property_ranges`, `digit_set_zero` |
| `SCRIPT`                 | `(u32, u32, Script)`          | 1732  | `script`, `property_ranges`                     |
| `SCRIPT_EXTENSIONS`      | `(u32, u32, u16)`             | 179   | `script_extensions`, `property_ranges`          |
| `SCRIPT_EXTENSION_LISTS` | `&[Script]`                   | 121   | The `u16` of a `SCRIPT_EXTENSIONS` row indexes it |
| `GRAPHEME_BREAK`         | `(u32, u32, GraphemeBreak)`   | 2053  | `grapheme_break`                                |
| `BIDI_CLASS`             | `(u32, u32, BidiClass)`       | 1272  | `bidi_class`, `property_ranges`                 |
| `BINARY_PROPERTIES`      | `&[(u32, u32)]`, one property | 67    | `property_ranges`, a `BinaryProperty` indexes it |
| `SENTENCE_BREAK`         | `(u32, u32, SentenceBreak)`   | 2549  | `property_ranges`                               |
| `WORD_BREAK`             | `(u32, u32, WordBreak)`       | 1114  | `property_ranges`                               |
| `AGE`                    | `(u32, u32, Age)`             | 1839  | `property_ranges`                               |
| `CASE_FOLD_MAP`          | `(u32, u16)`                  | 3035  | `case_set`, `case_map_range`                    |
| `CASE_FOLD_SETS`         | `&[u32]`, one set of cases    | 1502  | `case_set`, `case_set_by_id`                    |
| `PROPERTY_NAMES`         | `(&str, Property)`            | 523   | `lookup_property_name`, `lookup_property_value` for scripts |
| `GENERAL_CATEGORY_NAMES` | `(&str, Property)`            | 80    | `lookup_property_value`                         |
| `GRAPHEME_BREAK_NAMES`   | `(&str, Property)`            | 18    | `lookup_property_value`                         |
| `SENTENCE_BREAK_NAMES`   | `(&str, Property)`            | 25    | `lookup_property_value`                         |
| `WORD_BREAK_NAMES`       | `(&str, Property)`            | 31    | `lookup_property_value`                         |
| `AGE_NAMES`              | `(&str, Property)`            | 58    | `lookup_property_value`                         |
| `BINARY_PROPERTY_NAMES`  | `(&str, BinaryProperty)`      | 122   | `lookup_binary_property`                        |
| `DECOMPOSITION`          | `(u32, u16, u8)`              | 2081  | `decompose`, `nfc`                              |
| `DECOMPOSITION_PARTS`    | `u32`, one code point         | 3450  | The `u16` and the `u8` of a `DECOMPOSITION` row give the start and the length of its parts |
| `COMPOSITION`            | `(u32, u32, u32)`             | 961   | `compose`, `nfc`                                |
| `NFC_CLASS_INDEX`        | `u8`, one block of 256 code points | 763 | `nfc`, `is_nfc`, and `is_virama`, the `u8` indexes `NFC_CLASS_BLOCKS` |
| `NFC_CLASS_BLOCKS`       | `[u8; 256]`, one byte for each code point | 84 | `nfc`, `is_nfc`, `is_virama`          |
| `JOINING_TYPE`           | `(u32, u32, JoiningType)`     | 533   | `joining_type`                                  |
| `IDNA_INDEX`             | `u8`, one block of 256 code points | 3586 | `idna`, the `u8` indexes `IDNA_BLOCKS`        |
| `IDNA_BLOCKS`            | `[u16; 256]`, one value for each code point | 159 | `idna`                                 |
| `IDNA_MAPPING_START`     | `u16`, the start of one mapping | 4008 | `idna`, the `u16` indexes `IDNA_MAPPING`       |
| `IDNA_MAPPING`           | `u32`, one code point         | 5557  | `idna`                                          |

The tables that are searched with a binary search stay sorted:
`GENERAL_CATEGORY`, `SCRIPT`, `SCRIPT_EXTENSIONS`, `GRAPHEME_BREAK`,
`BIDI_CLASS`, `JOINING_TYPE`, and `CASE_FOLD_MAP` by code point, and
`PROPERTY_NAMES` and the tables that end in `_NAMES` by the bytes of the name.
`DECOMPOSITION` is sorted by code point and `COMPOSITION` by pair as well,
which the tests check, although their lookups go through
[hash slots](#the-slots-of-the-two-tables).

`SCRIPT_EXTENSIONS` lists only the code points that have an extension list,
and `script_extensions` returns an empty list for the others. List 0 of
`SCRIPT_EXTENSION_LISTS` is the empty list.

The values of a property are the variants of an enum, named after the long
names of Unicode. `src/values.rs` holds `GeneralCategory`, `CategoryGroup`,
`GraphemeBreak`, `SentenceBreak`, `WordBreak`, `BidiClass`, `JoiningType`, and
`Age`, a version of Unicode, and the generator writes `Script` and
`BinaryProperty`. `COUNT` of those two is the number of their
variants, for a table with one entry for each. `GeneralCategory::group`
returns the group of a category, which has the first of its two letters.
Unicode keeps the list of the general categories fixed, so `GeneralCategory`
and `CategoryGroup` are exhaustive, and the other enums are not.

`digit_set_zero` returns the zero of the ten digits that a decimal digit
belongs to, and `None` for any other code point. It counts in steps of 10
from the start of the `Nd` row, because one row can hold several sets of
digits.

## Property names

Three functions find a property by its name, each with a binary search on the
bytes of the names. Every name is lowercase and has no spaces, hyphens, or
underscores, so a caller strips them first. `property_ranges` turns a
`Property` into sorted code point ranges.

`lookup_property_name` takes the names of PCRE2 from `PROPERTY_NAMES`.
`lookup_property_value` takes a property and a value of Unicode, such as `gcb`
and `sm`, and picks the table of the property: `GENERAL_CATEGORY_NAMES`,
`GRAPHEME_BREAK_NAMES`, `SENTENCE_BREAK_NAMES`, `WORD_BREAK_NAMES`, or
`AGE_NAMES`, and the scripts of `PROPERTY_NAMES` for Script and
Script_Extensions. `lookup_binary_property` takes the names that Unicode gives
to binary properties from `BINARY_PROPERTY_NAMES`.

| `Property`                                  | Names in `PROPERTY_NAMES`             | Ranges                                      |
| ------------------------------------------- | ------------------------------------- | ------------------------------------------- |
| `Script`                                    | 349 script names and codes            | The `SCRIPT` rows of the script             |
| `ScriptExtensions`                          | None, the caller picks it             | The `SCRIPT` rows of the script and the `SCRIPT_EXTENSIONS` rows whose list holds it |
| `GeneralCategory`                           | 30 two-letter categories              | The `GENERAL_CATEGORY` rows of the category |
| `CategoryGroup`                             | 7 one-letter groups                   | The rows whose category is in the group     |
| `CasedLetter`                               | `l&` and `lc`                         | `Ll`, `Lu`, and `Lt`                        |
| `BidiClass`                                 | 23 names that start with `bidi`       | The `BIDI_CLASS` rows of the class          |
| `Binary`                                    | 106 names of 57 binary properties     | The entry of the property in `BINARY_PROPERTIES` |
| `GraphemeBreak`, `SentenceBreak`, `WordBreak` | None, `lookup_property_value` gives it | The rows of the value in `GRAPHEME_BREAK`, `SENTENCE_BREAK`, or `WORD_BREAK` |
| `Age`                                       | None, `lookup_property_value` gives it | The rows of `AGE` with this version or an earlier one |
| `Any`                                       | `any`                                 | 0 to `0x10FFFF`                             |
| `Alphanumeric`, `Space`, `Word`, `UniversalCharacterName` | `xan`, `xsp` and `xps`, `xwd`, `xuc` | Built from the categories and fixed ranges |
| `PosixGraph`, `PosixPrint`, `PosixPunct`, `PosixXdigit` | None, the caller picks them for POSIX classes | Built from the categories and fixed ranges |

`property_ranges` filters a whole table for each call and merges adjacent
rows with `push_range`, so it allocates a new `Vec`. A caller that needs the
same ranges often keeps them.

`PROPERTY_NAMES` gives `bidimirrored` and `bidim` to `BidiMirroringGlyph`, the
code points that have a mirrored glyph in `BidiMirroring.txt`, as PCRE2 defines
them. `BINARY_PROPERTY_NAMES` gives both names to `BidiMirrored`, the Unicode
property. It leaves out Indic_Conjunct_Break, whose values are not yes and no,
and PCRE2 names the code points with any value but None.

The value Other of the three breaks has no name, because `GraphemeBreak` keeps
the code points with Extended_Pictographic apart from `Other`, and
`SENTENCE_BREAK` and `WORD_BREAK` have no rows for it. `AGE` has no rows for the
code points that no version of Unicode assigned.

## Case folding

`CASE_FOLD_MAP` maps every code point that has another case form to the id
of its set, and `CASE_FOLD_SETS` lists the members of each set, such as
`[0x41, 0x61]` for `A` and `a`. `case_set` finds the set of one code point
with a binary search. `case_map_range` returns the slice of map entries
between two code points with two binary searches, so
`CharSet::case_closure` reads the entries of each range of a set without a
lookup for each code point.

`charset::CaseMode` filters the case forms that a closure adds.

| Field      | Effect                                                                         |
| ---------- | ------------------------------------------------------------------------------ |
| `unicode`  | Off, only ASCII code points fold, and only into ASCII code points              |
| `restrict` | On, an ASCII code point and a non-ASCII one never fold into each other         |
| `turkish`  | On, `I` pairs with `U+0131` and `i` with `U+0130`, and not with each other     |
| `max`      | The highest code point that a closure may add, such as `0x10FFFF` or `0xFF`    |

`caseless_equivalents` returns a code point together with its case forms
under a `CaseMode`.

## CharSet

`charset::CharSet` is a sorted list of disjoint inclusive ranges.
`CharSet::from_ranges` drops a range whose start is above its end, sorts the
others, and merges ranges that overlap or touch, so equal sets have equal
lists, and the type derives `Eq` and `Hash`.
`negate`, `subtract`, and `xor` take the highest code point as an argument,
such as `0x10FFFF` for Unicode text and `0xFF` for bytes. `intersect` walks
both lists at once, `subtract` intersects with the negation, and `xor` is
the union of the two differences.

## Grapheme breaks

`GRAPHEME_BREAK` gives each code point its Grapheme_Cluster_Break as a
`GraphemeBreak`. `ExtendedPictographic` stands for Extended_Pictographic,
which is a property of its own in Unicode, and a code point with both has the
value of its Grapheme_Cluster_Break.

`grapheme_joins` tells whether no break falls between a left and a right
value. It reads `JOINED_AFTER`, which has one entry for each left value, with
a bit for each right value that joins it. `lib.rs` builds that table when the
crate is compiled: it asks `joins` about each pair of `GRAPHEME_BREAKS`, the
list of all values, and `joins` holds the rules of UAX #29 for one pair.

| Rule             | Pairs that `joins` joins                                                      |
| ---------------- | ----------------------------------------------------------------------------- |
| GB3              | `Cr` and `Lf`                                                                 |
| GB4, GB5         | None, a break falls on both sides of `Cr`, `Lf`, and `Control`                |
| GB6              | `L` and `L`, `V`, `Lv`, or `Lvt`                                              |
| GB7              | `Lv` or `V` and `V` or `T`                                                    |
| GB8              | `Lvt` or `T` and `T`                                                          |
| GB9              | Any value and `Extend` or `Zwj`                                               |
| GB9a             | Any value and `SpacingMark`                                                   |
| GB9b             | `Prepend` and any value                                                       |
| GB11             | `Zwj` and `ExtendedPictographic`                                              |
| GB12, GB13       | `RegionalIndicator` and `RegionalIndicator`                                   |
| GB999            | No other pair                                                                 |

The arms of `joins` stand in the order of the rules that decide first, so
GB4 and GB5 win over GB9, GB9a, and GB9b.

Two pairs also depend on the text before the left value, and the caller
checks it. `Zwj` joins `ExtendedPictographic` only when an
`ExtendedPictographic` stands before the joiner, with any number of `Extend`
between them. `RegionalIndicator` joins `RegionalIndicator` only when the run
of them that ends at the left one has an odd length. Rule GB9c, which joins
the consonants of an Indic conjunct, needs the Indic_Conjunct_Break values,
which the crate does not hold, so `grapheme_joins` leaves it out.

`tests/grapheme_break_test.rs` reads the 853 lines of
`tests/GraphemeBreakTest.txt`. It adds the two checks of a caller to
`grapheme_joins` and compares every boundary with the file, and it lists the
boundaries of GB9c, rule 9.3 in the file, apart: the file joins them and
`grapheme_joins` does not.

## Canonical decomposition and composition

`decompose` returns the full canonical decomposition of a code point, the
mapping of `UnicodeData.txt` applied again to each part until no part has
one, or `None` for a code point without a mapping. Its `Decomposition` holds
up to four code points, the longest full decomposition in Unicode 18.0.0,
and `as_slice` returns them. A Hangul syllable, from `0xAC00` to `0xD7A3`,
is split into its two or three jamo by arithmetic, and every other code
point is looked up in `DECOMPOSITION`, which lists each code point with a
mapping once, sorted by code point, and points into `DECOMPOSITION_PARTS`.
A singleton such as `U+2126` decomposes to one code point, so a
decomposition of length 1 does not mean that the code point maps to itself.

`compose` returns the primary composite of two code points, or `None`. A
leading jamo and a vowel jamo compose to an LV syllable, and an LV syllable
and a trailing jamo from `0x11A8` to `0x11C2` to an LVT syllable, by
arithmetic. Every other pair is looked up in `COMPOSITION`, sorted by the
first and then the second code point, which holds the two-part canonical
mappings of the code points outside `Full_Composition_Exclusion`. A
singleton, a code point whose decomposition starts with a non-starter, and
a script-specific exclusion such as `U+0958` therefore compose from no pair.

Neither function reorders marks by their canonical combining class. `nfc`
does that for Normalization Form C, and a caller that builds another form
applies the decompositions and the pairs in the order it needs. The tests in
`src/tests.rs` check that every row of `COMPOSITION` decomposes back to its
pair, that `decompose` finds every row of its table and no other code point
but the Hangul syllables, that `compose` finds every row of its table and no
other pair of a first and a second code point of its rows, and that both
tables stay sorted.

### The slots of the two tables

`decompose` and `compose` read hash tables that `lib.rs` builds from the
sorted tables when the crate is compiled: `DECOMPOSITION_SLOT`, 4096 slots
for the 2081 rows of `DECOMPOSITION`, and `COMPOSITION_SLOT`, 2048 slots for
the 961 rows of `COMPOSITION`. `decomposition_slot` multiplies a code point
by a constant and keeps the top 12 bits of the 32-bit product, and
`composition_slot` multiplies the two code points of a pair by two constants
and keeps the top 11 bits of the exclusive or of the products. A row goes
into the slot of its key, or into the first free slot after it, and the walk
from one slot to the next wraps around at the end of the array. No row
starts with the code point 0, so a slot whose first field is 0 is free. Both
arrays need more slots than their table has rows. An array of twice the size
goes with a shift that is smaller by one in the function of its slots.

`mapping` and `composite` start at the slot of their argument and walk
forward until they find the key or a free slot. `mapping` returns the parts
of a code point as a slice of `DECOMPOSITION_PARTS`, which `decompose`
copies into a `Decomposition`, and `composite` returns the composite of a
pair, which `compose` passes on for a pair that is not Hangul.

## Normalization Form C

`nfc` returns Normalization Form C of a string, as UAX #15 defines it, with
the data of Unicode 18.0.0. It walks the code points once and writes into a
`String` whose capacity starts at the length of the input.

`NFC_CLASS_INDEX` and `NFC_CLASS_BLOCKS` give every code point one byte,
which `nfc_class` reads. `NFC_CLASS_INDEX` gives each block of 256 code
points up to `0x2FAFF` the index of its 256 bytes in `NFC_CLASS_BLOCKS`,
which stores equal blocks once. `nfc_class` returns 0 without a table read
for a code point below `0xC0`, where every byte is 0, and for one past the
last block.

| Byte     | Constant     | Code points                                                                  |
| -------- | ------------ | ---------------------------------------------------------------------------- |
| 0        |              | Inert, without a row in `DECOMPOSITION`                                      |
| 1 to 252 |              | A mark without a row in `DECOMPOSITION`, with its canonical combining class as the byte |
| 253      | `NFC_JOINS`  | A starter without a row in `DECOMPOSITION` that is the second code point of a row of `COMPOSITION`, a vowel jamo, or a trailing jamo |
| 254      | `NFC_SPLIT`  | Inert, with a row in `DECOMPOSITION`, such as `U+00E9`                       |
| 255      | `NFC_LOOKUP` | Active, with a row in `DECOMPOSITION`, such as `U+0344` and `U+2126`         |

A code point is active when one of these holds, and inert otherwise:

- Its canonical combining class is not 0.
- It is in `Full_Composition_Exclusion`.
- It is the second code point of a row of `COMPOSITION`, a vowel jamo, or a
  trailing jamo.
- Its full decomposition starts with a code point of one of these kinds.

```mermaid
flowchart TD
    cp["Next code point"] --> inert{"It is inert"}
    inert -- yes --> held{"A code point is held"}
    held -- yes --> same["Write the held code point unchanged"]
    held -- no --> flush["Write the starter and the marks of the Composer"]
    same --> hold["Hold the new code point"]
    flush --> hold
    inert -- no --> move["Push the held code point into the Composer"]
    move --> add["Push the new code point into the Composer"]
```

An inert code point is a starter that composes with nothing before it, and
that NFC leaves as it is when no active code point follows it. `nfc` keeps
such a code point in `held`, and writes it unchanged when the next code
point is inert too, so text that is already composed costs one byte read
for each code point. An active code point moves the held code point and
then itself into a `Composer`, which holds one starter and the marks that
follow it.

`Composer::push` takes a code point with its byte. A mark goes to the end of
`marks` with its class, a starter to `push_starter`, and a code point with
the byte `NFC_SPLIT` or `NFC_LOOKUP` is replaced by the parts that `mapping`
returns, each of which is a mark or a starter without a decomposition.
`push_starter` first composes the marks into the starter with
`compose_marks`. When no mark is left and the new starter has the byte
`NFC_JOINS`, it asks `compose` for the composite of the two starters, which
then replaces the starter. Otherwise `write_cluster` writes the starter and
its marks, and the new starter takes the place of the old one.

`compose_marks` sorts `marks` by class with a stable sort, and only when a
mark has a lower class than the mark before it, so marks of the same class
keep their order and marks in order cost one pass. It then asks `composite`
for the composite of the starter and each mark whose class is higher than
the class of the last mark that stayed. A composite replaces the starter,
and a mark without a composite stays in `marks`.

`is_nfc` tells whether a string is in Normalization Form C. It returns
`true` after one pass when every code point has the byte 0 or `NFC_SPLIT`,
and compares the string with `nfc` of it otherwise.

The tests check `nfc` on composed text, marks out of order, a run of 100,000
marks, Hangul jamo, singletons, and composition exclusions.
`nfc_class_tells_the_rows_of_the_decomposition_table_apart` walks every code
point and checks that its byte is `NFC_SPLIT` or `NFC_LOOKUP` exactly when
`DECOMPOSITION` has a row for it, and
`code_points_that_nfc_tries_to_join_to_a_starter_are_second_code_points_or_jamo`
checks the code points with the byte `NFC_JOINS`.
`code_points_that_nfc_holds_are_starters_that_join_nothing_before_them`
checks that an inert code point is the second code point of no row of
`COMPOSITION`, and that the first code point of its decomposition, or the
code point itself without one, has the byte 0, is no second code point, and
is no vowel or trailing jamo.
`nfc_of_one_code_point_that_it_holds_is_that_code_point` checks that such a
code point comes back unchanged from a `Composer`.

## IDNA mapping, bidi classes, and joining types

These lookups are what a caller needs to write an international domain name
in ASCII, together with `nfc`.

`idna` returns the status of a code point in the IDNA mapping table of UTS
#46 for Unicode 18.0.0 as an `Idna`: `Valid`, `Ignored`, `Disallowed`,
`Deviation`, or `Mapped` with the code points that the code point maps to.
`IDNA_INDEX` gives each block of 256 code points up to `0xE01FF` the index
of its 256 values in `IDNA_BLOCKS`, which stores equal blocks once, and a
code point past the last block is `Disallowed`. A value from 0 to 3 is a
status, and a value of 4 or more is 4 plus the number of a mapping.
`IDNA_MAPPING_START` gives the start of each of the 4007 mappings in
`IDNA_MAPPING` and ends with the length of that table, so `idna` returns a
mapping as a slice of the table without an allocation.
`every_idna_mapping_is_a_slice_of_the_mapping_table` checks that the
starts rise, that the last one is the length of `IDNA_MAPPING`, and that
every value of `IDNA_BLOCKS` and every index of `IDNA_INDEX` stays inside
its table.

`bidi_class` returns the Bidi_Class of a code point from `BIDI_CLASS` as
one of the 23 values of `BidiClass`.
`property_names_of_bidi_classes_lead_to_the_class` checks each value against
the short name of its class. `joining_type` returns the Joining_Type from
`JOINING_TYPE` as a `JoiningType`, and `NonJoining` for a code point without
a row.

`is_virama` tells whether the canonical combining class of a code point is
9, Virama. It reads the byte of `nfc_class`, which is the combining class
of a mark without a row in `DECOMPOSITION`, and
`is_virama_is_true_for_the_marks_of_combining_class_9` counts its 69 code
points.

## Generator

`cargo run -p generate` writes `src/tables.rs`. It uses only the standard
library, and runs `curl` and `rustfmt` as commands.

```mermaid
flowchart LR
    web["www.unicode.org/Public/18.0.0"] -- curl --> cache["target/ucd/18.0.0"]
    cache --> source["source: rows, missing, aliases"]
    source --> rules["tables: one value for each code point"]
    rules --> text["write: Output"]
    text --> file["src/tables.rs"]
    file --> fmt["rustfmt"]
```

`Source::read` returns a data file from `target/ucd/`, in a directory for
each Unicode version, and downloads it first when it is missing. The
download goes to a name that ends in `.part` and is renamed when it is
complete, so a download that was cut off is never read as a data file.

`rows` splits a line of a data file into its range of code points and its
fields, and `missing` reads the `@missing` lines, which give the default of
a property in a comment. Most functions of `tables.rs` fill a `Vec` with one
value for each code point and turn it into rows with `ranges`, which joins
neighbors with the same value, so the ranges do not depend on how a data
file splits them. A value that the generator does not know, such as a new
value of Grapheme_Cluster_Break or a new status in the IDNA mapping table,
ends the run with an error instead of a table without it. A binary property
that `PROPERTIES` and `PROPERTIES_WITHOUT_A_PCRE2_NAME` do not list is left
out.

| Table                                     | Data files                                            | Rule                                          |
| ----------------------------------------- | ----------------------------------------------------- | --------------------------------------------- |
| `GENERAL_CATEGORY`                        | `UnicodeData.txt`, `PropertyValueAliases.txt`         | A code point without a line is `Cn`           |
| `Script`, `SCRIPT`                        | `Scripts.txt`, `DerivedAge.txt`                       | `Unknown` comes first, and the others follow by the version of Unicode that assigned the oldest code point of the script, and by name within a version |
| `SCRIPT_EXTENSIONS`, `SCRIPT_EXTENSION_LISTS` | `ScriptExtensions.txt`, `PropertyValueAliases.txt` | Each list follows the order of `Script` and is stored once, in the order of the first code point that has it |
| `GRAPHEME_BREAK`                          | `GraphemeBreakProperty.txt`, `emoji-data.txt`         | Extended_Pictographic first, and the values of the first file over it |
| `BIDI_CLASS`                              | `DerivedBidiClass.txt`, `PropertyValueAliases.txt`    | The `@missing` lines give the defaults        |
| `BinaryProperty`, `BINARY_PROPERTIES`     | `DerivedCoreProperties.txt`, `PropList.txt`, `DerivedBinaryProperties.txt`, `emoji-data.txt`, `BidiMirroring.txt` | The order is that of `PROPERTIES`, the properties that PCRE2 names, and then of `PROPERTIES_WITHOUT_A_PCRE2_NAME`, and a property without code points is an error |
| `SENTENCE_BREAK`, `WORD_BREAK`            | `SentenceBreakProperty.txt`, `WordBreakProperty.txt`, `PropertyValueAliases.txt` | Only the code points that the file lists |
| `AGE`                                     | `DerivedAge.txt`                                      | Only the code points that the file lists      |
| `CASE_FOLD_MAP`, `CASE_FOLD_SETS`         | `CaseFolding.txt`                                     | The lines with the status `C` or `S`, and the sets in the order of the code point they fold to |
| `PROPERTY_NAMES`                          | `PropertyValueAliases.txt`, `PropertyAliases.txt`     | The categories and their groups, the short names of the bidi classes after `bidi`, every alias of a script in `SCRIPT` and of a property in `PROPERTIES`, and `OTHER_NAMES` |
| `GENERAL_CATEGORY_NAMES`, `GRAPHEME_BREAK_NAMES`, `SENTENCE_BREAK_NAMES`, `WORD_BREAK_NAMES`, `AGE_NAMES` | `PropertyValueAliases.txt` | Every alias of a value that a code point has, without `Other` and `NA` |
| `BINARY_PROPERTY_NAMES`                   | `PropertyAliases.txt`                                 | Every alias of a variant of `BinaryProperty` except `BidiMirroringGlyph` and `IndicConjunctBreak` |
| `DECOMPOSITION`, `DECOMPOSITION_PARTS`    | `UnicodeData.txt`                                     | The mappings without a tag in angle brackets, applied until none is left |
| `COMPOSITION`                             | `UnicodeData.txt`, `DerivedNormalizationProps.txt`    | The mappings to two code points outside `Full_Composition_Exclusion` |
| `NFC_CLASS_INDEX`, `NFC_CLASS_BLOCKS`     | The same two files                                    | The bytes of [Normalization Form C](#normalization-form-c) |
| `JOINING_TYPE`                            | `DerivedJoiningType.txt`, `PropertyValueAliases.txt`  | Only the code points that the file lists      |
| `IDNA_INDEX`, `IDNA_BLOCKS`, `IDNA_MAPPING_START`, `IDNA_MAPPING` | `IdnaMappingTable.txt` of UTS #46 | Equal mappings are stored once, numbered in the order in which the file first gives them |

`variant` turns a long name such as `Old_Italic` into the name of a variant,
`OldItalic`. The rows name the variants, so a name that `src/values.rs` lacks
is an error of the compiler and not a wrong value. The doc comment of each
variant of `Script` and `BinaryProperty` gives the long and the short name of
the alias files, and a variant without an alias ends the run with an error.

The order of the variants is part of the API, because a caller may convert one
to a number, as an index for example. The order of `Script` puts the scripts
of a new Unicode version after the older ones, and a new binary property goes
to the end of `BinaryProperty`.

## Benchmark and fuzzing

`benches/speed.rs` times each lookup over a text of four scripts, `is_nfc` and
`nfc` over ASCII, Latin, Japanese, and Korean text, composed and decomposed,
and `lookup_property_name`, `property_ranges`, and the operations of `CharSet`
on `\w`. It prints the least time of 30 runs in nanoseconds, for one code
point, for one byte, or for one call. `.github/workflows/bench.yml` runs it for
the base and the head of a pull request with the label `benchmark`.

`fuzz/` is a workspace of its own, so its dependency stays out of the lock file
of the crate. The target `normalize` reads its input as text, with a
replacement character for invalid UTF-8, and checks that `is_nfc` is true
exactly when `nfc` changes nothing, that `nfc` changes no result of its own,
and that a text, its canonical decomposition from `decompose`, and the join of
its two normalized halves have the same `nfc`. The target `charset` reads two
lists of ranges below U+3000 and a `CaseMode` from its input. It compares
`union`, `intersect`, `subtract`, `xor`, and `negate` with the same operation on
one flag for each code point, compares `case_closure` with
`caseless_equivalents` of every member, and checks that the ranges of a result
are sorted and leave a gap between them. ClusterFuzzLite runs both through
`.clusterfuzzlite/build.sh`.

## Unicode version

`VERSION` in `generate/src/main.rs` is the Unicode version of the tables. An
update to a new version takes these steps in one change:

1. Set `VERSION` and run `cargo run -p generate`.
2. Replace `tests/GraphemeBreakTest.txt` with `ucd/auxiliary/GraphemeBreakTest.txt`
   of the new version, and the number of its lines in
   `tests/grapheme_break_test.rs`.
3. Add the values that Unicode adds to `src/values.rs`, check that `Script`
   only grows at its end, and read the changes of UAX #29 for the rules in
   `joins`.
4. Change the version and the numbers in `README.md`, in this file, and in
   the documentation of the crate.

The job `tables` of `.github/workflows/ci.yml` runs the generator with a
fresh download and fails when `src/tables.rs` differs from its output, so an
edit of the tables by hand does not pass.
