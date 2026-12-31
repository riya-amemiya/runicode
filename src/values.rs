use crate::{BinaryProperty, Script};

#[derive(Clone, Copy, PartialEq, Eq, Debug, Hash)]
#[non_exhaustive]
pub enum Property {
    Any,
    GeneralCategory(GeneralCategory),
    CategoryGroup(CategoryGroup),
    CasedLetter,
    Script(Script),
    ScriptExtensions(Script),
    BidiClass(BidiClass),
    Binary(BinaryProperty),
    GraphemeBreak(GraphemeBreak),
    SentenceBreak(SentenceBreak),
    WordBreak(WordBreak),
    Age(Age),
    Alphanumeric,
    Space,
    Word,
    UniversalCharacterName,
    PosixGraph,
    PosixPrint,
    PosixPunct,
    PosixXdigit,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug, Hash)]
pub enum GeneralCategory {
    Control,
    Format,
    Unassigned,
    PrivateUse,
    Surrogate,
    LowercaseLetter,
    ModifierLetter,
    OtherLetter,
    TitlecaseLetter,
    UppercaseLetter,
    SpacingMark,
    EnclosingMark,
    NonspacingMark,
    DecimalNumber,
    LetterNumber,
    OtherNumber,
    ConnectorPunctuation,
    DashPunctuation,
    ClosePunctuation,
    FinalPunctuation,
    InitialPunctuation,
    OtherPunctuation,
    OpenPunctuation,
    CurrencySymbol,
    ModifierSymbol,
    MathSymbol,
    OtherSymbol,
    LineSeparator,
    ParagraphSeparator,
    SpaceSeparator,
}

impl GeneralCategory {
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

#[derive(Clone, Copy, PartialEq, Eq, Debug, Hash)]
pub enum CategoryGroup {
    Other,
    Letter,
    Mark,
    Number,
    Punctuation,
    Symbol,
    Separator,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug, Hash)]
#[non_exhaustive]
pub enum GraphemeBreak {
    Cr,
    Lf,
    Control,
    Extend,
    Prepend,
    SpacingMark,
    L,
    V,
    T,
    Lv,
    Lvt,
    RegionalIndicator,
    Other,
    Zwj,
    ExtendedPictographic,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug, Hash)]
#[non_exhaustive]
pub enum SentenceBreak {
    Cr,
    Lf,
    Extend,
    Sep,
    Format,
    Sp,
    Lower,
    Upper,
    OLetter,
    Numeric,
    ATerm,
    SContinue,
    STerm,
    Close,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug, Hash)]
#[non_exhaustive]
pub enum WordBreak {
    Cr,
    Lf,
    Newline,
    Extend,
    Zwj,
    RegionalIndicator,
    Format,
    Katakana,
    HebrewLetter,
    ALetter,
    SingleQuote,
    DoubleQuote,
    MidNumLet,
    MidLetter,
    MidNum,
    Numeric,
    ExtendNumLet,
    WSegSpace,
}

#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Debug, Hash)]
pub struct Age {
    pub major: u8,
    pub minor: u8,
}

pub(crate) const fn age(major: u8, minor: u8) -> Age {
    Age { major, minor }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug, Hash)]
#[non_exhaustive]
pub enum BidiClass {
    ArabicLetter,
    ArabicNumber,
    ParagraphSeparator,
    BoundaryNeutral,
    CommonSeparator,
    EuropeanNumber,
    EuropeanSeparator,
    EuropeanTerminator,
    FirstStrongIsolate,
    LeftToRight,
    LeftToRightEmbedding,
    LeftToRightIsolate,
    LeftToRightOverride,
    NonspacingMark,
    OtherNeutral,
    PopDirectionalFormat,
    PopDirectionalIsolate,
    RightToLeft,
    RightToLeftEmbedding,
    RightToLeftIsolate,
    RightToLeftOverride,
    SegmentSeparator,
    WhiteSpace,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug, Hash)]
#[non_exhaustive]
pub enum JoiningType {
    NonJoining,
    JoinCausing,
    DualJoining,
    LeftJoining,
    RightJoining,
    Transparent,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug, Hash)]
pub enum Idna {
    Valid,
    Ignored,
    Disallowed,
    Deviation,
    Mapped(&'static [u32]),
}
