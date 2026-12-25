use crate::Result;
use crate::source::{self, CODE_POINTS, Source, aliases, code_points, loose, missing, rows};
use crate::write::{Output, array, hex, slice};
use std::collections::{BTreeMap, BTreeSet, HashMap};

const BLOCK: usize = 256;

const NAMED_SCRIPTS: [(&str, &str); 7] = [
    ("SCRIPT_COMMON", "Common"),
    ("SCRIPT_INHERITED", "Inherited"),
    ("SCRIPT_HAN", "Han"),
    ("SCRIPT_HANGUL", "Hangul"),
    ("SCRIPT_HIRAGANA", "Hiragana"),
    ("SCRIPT_KATAKANA", "Katakana"),
    ("SCRIPT_BOPOMOFO", "Bopomofo"),
];

const GRAPHEME_BREAKS: [(&str, u8); 13] = [
    ("CR", 0),
    ("LF", 1),
    ("Control", 2),
    ("Extend", 3),
    ("Prepend", 4),
    ("SpacingMark", 5),
    ("L", 6),
    ("V", 7),
    ("T", 8),
    ("LV", 9),
    ("LVT", 10),
    ("Regional_Indicator", 11),
    ("ZWJ", 13),
];
const GRAPHEME_OTHER: u8 = 12;
const GRAPHEME_EXTENDED_PICTOGRAPHIC: u8 = 14;

const JOINING_TYPES: [&str; 6] = ["U", "C", "D", "L", "R", "T"];

const GROUPS: [&str; 7] = ["c", "l", "m", "n", "p", "s", "z"];

const ASCII: &str = "ASCII";
const BIDI_MIRRORED: &str = "Bidi_Mirrored";
const CONJUNCT_BREAK: &str = "InCB";

const PROPERTIES: [&str; 57] = [
    ASCII,
    "ASCII_Hex_Digit",
    "Alphabetic",
    "Bidi_Control",
    BIDI_MIRRORED,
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
    "Extended_Pictographic",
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

const OTHER_NAMES: [(&str, &str); 8] = [
    ("any", "Any"),
    ("l&", "Lamp"),
    ("lc", "Lamp"),
    ("xan", "Alnum"),
    ("xps", "PxSpace"),
    ("xsp", "Space"),
    ("xuc", "Ucnc"),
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

    let mut out = Output::new("use super::PropKind;");
    out.table(
        "GENERAL_CATEGORY",
        "(u32, u32, u8)",
        spans(&characters.categories),
    );
    out.table("SCRIPT", "(u32, u32, u8)", spans(&scripts.values));
    out.table(
        "GRAPHEME_BREAK",
        "(u32, u32, u8)",
        spans(&grapheme_breaks(source, &emoji)?),
    );
    out.table("BIDI_CLASS", "(u32, u32, u8)", spans(&bidi.values));
    scripts.write(source, &mut out)?;
    properties(source, &emoji, &mut out)?;
    case_folding(source, &mut out)?;
    property_names(source, &characters, &scripts, &bidi, &mut out)?;
    normalization(source, &characters, &mut out)?;
    joining_types(source, &mut out)?;
    idna(source, &mut out)?;
    Ok(out.finish())
}

struct Characters {
    names: Vec<String>,
    categories: Vec<u8>,
    combining: Vec<u8>,
    decompositions: BTreeMap<u32, Vec<u32>>,
}

impl Characters {
    fn read(source: &Source) -> Result<Characters> {
        let values = source.read("ucd/PropertyValueAliases.txt")?;
        let names: BTreeSet<&str> = aliases(&values)
            .iter()
            .filter(|a| a[0] == "gc" && a[1].len() == 2 && a[1] != "LC")
            .map(|a| a[1])
            .collect();
        let names: Vec<String> = names.into_iter().map(str::to_owned).collect();
        let text = source.read("ucd/UnicodeData.txt")?;
        let mut out = Characters {
            categories: vec![position(&names, "Cn")?; CODE_POINTS],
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
            row.fill(&mut out.categories, position(&out.names, row.field(1)?)?);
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
        let mut names = vec!["Unknown".to_owned()];
        let mut values = vec![0; CODE_POINTS];
        for row in rows(&text)? {
            let name = row.field(0)?;
            if !names.iter().any(|n| n == name) {
                names.push(name.to_owned());
            }
            row.fill(&mut values, position(&names, name)?);
        }
        Ok(Scripts { names, values })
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
            ranges(&extensions).filter(|r| r.2 != 0).map(|r| span(&r)),
        );
        out.table(
            "SCRIPT_EXTENSION_LISTS",
            "&[u8]",
            lists.iter().map(|l| slice(l.iter().map(u8::to_string))),
        );
        out.gap();
        out.constant("SCRIPT_UNKNOWN", "u8", 0);
        out.gap();
        out.constant("SCRIPT_COUNT", "usize", self.names.len());
        out.gap();
        for (constant, name) in NAMED_SCRIPTS {
            out.constant(constant, "u8", position(&self.names, name)?.into());
        }
        Ok(())
    }
}

struct Bidi {
    names: Vec<String>,
    values: Vec<u8>,
}

impl Bidi {
    fn read(source: &Source) -> Result<Bidi> {
        let values = source.read("ucd/PropertyValueAliases.txt")?;
        let names: BTreeMap<&str, &str> = aliases(&values)
            .iter()
            .filter(|a| a[0] == "bc")
            .map(|a| (a[1], a[2]))
            .collect();
        let long: Vec<&str> = names.values().copied().collect();
        let names: Vec<String> = names.into_keys().map(str::to_owned).collect();
        let text = source.read("ucd/extracted/DerivedBidiClass.txt")?;
        let mut values = vec![0; CODE_POINTS];
        for row in missing(&text)? {
            row.fill(&mut values, position(&long, row.field(0)?)?);
        }
        for row in rows(&text)? {
            row.fill(&mut values, position(&names, row.field(0)?)?);
        }
        Ok(Bidi { names, values })
    }
}

fn grapheme_breaks(source: &Source, emoji: &str) -> Result<Vec<u8>> {
    let ids = HashMap::from(GRAPHEME_BREAKS);
    let mut values = vec![GRAPHEME_OTHER; CODE_POINTS];
    for row in rows(emoji)? {
        if row.field(0)? == "Extended_Pictographic" {
            row.fill(&mut values, GRAPHEME_EXTENDED_PICTOGRAPHIC);
        }
    }
    let text = source.read("ucd/auxiliary/GraphemeBreakProperty.txt")?;
    for row in rows(&text)? {
        let name = row.field(0)?;
        let id = ids
            .get(name)
            .ok_or_else(|| format!("{name}: no grapheme break"))?;
        row.fill(&mut values, *id);
    }
    Ok(values)
}

fn properties(source: &Source, emoji: &str, out: &mut Output) -> Result<()> {
    let mirroring = source.read("ucd/BidiMirroring.txt")?;
    let core = source.read("ucd/DerivedCoreProperties.txt")?;
    let list = source.read("ucd/PropList.txt")?;
    let mut sets = vec![vec![false; CODE_POINTS]; PROPERTIES.len()];
    for row in rows(&mirroring)? {
        row.fill(
            &mut sets[usize::from(position(&PROPERTIES, BIDI_MIRRORED)?)],
            true,
        );
    }
    for text in [&core, &list, emoji] {
        for row in rows(text)? {
            if let Ok(id) = position(&PROPERTIES, row.field(0)?) {
                row.fill(&mut sets[usize::from(id)], true);
            }
        }
    }
    sets[usize::from(position(&PROPERTIES, ASCII)?)][..0x80].fill(true);
    if let Some(id) = sets.iter().position(|set| !set.contains(&true)) {
        return Err(format!("{}: no code points", PROPERTIES[id]));
    }
    out.table(
        "BOOL_PROPERTIES",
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
    let mut names: BTreeMap<String, (&str, usize)> = BTreeMap::new();
    let mut add = |name: String, kind, id| match names.insert(name, (kind, id)) {
        Some(old) if old != (kind, id) => Err(format!("{old:?}: a name of two properties")),
        _ => Ok(()),
    };
    for (name, kind) in OTHER_NAMES {
        add(name.to_owned(), kind, 0)?;
    }
    for (id, name) in GROUPS.iter().enumerate() {
        add((*name).to_owned(), "Gc", id)?;
    }
    for (id, name) in characters.names.iter().enumerate() {
        add(loose(name), "Pc", id)?;
    }
    for (id, name) in bidi.names.iter().enumerate() {
        add(format!("bidi{}", loose(name)), "Bidi", id)?;
    }
    let values = source.read("ucd/PropertyValueAliases.txt")?;
    for alias in aliases(&values).iter().filter(|a| a[0] == "sc") {
        if let Ok(id) = position(&scripts.names, alias[2]) {
            for name in &alias[1..] {
                add(loose(name), "Sc", id.into())?;
            }
        }
    }
    let properties = source.read("ucd/PropertyAliases.txt")?;
    let properties = aliases(&properties);
    for (id, name) in PROPERTIES.iter().enumerate() {
        add(loose(name), "Bool", id)?;
        for alias in properties.iter().filter(|a| a[1] == *name) {
            for name in alias {
                add(loose(name), "Bool", id)?;
            }
        }
    }
    out.table(
        "PROPERTY_NAMES",
        "(&str, PropKind, u16)",
        names
            .iter()
            .map(|(name, (kind, id))| format!("({name:?}, PropKind::{kind}, {id})")),
    );
    Ok(())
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
    let mut values = vec![0u8; CODE_POINTS];
    for row in rows(&text)? {
        row.fill(&mut values, position(&JOINING_TYPES, row.field(0)?)?);
    }
    out.table(
        "JOINING_TYPE",
        "(u32, u32, u8)",
        ranges(&values).filter(|r| r.2 != 0).map(|r| span(&r)),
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

fn spans(values: &[u8]) -> impl Iterator<Item = String> {
    ranges(values).map(|r| span(&r))
}

fn span<T: ToString>(range: &(u32, u32, T)) -> String {
    let (first, last, value) = range;
    format!("({}, {}, {})", hex(*first), hex(*last), value.to_string())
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
