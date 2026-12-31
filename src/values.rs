use crate::{BinaryProperty, Script};

/// A property that a code point has or does not have.
/// [`property_ranges`](crate::property_ranges) returns the code points that have
/// it.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Hash)]
#[non_exhaustive]
pub enum Property {
    /// Every code point.
    Any,
    /// A general category.
    GeneralCategory(GeneralCategory),
    /// A group of general categories.
    CategoryGroup(CategoryGroup),
    /// The value `LC` of `General_Category`: a lowercase, uppercase, or titlecase
    /// letter.
    CasedLetter,
    /// A value of the property `Script`.
    Script(Script),
    /// A script that uses the code point: [`script`](crate::script) returns it, or
    /// [`script_extensions`](crate::script_extensions) holds it.
    ScriptExtensions(Script),
    /// A value of the property `Bidi_Class`.
    BidiClass(BidiClass),
    /// A binary property.
    Binary(BinaryProperty),
    /// A value of the property `Grapheme_Cluster_Break`, or `Extended_Pictographic`.
    GraphemeBreak(GraphemeBreak),
    /// A value of the property `Sentence_Break`.
    SentenceBreak(SentenceBreak),
    /// A value of the property `Word_Break`.
    WordBreak(WordBreak),
    /// A version of Unicode. The property belongs to the code points that this version
    /// or an earlier one assigned.
    Age(Age),
    /// A letter or a number, `Xan` of PCRE2.
    Alphanumeric,
    /// A separator, or horizontal or vertical white space, `Xsp` and `Xps` of PCRE2.
    Space,
    /// A letter, a number, a nonspacing mark, or a connector punctuation, `Xwd` of
    /// PCRE2.
    Word,
    /// A character that a universal character name of C++ can stand for, `Xuc` of
    /// PCRE2.
    UniversalCharacterName,
    /// `[:graph:]` of PCRE2 with Unicode properties.
    PosixGraph,
    /// `[:print:]` of PCRE2 with Unicode properties.
    PosixPrint,
    /// `[:punct:]` of PCRE2 with Unicode properties.
    PosixPunct,
    /// `[:xdigit:]` of PCRE2 with Unicode properties: the hexadecimal digits of ASCII
    /// and their fullwidth forms.
    PosixXdigit,
}

/// A value of the property `General_Category`.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Hash)]
pub enum GeneralCategory {
    /// `Cc`, a control code.
    Control,
    /// `Cf`, a format control character.
    Format,
    /// `Cn`, an unassigned code point or a noncharacter.
    Unassigned,
    /// `Co`, a private-use character.
    PrivateUse,
    /// `Cs`, a surrogate code point.
    Surrogate,
    /// `Ll`, a lowercase letter.
    LowercaseLetter,
    /// `Lm`, a modifier letter.
    ModifierLetter,
    /// `Lo`, any other letter, such as a syllable or an ideograph.
    OtherLetter,
    /// `Lt`, a digraph whose first part is uppercase.
    TitlecaseLetter,
    /// `Lu`, an uppercase letter.
    UppercaseLetter,
    /// `Mc`, a spacing combining mark.
    SpacingMark,
    /// `Me`, an enclosing combining mark.
    EnclosingMark,
    /// `Mn`, a nonspacing combining mark.
    NonspacingMark,
    /// `Nd`, a decimal digit.
    DecimalNumber,
    /// `Nl`, a number that looks like a letter.
    LetterNumber,
    /// `No`, any other number.
    OtherNumber,
    /// `Pc`, a connecting punctuation mark.
    ConnectorPunctuation,
    /// `Pd`, a dash or a hyphen.
    DashPunctuation,
    /// `Pe`, the closing mark of a pair.
    ClosePunctuation,
    /// `Pf`, a final quotation mark.
    FinalPunctuation,
    /// `Pi`, an initial quotation mark.
    InitialPunctuation,
    /// `Po`, any other punctuation mark.
    OtherPunctuation,
    /// `Ps`, the opening mark of a pair.
    OpenPunctuation,
    /// `Sc`, a currency sign.
    CurrencySymbol,
    /// `Sk`, a modifier symbol that is no letter.
    ModifierSymbol,
    /// `Sm`, a mathematical symbol.
    MathSymbol,
    /// `So`, any other symbol.
    OtherSymbol,
    /// `Zl`, `U+2028`.
    LineSeparator,
    /// `Zp`, `U+2029`.
    ParagraphSeparator,
    /// `Zs`, a space character.
    SpaceSeparator,
}

impl GeneralCategory {
    /// Returns the group that the category belongs to.
    #[must_use]
    pub const fn group(self) -> CategoryGroup {
        match self {
            Self::Control
            | Self::Format
            | Self::Unassigned
            | Self::PrivateUse
            | Self::Surrogate => CategoryGroup::Other,
            Self::LowercaseLetter
            | Self::ModifierLetter
            | Self::OtherLetter
            | Self::TitlecaseLetter
            | Self::UppercaseLetter => CategoryGroup::Letter,
            Self::SpacingMark | Self::EnclosingMark | Self::NonspacingMark => CategoryGroup::Mark,
            Self::DecimalNumber | Self::LetterNumber | Self::OtherNumber => CategoryGroup::Number,
            Self::ConnectorPunctuation
            | Self::DashPunctuation
            | Self::ClosePunctuation
            | Self::FinalPunctuation
            | Self::InitialPunctuation
            | Self::OtherPunctuation
            | Self::OpenPunctuation => CategoryGroup::Punctuation,
            Self::CurrencySymbol | Self::ModifierSymbol | Self::MathSymbol | Self::OtherSymbol => {
                CategoryGroup::Symbol
            }
            Self::LineSeparator | Self::ParagraphSeparator | Self::SpaceSeparator => {
                CategoryGroup::Separator
            }
        }
    }
}

/// A group of the general categories whose codes start with the same letter.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Hash)]
pub enum CategoryGroup {
    /// `C`, control codes, format characters, surrogates, private-use characters,
    /// and unassigned code points.
    Other,
    /// `L`, letters.
    Letter,
    /// `M`, combining marks.
    Mark,
    /// `N`, numbers.
    Number,
    /// `P`, punctuation marks.
    Punctuation,
    /// `S`, symbols.
    Symbol,
    /// `Z`, separators of words, lines, and paragraphs.
    Separator,
}

/// A value of the property `Grapheme_Cluster_Break` of
/// [UAX #29](https://www.unicode.org/reports/tr29/), or `Extended_Pictographic`.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Hash)]
#[non_exhaustive]
pub enum GraphemeBreak {
    /// `CR`, `U+000D`.
    Cr,
    /// `LF`, `U+000A`.
    Lf,
    /// `Control`.
    Control,
    /// `Extend`.
    Extend,
    /// `Prepend`.
    Prepend,
    /// `SpacingMark`.
    SpacingMark,
    /// `L`, a leading consonant of Hangul.
    L,
    /// `V`, a vowel of Hangul.
    V,
    /// `T`, a trailing consonant of Hangul.
    T,
    /// `LV`, a Hangul syllable without a trailing consonant.
    Lv,
    /// `LVT`, a Hangul syllable with a trailing consonant.
    Lvt,
    /// `Regional_Indicator`, half of a flag.
    RegionalIndicator,
    /// `Other`, without the code points with `Extended_Pictographic`.
    Other,
    /// `ZWJ`, `U+200D`.
    Zwj,
    /// `Extended_Pictographic`, a property of its own in Unicode.
    ExtendedPictographic,
}

/// A value of the property `Sentence_Break` of
/// [UAX #29](https://www.unicode.org/reports/tr29/). A code point whose value is
/// `Other` has none of these.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Hash)]
#[non_exhaustive]
pub enum SentenceBreak {
    /// `CR`, `U+000D`.
    Cr,
    /// `LF`, `U+000A`.
    Lf,
    /// `Extend`.
    Extend,
    /// `Sep`, a separator of lines or paragraphs.
    Sep,
    /// `Format`.
    Format,
    /// `Sp`, white space.
    Sp,
    /// `Lower`.
    Lower,
    /// `Upper`.
    Upper,
    /// `OLetter`, a letter that is neither `Lower` nor `Upper`.
    OLetter,
    /// `Numeric`.
    Numeric,
    /// `ATerm`, a full stop.
    ATerm,
    /// `SContinue`, a mark after which a sentence goes on.
    SContinue,
    /// `STerm`, a mark that ends a sentence.
    STerm,
    /// `Close`, a quotation mark or a bracket.
    Close,
}

/// A value of the property `Word_Break` of
/// [UAX #29](https://www.unicode.org/reports/tr29/). A code point whose value is
/// `Other` has none of these.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Hash)]
#[non_exhaustive]
pub enum WordBreak {
    /// `CR`, `U+000D`.
    Cr,
    /// `LF`, `U+000A`.
    Lf,
    /// `Newline`.
    Newline,
    /// `Extend`.
    Extend,
    /// `ZWJ`, `U+200D`.
    Zwj,
    /// `Regional_Indicator`, half of a flag.
    RegionalIndicator,
    /// `Format`.
    Format,
    /// `Katakana`.
    Katakana,
    /// `Hebrew_Letter`.
    HebrewLetter,
    /// `ALetter`.
    ALetter,
    /// `Single_Quote`, `U+0027`.
    SingleQuote,
    /// `Double_Quote`, `U+0022`.
    DoubleQuote,
    /// `MidNumLet`, a mark that can stand inside a word or a number.
    MidNumLet,
    /// `MidLetter`, a mark that can stand inside a word.
    MidLetter,
    /// `MidNum`, a mark that can stand inside a number.
    MidNum,
    /// `Numeric`.
    Numeric,
    /// `ExtendNumLet`, a connector such as `_`.
    ExtendNumLet,
    /// `WSegSpace`, a space character.
    WSegSpace,
}

/// A version of Unicode, as the property `Age` gives it. An earlier version is less
/// than a later one.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Debug, Hash)]
pub struct Age {
    /// The number before the dot.
    pub major: u8,
    /// The number after the dot.
    pub minor: u8,
}

pub(crate) const fn age(major: u8, minor: u8) -> Age {
    Age { major, minor }
}

/// A value of the property `Bidi_Class` of
/// [UAX #9](https://www.unicode.org/reports/tr9/).
#[derive(Clone, Copy, PartialEq, Eq, Debug, Hash)]
#[non_exhaustive]
pub enum BidiClass {
    /// `AL`.
    ArabicLetter,
    /// `AN`.
    ArabicNumber,
    /// `B`.
    ParagraphSeparator,
    /// `BN`.
    BoundaryNeutral,
    /// `CS`.
    CommonSeparator,
    /// `EN`.
    EuropeanNumber,
    /// `ES`.
    EuropeanSeparator,
    /// `ET`.
    EuropeanTerminator,
    /// `FSI`.
    FirstStrongIsolate,
    /// `L`.
    LeftToRight,
    /// `LRE`.
    LeftToRightEmbedding,
    /// `LRI`.
    LeftToRightIsolate,
    /// `LRO`.
    LeftToRightOverride,
    /// `NSM`.
    NonspacingMark,
    /// `ON`.
    OtherNeutral,
    /// `PDF`.
    PopDirectionalFormat,
    /// `PDI`.
    PopDirectionalIsolate,
    /// `R`.
    RightToLeft,
    /// `RLE`.
    RightToLeftEmbedding,
    /// `RLI`.
    RightToLeftIsolate,
    /// `RLO`.
    RightToLeftOverride,
    /// `S`.
    SegmentSeparator,
    /// `WS`.
    WhiteSpace,
}

/// A value of the property `Joining_Type`, which tells how a letter of a cursive
/// script joins its neighbors.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Hash)]
#[non_exhaustive]
pub enum JoiningType {
    /// `U`, joins no neighbor.
    NonJoining,
    /// `C`, makes both neighbors join and does not change its own form.
    JoinCausing,
    /// `D`, joins on both sides.
    DualJoining,
    /// `L`, joins on the left side.
    LeftJoining,
    /// `R`, joins on the right side.
    RightJoining,
    /// `T`, has no effect on how the letters around it join.
    Transparent,
}

/// The status of a code point in the mapping table of
/// [UTS #46](https://www.unicode.org/reports/tr46/).
#[derive(Clone, Copy, PartialEq, Eq, Debug, Hash)]
pub enum Idna {
    /// The code point stays as it is.
    Valid,
    /// The code point is removed.
    Ignored,
    /// The code point is not allowed in a domain name.
    Disallowed,
    /// The code point stays as it is in nontransitional processing. For transitional
    /// processing the table has a mapping, which this crate leaves out.
    Deviation,
    /// The code point is replaced with these code points.
    Mapped(&'static [u32]),
}
