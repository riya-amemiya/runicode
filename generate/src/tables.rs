use crate::Result;
use crate::source::{self, CODE_POINTS, Source, aliases, code_points, loose, missing, rows};
use crate::write::{Output, array, hex, slice, variant};
use std::collections::{BTreeMap, BTreeSet, HashMap};

const BLOCK: usize = 256;

const UNKNOWN: &str = "Unknown";

const OTHER: &str = "Other";
const EXTENDED_PICTOGRAPHIC: &str = "Extended_Pictographic";

const GRAPHEME_BREAKS: [&str; 15] = [
    "CR",
    "LF",
    "Control",
    "Extend",
    "Prepend",
    "SpacingMark",
    "L",
    "V",
    "T",
    "LV",
    "LVT",
    "Regional_Indicator",
    OTHER,
    "ZWJ",
    EXTENDED_PICTOGRAPHIC,
];

const ASCII: &str = "ASCII";
const BIDI_MIRRORED: &str = "Bidi_Mirrored";
const BIDI_MIRRORING_GLYPH: &str = "Bidi_Mirroring_Glyph";
const CONJUNCT_BREAK: &str = "InCB";
const CASED_LETTER: &str = "LC";

const PROPERTIES: [&str; 57] = [
    ASCII,
    "ASCII_Hex_Digit",
    "Alphabetic",
    "Bidi_Control",
    BIDI_MIRRORING_GLYPH,
    "Case_Ignorable",
    "Cased",
    "Changes_When_Casefolded",
    "Changes_When_Casemapped",
    "Changes_When_Lowercased",
    "Changes_When_Titlecased",
    "Changes_When_Uppercased",
    "Dash",
    "Default_Ignorable_Code_Point",
    "Deprecated",
    "Diacritic",
    "Emoji",
    "Emoji_Component",
    "Emoji_Modifier",
    "Emoji_Modifier_Base",
    "Emoji_Presentation",
    EXTENDED_PICTOGRAPHIC,
    "Extender",
    "Grapheme_Base",
    "Grapheme_Extend",
    "Grapheme_Link",
    "Hex_Digit",
    "IDS_Binary_Operator",
    "IDS_Trinary_Operator",
    "IDS_Unary_Operator",
    "ID_Compat_Math_Continue",
    "ID_Compat_Math_Start",
    "ID_Continue",
    "ID_Start",
    "Ideographic",
    CONJUNCT_BREAK,
    "Join_Control",
    "Logical_Order_Exception",
    "Lowercase",
    "Math",
    "Modifier_Combining_Mark",
    "Noncharacter_Code_Point",
    "Pattern_Syntax",
    "Pattern_White_Space",
    "Prepended_Concatenation_Mark",
    "Quotation_Mark",
    "Radical",
    "Regional_Indicator",
    "Sentence_Terminal",
    "Soft_Dotted",
    "Terminal_Punctuation",
    "Unified_Ideograph",
    "Uppercase",
    "Variation_Selector",
    "White_Space",
    "XID_Continue",
    "XID_Start",
];

const PROPERTIES_WITHOUT_A_PCRE2_NAME: [&str; 10] = [
    BIDI_MIRRORED,
    "Hyphen",
    "Other_Alphabetic",
    "Other_Default_Ignorable_Code_Point",
    "Other_Grapheme_Extend",
    "Other_ID_Continue",
    "Other_ID_Start",
    "Other_Lowercase",
    "Other_Math",
    "Other_Uppercase",
];

const SCRIPT_ABOUT: &str = "\
A value of the property `Script`. Each variant gives the name of its script in Unicode
and the four-letter code.

The order is that of the versions of Unicode that added the scripts, after `Unknown`.";

const BINARY_PROPERTY_ABOUT: &str = "\
A property that a code point has or does not have. Each variant gives the name of its
property in Unicode and the short name.";

const OTHER_NAMES: [(&str, &str); 8] = [
    ("any", "Any"),
    ("l&", "CasedLetter"),
    ("lc", "CasedLetter"),
    ("xan", "Alphanumeric"),
    ("xps", "Space"),
    ("xsp", "Space"),
    ("xuc", "UniversalCharacterName"),
    ("xwd", "Word"),
];

const COMBINING_JOINS: u8 = 253;
const COMBINING_SPLIT: u8 = 254;
const COMBINING_LOOKUP: u8 = 255;
const VOWEL_JAMO: std::ops::RangeInclusive<u32> = 0x1161..=0x1175;
const TRAILING_JAMO: std::ops::RangeInclusive<u32> = 0x11a8..=0x11c2;

const IDNA_DISALLOWED: u16 = 2;
const IDNA_MAPPED: u16 = 4;

pub fn generate(source: &Source) -> Result<String> {
    let characters = Characters::read(source)?;
    let scripts = Scripts::read(source)?;
    let bidi = Bidi::read(source)?;
    let emoji = source.read("ucd/emoji/emoji-data.txt")?;

    let mut out = Output::new(
        "use super::values::age;\nuse super::{Age, BidiClass, CategoryGroup, GeneralCategory, GraphemeBreak, JoiningType, Property, SentenceBreak, WordBreak};",
    );
    out.enumeration("Script", SCRIPT_ABOUT, &scripts.variants(source)?);
    out.enumeration(
        "BinaryProperty",
        BINARY_PROPERTY_ABOUT,
        &binary_variants(source)?,
    );
    out.table(
        "GENERAL_CATEGORY",
        "(u32, u32, GeneralCategory)",
        spans(
            "GeneralCategory",
            &characters.names.long,
            ranges(&characters.categories),
        ),
    );
    out.table(
        "SCRIPT",
        "(u32, u32, Script)",
        spans("Script", &scripts.names, ranges(&scripts.values)),
    );
    out.table(
        "GRAPHEME_BREAK",
        "(u32, u32, GraphemeBreak)",
        spans(
            "GraphemeBreak",
            &GRAPHEME_BREAKS,
            ranges(&grapheme_breaks(source, &emoji)?),
        ),
    );
    out.table(
        "BIDI_CLASS",
        "(u32, u32, BidiClass)",
        spans("BidiClass", &bidi.names.long, ranges(&bidi.values)),
    );
    scripts.write(source, &mut out)?;
    properties(source, &emoji, &mut out)?;
    case_folding(source, &mut out)?;
    property_names(source, &characters, &scripts, &bidi, &mut out)?;
    category_names(source, &mut out)?;
    breaks(source, &mut out)?;
    age_table(source, &mut out)?;
    normalization(source, &characters, &mut out)?;
    joining_types(source, &mut out)?;
    idna(source, &mut out)?;
    Ok(out.finish())
}

struct Names {
    short: Vec<String>,
    long: Vec<String>,
}

impl Names {
    fn read(source: &Source, property: &str) -> Result<Names> {
        let text = source.read("ucd/PropertyValueAliases.txt")?;
        let names: BTreeMap<&str, &str> = aliases(&text)
            .iter()
            .filter(|a| a[0] == property)
            .map(|a| (a[1], a[2]))
            .collect();
        let (short, long) = names
            .into_iter()
            .map(|(short, long)| (short.to_owned(), long.to_owned()))
            .unzip();
        Ok(Names { short, long })
    }
}

struct Characters {
    names: Names,
    categories: Vec<u8>,
    combining: Vec<u8>,
    decompositions: BTreeMap<u32, Vec<u32>>,
}

impl Characters {
    fn read(source: &Source) -> Result<Characters> {
        let names = Names::read(source, "gc")?;
        let text = source.read("ucd/UnicodeData.txt")?;
        let mut out = Characters {
            categories: vec![position(&names.short, "Cn")?; CODE_POINTS],
            combining: vec![0; CODE_POINTS],
            decompositions: BTreeMap::new(),
            names,
        };
        let mut first = None;
        for mut row in rows(&text)? {
            if row.field(0)?.ends_with(", First>") {
                first = Some(row.first);
                continue;
            }
            row.first = first.take().unwrap_or(row.first);
            row.fill(
                &mut out.categories,
                position(&out.names.short, row.field(1)?)?,
            );
            let class = row.field(2)?;
            let class = class.parse().map_err(|e| format!("{class}: {e}"))?;
            row.fill(&mut out.combining, class);
            let mapping = row.field(4)?;
            if !mapping.is_empty() && !mapping.starts_with('<') {
                out.decompositions.insert(row.first, code_points(mapping)?);
            }
        }
        Ok(out)
    }

    fn decompose(&self, c: u32) -> Vec<u32> {
        match self.decompositions.get(&c) {
            Some(parts) => parts.iter().flat_map(|&p| self.decompose(p)).collect(),
            None => vec![c],
        }
    }
}

struct Scripts {
    names: Vec<String>,
    values: Vec<u8>,
}

impl Scripts {
    fn read(source: &Source) -> Result<Scripts> {
        let text = source.read("ucd/Scripts.txt")?;
        let rows = rows(&text)?;
        let ages = ages(source)?;
        let mut oldest: BTreeMap<&str, Age> = BTreeMap::new();
        for row in &rows {
            let age = ages[row.first as usize..=row.last as usize]
                .iter()
                .copied()
                .fold(UNASSIGNED, Age::min);
            let known = oldest.entry(row.field(0)?).or_insert(age);
            *known = age.min(*known);
        }
        let mut order: Vec<(&str, Age)> = oldest.into_iter().collect();
        order.sort_by_key(|script| script.1);
        let names: Vec<String> = std::iter::once(UNKNOWN)
            .chain(order.into_iter().map(|script| script.0))
            .map(str::to_owned)
            .collect();
        let mut values = vec![position(&names, UNKNOWN)?; CODE_POINTS];
        for row in &rows {
            row.fill(&mut values, position(&names, row.field(0)?)?);
        }
        Ok(Scripts { names, values })
    }

    fn variants(&self, source: &Source) -> Result<Vec<(String, String)>> {
        let values = source.read("ucd/PropertyValueAliases.txt")?;
        let values: HashMap<&str, &str> = aliases(&values)
            .iter()
            .filter(|a| a[0] == "sc")
            .map(|a| (a[2], a[1]))
            .collect();
        self.names
            .iter()
            .map(|name| match values.get(name.as_str()) {
                Some(short) => Ok((variant(name), both_names(name, short))),
                None => Err(format!("{name}: a script without a code")),
            })
            .collect()
    }

    fn write(&self, source: &Source, out: &mut Output) -> Result<()> {
        let values = source.read("ucd/PropertyValueAliases.txt")?;
        let values = aliases(&values);
        let short: HashMap<&str, &str> = values
            .iter()
            .filter(|a| a[0] == "sc")
            .map(|a| (a[1], a[2]))
            .collect();
        let text = source.read("ucd/ScriptExtensions.txt")?;
        let mut lists: Vec<Vec<u8>> = vec![Vec::new()];
        let mut extensions = vec![0u16; CODE_POINTS];
        let mut rows = rows(&text)?;
        rows.sort_by_key(|row| row.first);
        for row in rows {
            let mut list = row
                .field(0)?
                .split_whitespace()
                .map(|code| {
                    let name = short
                        .get(code)
                        .ok_or_else(|| format!("{code}: no script"))?;
                    position(&self.names, name)
                })
                .collect::<Result<Vec<u8>>>()?;
            list.sort_unstable();
            row.fill(&mut extensions, intern(&mut lists, list) as u16);
        }
        out.table(
            "SCRIPT_EXTENSIONS",
            "(u32, u32, u16)",
            ranges(&extensions)
                .filter(|r| r.2 != 0)
                .map(|(first, last, id)| format!("({}, {}, {id})", hex(first), hex(last))),
        );
        out.table(
            "SCRIPT_EXTENSION_LISTS",
            "&[Script]",
            lists.iter().map(|list| {
                slice(
                    list.iter()
                        .map(|&id| value("Script", &self.names[usize::from(id)])),
                )
            }),
        );
        Ok(())
    }
}

type Age = (u8, u8);

const UNASSIGNED: Age = (u8::MAX, u8::MAX);

fn ages(source: &Source) -> Result<Vec<Age>> {
    let text = source.read("ucd/DerivedAge.txt")?;
    let mut ages = vec![UNASSIGNED; CODE_POINTS];
    for row in rows(&text)? {
        row.fill(&mut ages, age(row.field(0)?)?);
    }
    Ok(ages)
}

pub fn age(version: &str) -> Result<Age> {
    version
        .split_once('.')
        .and_then(|(major, minor)| Some((major.parse().ok()?, minor.parse().ok()?)))
        .ok_or_else(|| format!("{version}: no version of Unicode"))
}

struct Bidi {
    names: Names,
    values: Vec<u8>,
}

impl Bidi {
    fn read(source: &Source) -> Result<Bidi> {
        let names = Names::read(source, "bc")?;
        let text = source.read("ucd/extracted/DerivedBidiClass.txt")?;
        let mut values = vec![0; CODE_POINTS];
        for row in missing(&text)? {
            row.fill(&mut values, position(&names.long, row.field(0)?)?);
        }
        for row in rows(&text)? {
            row.fill(&mut values, position(&names.short, row.field(0)?)?);
        }
        Ok(Bidi { names, values })
    }
}

fn grapheme_breaks(source: &Source, emoji: &str) -> Result<Vec<u8>> {
    let mut values = vec![position(&GRAPHEME_BREAKS, OTHER)?; CODE_POINTS];
    for row in rows(emoji)? {
        if row.field(0)? == EXTENDED_PICTOGRAPHIC {
            row.fill(
                &mut values,
                position(&GRAPHEME_BREAKS, EXTENDED_PICTOGRAPHIC)?,
            );
        }
    }
    let text = source.read("ucd/auxiliary/GraphemeBreakProperty.txt")?;
    for row in rows(&text)? {
        row.fill(&mut values, position(&GRAPHEME_BREAKS, row.field(0)?)?);
    }
    Ok(values)
}

fn properties(source: &Source, emoji: &str, out: &mut Output) -> Result<()> {
    let mirroring = source.read("ucd/BidiMirroring.txt")?;
    let core = source.read("ucd/DerivedCoreProperties.txt")?;
    let list = source.read("ucd/PropList.txt")?;
    let derived = source.read("ucd/extracted/DerivedBinaryProperties.txt")?;
    let names: Vec<&str> = binary_properties().collect();
    let mut sets = vec![vec![false; CODE_POINTS]; names.len()];
    for row in rows(&mirroring)? {
        row.fill(
            &mut sets[usize::from(position(&names, BIDI_MIRRORING_GLYPH)?)],
            true,
        );
    }
    for text in [&core, &list, &derived, emoji] {
        for row in rows(text)? {
            if let Ok(id) = position(&names, row.field(0)?) {
                row.fill(&mut sets[usize::from(id)], true);
            }
        }
    }
    sets[usize::from(position(&names, ASCII)?)][..0x80].fill(true);
    if let Some(id) = sets.iter().position(|set| !set.contains(&true)) {
        return Err(format!("{}: no code points", names[id]));
    }
    out.table(
        "BINARY_PROPERTIES",
        "&[(u32, u32)]",
        sets.iter().map(|set| {
            slice(
                ranges(set)
                    .filter(|r| r.2)
                    .map(|(first, last, _)| format!("({}, {})", hex(first), hex(last))),
            )
        }),
    );
    Ok(())
}

fn case_folding(source: &Source, out: &mut Output) -> Result<()> {
    let text = source.read("ucd/CaseFolding.txt")?;
    let mut folds: BTreeMap<u32, BTreeSet<u32>> = BTreeMap::new();
    for row in rows(&text)? {
        if matches!(row.field(0)?, "C" | "S") {
            let target = source::code_point(row.field(1)?)?;
            folds.entry(target).or_default().extend([row.first, target]);
        }
    }
    let map: BTreeMap<u32, usize> = folds
        .values()
        .enumerate()
        .flat_map(|(id, set)| set.iter().map(move |&c| (c, id)))
        .collect();
    out.table(
        "CASE_FOLD_MAP",
        "(u32, u16)",
        map.iter().map(|(&c, id)| format!("({}, {id})", hex(c))),
    );
    out.table(
        "CASE_FOLD_SETS",
        "&[u32]",
        folds.values().map(|set| slice(set.iter().map(|&c| hex(c)))),
    );
    Ok(())
}

fn property_names(
    source: &Source,
    characters: &Characters,
    scripts: &Scripts,
    bidi: &Bidi,
    out: &mut Output,
) -> Result<()> {
    let mut names = NameTable::default();
    for (name, property) in OTHER_NAMES {
        names.add(name, property)?;
    }
    for (name, long) in characters.names.short.iter().zip(&characters.names.long) {
        if name != CASED_LETTER {
            names.add(name, &category(name, long))?;
        }
    }
    for (name, long) in bidi.names.short.iter().zip(&bidi.names.long) {
        names.add(&format!("bidi{name}"), &property("BidiClass", long))?;
    }
    let values = source.read("ucd/PropertyValueAliases.txt")?;
    for alias in aliases(&values).iter().filter(|a| a[0] == "sc") {
        if scripts.names.iter().any(|name| name == alias[2]) {
            for name in &alias[1..] {
                names.add(name, &property("Script", alias[2]))?;
            }
        }
    }
    let text = source.read("ucd/PropertyAliases.txt")?;
    let properties = aliases(&text);
    let add = |names: &mut NameTable, name: &str, value: &str| {
        names.add(name, value)?;
        properties
            .iter()
            .filter(|a| a[1] == name)
            .flatten()
            .try_for_each(|alias| names.add(alias, value))
    };
    for name in PROPERTIES {
        let value = format!("Binary({})", value("BinaryProperty", property_name(name)));
        match name {
            BIDI_MIRRORING_GLYPH => add(&mut names, BIDI_MIRRORED, &value)?,
            _ => add(&mut names, name, &value)?,
        }
    }
    let mut binary = NameTable::default();
    for name in
        binary_properties().filter(|name| !matches!(*name, BIDI_MIRRORING_GLYPH | CONJUNCT_BREAK))
    {
        add(&mut binary, name, &variant(name))?;
    }
    names.write("PROPERTY_NAMES", "Property", out);
    binary.write("BINARY_PROPERTY_NAMES", "BinaryProperty", out);
    Ok(())
}

#[derive(Default)]
pub struct NameTable {
    values: BTreeMap<String, String>,
}

impl NameTable {
    pub fn add(&mut self, name: &str, value: &str) -> Result<()> {
        match self.values.insert(loose(name), value.to_owned()) {
            Some(known) if known != value => {
                Err(format!("{name}: a name of {known} and of {value}"))
            }
            _ => Ok(()),
        }
    }

    pub fn write(self, table: &str, kind: &str, out: &mut Output) {
        out.table(
            table,
            &format!("(&str, {kind})"),
            self.values
                .into_iter()
                .map(|(name, value)| format!("({name:?}, {kind}::{value})")),
        );
    }
}

fn category_names(source: &Source, out: &mut Output) -> Result<()> {
    let text = source.read("ucd/PropertyValueAliases.txt")?;
    let mut names = NameTable::default();
    for alias in aliases(&text).iter().filter(|a| a[0] == "gc") {
        for name in &alias[1..] {
            names.add(name, &category(alias[1], alias[2]))?;
        }
    }
    names.write("GENERAL_CATEGORY_NAMES", "Property", out);
    Ok(())
}

fn category(short: &str, long: &str) -> String {
    match short.len() {
        1 => property("CategoryGroup", long),
        _ if short == CASED_LETTER => variant(long),
        _ => property("GeneralCategory", long),
    }
}

fn breaks(source: &Source, out: &mut Output) -> Result<()> {
    break_names(
        source,
        out,
        "GCB",
        "GraphemeBreak",
        "GRAPHEME_BREAK",
        |name| GRAPHEME_BREAKS.contains(&name),
    )?;
    for (file, property, kind, table) in [
        (
            "SentenceBreakProperty",
            "SB",
            "SentenceBreak",
            "SENTENCE_BREAK",
        ),
        ("WordBreakProperty", "WB", "WordBreak", "WORD_BREAK"),
    ] {
        let text = source.read(&format!("ucd/auxiliary/{file}.txt"))?;
        let names = Names::read(source, property)?.long;
        let other = position(&names, OTHER)?;
        let mut values = vec![other; CODE_POINTS];
        for row in rows(&text)? {
            row.fill(&mut values, position(&names, row.field(0)?)?);
        }
        out.table(
            table,
            &format!("(u32, u32, {kind})"),
            spans(kind, &names, ranges(&values).filter(|r| r.2 != other)),
        );
        break_names(source, out, property, kind, table, |name| {
            position(&names, name).is_ok_and(|id| values.contains(&id))
        })?;
    }
    Ok(())
}

fn break_names(
    source: &Source,
    out: &mut Output,
    key: &str,
    kind: &str,
    table: &str,
    is_used: impl Fn(&str) -> bool,
) -> Result<()> {
    let text = source.read("ucd/PropertyValueAliases.txt")?;
    let mut names = NameTable::default();
    for alias in aliases(&text)
        .iter()
        .filter(|a| a[0] == key && a[2] != OTHER && is_used(a[2]))
    {
        for name in &alias[1..] {
            names.add(name, &property(kind, alias[2]))?;
        }
    }
    names.write(&format!("{table}_NAMES"), "Property", out);
    Ok(())
}

fn age_table(source: &Source, out: &mut Output) -> Result<()> {
    out.table(
        "AGE",
        "(u32, u32, Age)",
        ranges(&ages(source)?).filter(|r| r.2 != UNASSIGNED).map(
            |(first, last, (major, minor))| {
                format!("({}, {}, age({major}, {minor}))", hex(first), hex(last))
            },
        ),
    );
    let text = source.read("ucd/PropertyValueAliases.txt")?;
    let mut names = NameTable::default();
    for alias in aliases(&text)
        .iter()
        .filter(|a| a[0] == "age" && a[1] != "NA")
    {
        let (major, minor) = age(alias[1])?;
        for name in &alias[1..] {
            names.add(name, &format!("Age(age({major}, {minor}))"))?;
        }
    }
    names.write("AGE_NAMES", "Property", out);
    Ok(())
}

fn binary_properties() -> impl Iterator<Item = &'static str> {
    PROPERTIES
        .into_iter()
        .chain(PROPERTIES_WITHOUT_A_PCRE2_NAME)
}

fn binary_variants(source: &Source) -> Result<Vec<(String, String)>> {
    let text = source.read("ucd/PropertyAliases.txt")?;
    let short: HashMap<&str, &str> = aliases(&text).iter().map(|a| (a[1], a[0])).collect();
    binary_properties()
        .map(|name| {
            let about = match name {
                ASCII => "A code point up to `U+007F`, a property of PCRE2.".to_owned(),
                BIDI_MIRRORING_GLYPH => {
                    "A mirrored glyph in `BidiMirroring.txt`, `Bidi_Mirrored` of PCRE2.".to_owned()
                }
                CONJUNCT_BREAK => {
                    "Any value of `Indic_Conjunct_Break` but `None`, `InCB` of PCRE2.".to_owned()
                }
                _ => match short.get(name) {
                    Some(short) => both_names(name, short),
                    None => return Err(format!("{name}: a property without an alias")),
                },
            };
            Ok((variant(property_name(name)), about))
        })
        .collect()
}

fn both_names(long: &str, short: &str) -> String {
    if long == short {
        format!("`{long}`.")
    } else {
        format!("`{long}`, `{short}`.")
    }
}

fn property_name(name: &str) -> &str {
    match name {
        CONJUNCT_BREAK => "Indic_Conjunct_Break",
        _ => name,
    }
}

fn property(kind: &str, name: &str) -> String {
    format!("{kind}({})", value(kind, name))
}

fn value(kind: &str, name: &str) -> String {
    format!("{kind}::{}", variant(name))
}

fn normalization(source: &Source, characters: &Characters, out: &mut Output) -> Result<()> {
    let full: BTreeMap<u32, Vec<u32>> = characters
        .decompositions
        .keys()
        .map(|&c| (c, characters.decompose(c)))
        .collect();
    let mut parts = Vec::new();
    let mut decompositions = Vec::new();
    for (&c, mapped) in &full {
        decompositions.push(format!("({}, {}, {})", hex(c), parts.len(), mapped.len()));
        parts.extend_from_slice(mapped);
    }
    out.table("DECOMPOSITION", "(u32, u16, u8)", decompositions);
    out.table("DECOMPOSITION_PARTS", "u32", parts.iter().map(|&c| hex(c)));

    let text = source.read("ucd/DerivedNormalizationProps.txt")?;
    let mut excluded = vec![false; CODE_POINTS];
    for row in rows(&text)? {
        if row.field(0)? == "Full_Composition_Exclusion" {
            row.fill(&mut excluded, true);
        }
    }
    let compositions: BTreeMap<(u32, u32), u32> = characters
        .decompositions
        .iter()
        .filter(|(c, _)| !excluded[**c as usize])
        .filter_map(|(&c, mapped)| match mapped[..] {
            [a, b] => Some(((a, b), c)),
            _ => None,
        })
        .collect();
    out.table(
        "COMPOSITION",
        "(u32, u32, u32)",
        compositions
            .iter()
            .map(|(&(a, b), &c)| format!("({}, {}, {})", hex(a), hex(b), hex(c))),
    );

    let joins: BTreeSet<u32> = compositions
        .keys()
        .map(|pair| pair.1)
        .chain(VOWEL_JAMO)
        .chain(TRAILING_JAMO)
        .collect();
    let active = |c: u32| {
        characters.combining[c as usize] != 0 || excluded[c as usize] || joins.contains(&c)
    };
    let classes: Vec<u8> = (0..CODE_POINTS as u32)
        .map(|c| match full.get(&c) {
            Some(mapped) if active(c) || active(mapped[0]) => COMBINING_LOOKUP,
            Some(_) => COMBINING_SPLIT,
            None if characters.combining[c as usize] != 0 => characters.combining[c as usize],
            None if joins.contains(&c) => COMBINING_JOINS,
            None => 0,
        })
        .collect();
    if characters
        .combining
        .iter()
        .any(|&class| class >= COMBINING_JOINS)
    {
        return Err("a canonical combining class over 252".to_owned());
    }
    blocks("NFC_CLASS", "u8", &classes, 0, out)
}

fn joining_types(source: &Source, out: &mut Output) -> Result<()> {
    let text = source.read("ucd/extracted/DerivedJoiningType.txt")?;
    let names = Names::read(source, "jt")?;
    let rest = position(&names.short, "U")?;
    let mut values = vec![rest; CODE_POINTS];
    for row in rows(&text)? {
        row.fill(&mut values, position(&names.short, row.field(0)?)?);
    }
    out.table(
        "JOINING_TYPE",
        "(u32, u32, JoiningType)",
        spans(
            "JoiningType",
            &names.long,
            ranges(&values).filter(|r| r.2 != rest),
        ),
    );
    Ok(())
}

fn idna(source: &Source, out: &mut Output) -> Result<()> {
    let text = source.read("idna/IdnaMappingTable.txt")?;
    let mut mappings: Vec<Vec<u32>> = Vec::new();
    let mut ids: HashMap<Vec<u32>, usize> = HashMap::new();
    let mut values = vec![IDNA_DISALLOWED; CODE_POINTS];
    for row in rows(&text)? {
        let value = match row.field(0)? {
            "valid" => 0,
            "ignored" => 1,
            "disallowed" => IDNA_DISALLOWED,
            "deviation" => 3,
            "mapped" => {
                let mapped = code_points(row.field(1)?)?;
                let id = *ids.entry(mapped).or_insert_with_key(|mapped| {
                    mappings.push(mapped.clone());
                    mappings.len() - 1
                });
                IDNA_MAPPED + id as u16
            }
            status => return Err(format!("{status}: no IDNA status")),
        };
        row.fill(&mut values, value);
    }
    if mappings.len() > usize::from(u16::MAX - IDNA_MAPPED) {
        return Err(format!("{} IDNA mappings", mappings.len()));
    }
    blocks("IDNA", "u16", &values, IDNA_DISALLOWED, out)?;
    let starts = mappings.iter().scan(0, |end, mapped| {
        *end += mapped.len();
        Some(*end)
    });
    out.table(
        "IDNA_MAPPING_START",
        "u16",
        std::iter::once(0)
            .chain(starts)
            .map(|start| start.to_string()),
    );
    out.table(
        "IDNA_MAPPING",
        "u32",
        mappings.iter().flatten().map(|&c| hex(c)),
    );
    Ok(())
}

fn blocks<T: Copy + PartialEq + ToString>(
    name: &str,
    kind: &str,
    values: &[T],
    rest: T,
    out: &mut Output,
) -> Result<()> {
    let used = values
        .iter()
        .rposition(|&v| v != rest)
        .map_or(0, |last| last / BLOCK + 1);
    let mut stored = Vec::new();
    let index: Vec<usize> = values
        .chunks(BLOCK)
        .take(used)
        .map(|block| intern(&mut stored, block))
        .collect();
    if stored.len() > BLOCK {
        return Err(format!("{name}: {} blocks", stored.len()));
    }
    out.table(
        &format!("{name}_INDEX"),
        "u8",
        index.iter().map(usize::to_string),
    );
    out.table(
        &format!("{name}_BLOCKS"),
        &format!("[{kind}; {BLOCK}]"),
        stored
            .iter()
            .map(|block| array(block.iter().map(T::to_string))),
    );
    Ok(())
}

pub fn ranges<T: Copy + PartialEq>(values: &[T]) -> impl Iterator<Item = (u32, u32, T)> {
    values.chunk_by(|a, b| a == b).scan(0, |next, chunk| {
        let first = *next;
        *next += chunk.len() as u32;
        Some((first, *next - 1, chunk[0]))
    })
}

fn spans<T: AsRef<str>>(
    kind: &str,
    names: &[T],
    ranges: impl Iterator<Item = (u32, u32, u8)>,
) -> impl Iterator<Item = String> {
    ranges.map(move |(first, last, id)| {
        let value = value(kind, names[usize::from(id)].as_ref());
        format!("({}, {}, {value})", hex(first), hex(last))
    })
}

pub fn intern<T: PartialEq>(items: &mut Vec<T>, item: T) -> usize {
    items.iter().position(|i| *i == item).unwrap_or_else(|| {
        items.push(item);
        items.len() - 1
    })
}

fn position<T: AsRef<str>>(names: &[T], name: &str) -> Result<u8> {
    names
        .iter()
        .position(|n| n.as_ref() == name)
        .and_then(|i| u8::try_from(i).ok())
        .ok_or_else(|| format!("{name}: unknown name"))
}
