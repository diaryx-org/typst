
/// A language you can hyphenate in.
///
/// Lists for each language also the ISO 639-1 two
/// letter language code and the ISO 15924 four letter
/// script code.
#[derive(Debug, Copy, Clone, Eq, PartialEq, Hash)]
#[non_exhaustive]
pub enum Lang {
    /// Hyphenation for _Afrikaans._ (Code: `af`, Script, `Latn`, Feature: `afrikaans`)
    Afrikaans,
    /// Hyphenation for _Albanian._ (Code: `sq`, Script, `Latn`, Feature: `albanian`)
    Albanian,
    /// Hyphenation for _Assamese._ (Code: `as`, Script, `Beng`, Feature: `assamese`)
    Assamese,
    /// Hyphenation for _Belarusian._ (Code: `be`, Script, `Cyrl`, Feature: `belarusian`)
    Belarusian,
    /// Hyphenation for _Bengali._ (Code: `bn`, Script, `Beng`, Feature: `bengali`)
    Bengali,
    /// Hyphenation for _Bulgarian._ (Code: `bg`, Script, `Cyrl`, Feature: `bulgarian`)
    Bulgarian,
    /// Hyphenation for _Catalan._ (Code: `ca`, Script, `Latn`, Feature: `catalan`)
    Catalan,
    /// Hyphenation for _Croatian._ (Code: `hr`, Script, `Latn`, Feature: `croatian`)
    Croatian,
    /// Hyphenation for _Czech._ (Code: `cs`, Script, `Latn`, Feature: `czech`)
    Czech,
    /// Hyphenation for _Danish._ (Code: `da`, Script, `Latn`, Feature: `danish`)
    Danish,
    /// Hyphenation for _Dutch._ (Code: `nl`, Script, `Latn`, Feature: `dutch`)
    Dutch,
    /// Hyphenation for _English._ (Code: `en`, Script, `Latn`, Feature: `english`)
    English,
    /// Hyphenation for _Estonian._ (Code: `et`, Script, `Latn`, Feature: `estonian`)
    Estonian,
    /// Hyphenation for _Finnish._ (Code: `fi`, Script, `Latn`, Feature: `finnish`)
    Finnish,
    /// Hyphenation for _French._ (Code: `fr`, Script, `Latn`, Feature: `french`)
    French,
    /// Hyphenation for _Galician._ (Code: `gl`, Script, `Latn`, Feature: `galician`)
    Galician,
    /// Hyphenation for _Georgian._ (Code: `ka`, Script, `Geor`, Feature: `georgian`)
    Georgian,
    /// Hyphenation for _German._ (Code: `de`, Script, `Latn`, Feature: `german`)
    German,
    /// Hyphenation for _Greek._ (Code: `el`, Script, `Grek`, Feature: `greek`)
    Greek,
    /// Hyphenation for _Gujarati._ (Code: `gu`, Script, `Gujr`, Feature: `gujarati`)
    Gujarati,
    /// Hyphenation for _Hindi._ (Code: `hi`, Script, `Deva`, Feature: `hindi`)
    Hindi,
    /// Hyphenation for _Hungarian._ (Code: `hu`, Script, `Latn`, Feature: `hungarian`)
    Hungarian,
    /// Hyphenation for _Icelandic._ (Code: `is`, Script, `Latn`, Feature: `icelandic`)
    Icelandic,
    /// Hyphenation for _Italian._ (Code: `it`, Script, `Latn`, Feature: `italian`)
    Italian,
    /// Hyphenation for _Kannada._ (Code: `kn`, Script, `Knda`, Feature: `kannada`)
    Kannada,
    /// Hyphenation for _Kurmanji._ (Code: `ku`, Script, `Latn`, Feature: `kurmanji`)
    Kurmanji,
    /// Hyphenation for _Latin._ (Code: `la`, Script, `Latn`, Feature: `latin`)
    Latin,
    /// Hyphenation for _Lithuanian._ (Code: `lt`, Script, `Latn`, Feature: `lithuanian`)
    Lithuanian,
    /// Hyphenation for _Malayalam._ (Code: `ml`, Script, `Mlym`, Feature: `malayalam`)
    Malayalam,
    /// Hyphenation for _Marathi._ (Code: `mr`, Script, `Deva`, Feature: `marathi`)
    Marathi,
    /// Hyphenation for _Mongolian._ (Code: `mn`, Script, `Cyrl`, Feature: `mongolian`)
    Mongolian,
    /// Hyphenation for _Norwegian._ (Code: `no`, Alias: `nb`, Alias: `nn`, Script, `Latn`, Feature: `norwegian`)
    Norwegian,
    /// Hyphenation for _Oriya._ (Code: `or`, Script, `Orya`, Feature: `oriya`)
    Oriya,
    /// Hyphenation for _Panjabi._ (Code: `pa`, Script, `Guru`, Feature: `panjabi`)
    Panjabi,
    /// Hyphenation for _Polish._ (Code: `pl`, Script, `Latn`, Feature: `polish`)
    Polish,
    /// Hyphenation for _Portuguese._ (Code: `pt`, Script, `Latn`, Feature: `portuguese`)
    Portuguese,
    /// Hyphenation for _Russian._ (Code: `ru`, Script, `Cyrl`, Feature: `russian`)
    Russian,
    /// Hyphenation for _Sanskrit._ (Code: `sa`, Script, `Deva`, Feature: `sanskrit`)
    Sanskrit,
    /// Hyphenation for _Serbian._ (Code: `sr`, Script, `Cyrl`, Feature: `serbian`)
    Serbian,
    /// Hyphenation for _Slovak._ (Code: `sk`, Script, `Latn`, Feature: `slovak`)
    Slovak,
    /// Hyphenation for _Slovenian._ (Code: `sl`, Script, `Latn`, Feature: `slovenian`)
    Slovenian,
    /// Hyphenation for _Spanish._ (Code: `es`, Script, `Latn`, Feature: `spanish`)
    Spanish,
    /// Hyphenation for _Swedish._ (Code: `sv`, Script, `Latn`, Feature: `swedish`)
    Swedish,
    /// Hyphenation for _Tamil._ (Code: `ta`, Script, `Taml`, Feature: `tamil`)
    Tamil,
    /// Hyphenation for _Telugu._ (Code: `te`, Script, `Telu`, Feature: `telugu`)
    Telugu,
    /// Hyphenation for _Turkish._ (Code: `tr`, Script, `Latn`, Feature: `turkish`)
    Turkish,
    /// Hyphenation for _Turkmen._ (Code: `tk`, Script, `Latn`, Feature: `turkmen`)
    Turkmen,
    /// Hyphenation for _Ukrainian._ (Code: `uk`, Script, `Cyrl`, Feature: `ukrainian`)
    Ukrainian,
}

impl Lang {
    /// Select a language using its ISO 639-1 code.
    pub fn from_iso(code: [u8; 2]) -> Option<Self> {
        match &code {
            b"af" => Some(Self::Afrikaans),
            b"sq" => Some(Self::Albanian),
            b"as" => Some(Self::Assamese),
            b"be" => Some(Self::Belarusian),
            b"bn" => Some(Self::Bengali),
            b"bg" => Some(Self::Bulgarian),
            b"ca" => Some(Self::Catalan),
            b"hr" => Some(Self::Croatian),
            b"cs" => Some(Self::Czech),
            b"da" => Some(Self::Danish),
            b"nl" => Some(Self::Dutch),
            b"en" => Some(Self::English),
            b"et" => Some(Self::Estonian),
            b"fi" => Some(Self::Finnish),
            b"fr" => Some(Self::French),
            b"gl" => Some(Self::Galician),
            b"ka" => Some(Self::Georgian),
            b"de" => Some(Self::German),
            b"el" => Some(Self::Greek),
            b"gu" => Some(Self::Gujarati),
            b"hi" => Some(Self::Hindi),
            b"hu" => Some(Self::Hungarian),
            b"is" => Some(Self::Icelandic),
            b"it" => Some(Self::Italian),
            b"kn" => Some(Self::Kannada),
            b"ku" => Some(Self::Kurmanji),
            b"la" => Some(Self::Latin),
            b"lt" => Some(Self::Lithuanian),
            b"ml" => Some(Self::Malayalam),
            b"mr" => Some(Self::Marathi),
            b"mn" => Some(Self::Mongolian),
            b"no" => Some(Self::Norwegian),
            b"nb" => Some(Self::Norwegian),
            b"nn" => Some(Self::Norwegian),
            b"or" => Some(Self::Oriya),
            b"pa" => Some(Self::Panjabi),
            b"pl" => Some(Self::Polish),
            b"pt" => Some(Self::Portuguese),
            b"ru" => Some(Self::Russian),
            b"sa" => Some(Self::Sanskrit),
            b"sr" => Some(Self::Serbian),
            b"sk" => Some(Self::Slovak),
            b"sl" => Some(Self::Slovenian),
            b"es" => Some(Self::Spanish),
            b"sv" => Some(Self::Swedish),
            b"ta" => Some(Self::Tamil),
            b"te" => Some(Self::Telugu),
            b"tr" => Some(Self::Turkish),
            b"tk" => Some(Self::Turkmen),
            b"uk" => Some(Self::Ukrainian),
            _ => None,
        }
    }

    /// The default number of chars to each side between
    /// which breaking is forbidden.
    ///
    /// This follows typographic conventions.
    pub fn bounds(self) -> (usize, usize) {
        match self {
            Self::Afrikaans => (1, 2),
            Self::Albanian => (2, 2),
            Self::Assamese => (2, 2),
            Self::Belarusian => (2, 2),
            Self::Bengali => (2, 2),
            Self::Bulgarian => (2, 2),
            Self::Catalan => (2, 2),
            Self::Croatian => (2, 2),
            Self::Czech => (2, 2),
            Self::Danish => (2, 2),
            Self::Dutch => (2, 2),
            Self::English => (2, 3),
            Self::Estonian => (2, 3),
            Self::Finnish => (2, 2),
            Self::French => (2, 2),
            Self::Galician => (2, 2),
            Self::Georgian => (1, 2),
            Self::German => (2, 2),
            Self::Greek => (1, 1),
            Self::Gujarati => (2, 2),
            Self::Hindi => (2, 2),
            Self::Hungarian => (2, 2),
            Self::Icelandic => (2, 2),
            Self::Italian => (2, 2),
            Self::Kannada => (2, 2),
            Self::Kurmanji => (2, 2),
            Self::Latin => (2, 2),
            Self::Lithuanian => (2, 2),
            Self::Malayalam => (2, 2),
            Self::Marathi => (2, 2),
            Self::Mongolian => (2, 2),
            Self::Norwegian => (2, 2),
            Self::Oriya => (2, 2),
            Self::Panjabi => (2, 2),
            Self::Polish => (2, 2),
            Self::Portuguese => (2, 3),
            Self::Russian => (2, 2),
            Self::Sanskrit => (2, 2),
            Self::Serbian => (2, 2),
            Self::Slovak => (2, 3),
            Self::Slovenian => (2, 2),
            Self::Spanish => (2, 2),
            Self::Swedish => (2, 2),
            Self::Tamil => (2, 2),
            Self::Telugu => (2, 2),
            Self::Turkish => (2, 2),
            Self::Turkmen => (2, 2),
            Self::Ukrainian => (2, 2),
        }
    }

    /// The default character used to join syllables.
    ///
    /// Returns `Some('\u{ad}')` (SOFT HYPHEN) for most languages, but `None`
    /// for Indic scripts where visual hyphenation is not conventional.
    pub fn hyphenation_character(self) -> Option<char> {
        match self {
            Self::Assamese => None,
            Self::Bengali => None,
            Self::Gujarati => None,
            Self::Hindi => None,
            Self::Kannada => None,
            Self::Malayalam => None,
            Self::Marathi => None,
            Self::Oriya => None,
            Self::Panjabi => None,
            Self::Sanskrit => None,
            Self::Tamil => None,
            Self::Telugu => None,
            _ => Some('\u{ad}'),
        }
    }

    /// Every language there are patterns for.
    pub const ALL: [Self; 48] = [
        Self::Afrikaans,
        Self::Albanian,
        Self::Assamese,
        Self::Belarusian,
        Self::Bengali,
        Self::Bulgarian,
        Self::Catalan,
        Self::Croatian,
        Self::Czech,
        Self::Danish,
        Self::Dutch,
        Self::English,
        Self::Estonian,
        Self::Finnish,
        Self::French,
        Self::Galician,
        Self::Georgian,
        Self::German,
        Self::Greek,
        Self::Gujarati,
        Self::Hindi,
        Self::Hungarian,
        Self::Icelandic,
        Self::Italian,
        Self::Kannada,
        Self::Kurmanji,
        Self::Latin,
        Self::Lithuanian,
        Self::Malayalam,
        Self::Marathi,
        Self::Mongolian,
        Self::Norwegian,
        Self::Oriya,
        Self::Panjabi,
        Self::Polish,
        Self::Portuguese,
        Self::Russian,
        Self::Sanskrit,
        Self::Serbian,
        Self::Slovak,
        Self::Slovenian,
        Self::Spanish,
        Self::Swedish,
        Self::Tamil,
        Self::Telugu,
        Self::Turkish,
        Self::Turkmen,
        Self::Ukrainian,
    ];

    /// The language's two-letter code, one code a language.
    pub fn code(self) -> &'static str {
        match self {
            Self::Afrikaans => "af",
            Self::Albanian => "sq",
            Self::Assamese => "as",
            Self::Belarusian => "be",
            Self::Bengali => "bn",
            Self::Bulgarian => "bg",
            Self::Catalan => "ca",
            Self::Croatian => "hr",
            Self::Czech => "cs",
            Self::Danish => "da",
            Self::Dutch => "nl",
            Self::English => "en",
            Self::Estonian => "et",
            Self::Finnish => "fi",
            Self::French => "fr",
            Self::Galician => "gl",
            Self::Georgian => "ka",
            Self::German => "de",
            Self::Greek => "el",
            Self::Gujarati => "gu",
            Self::Hindi => "hi",
            Self::Hungarian => "hu",
            Self::Icelandic => "is",
            Self::Italian => "it",
            Self::Kannada => "kn",
            Self::Kurmanji => "ku",
            Self::Latin => "la",
            Self::Lithuanian => "lt",
            Self::Malayalam => "ml",
            Self::Marathi => "mr",
            Self::Mongolian => "mn",
            Self::Norwegian => "no",
            Self::Oriya => "or",
            Self::Panjabi => "pa",
            Self::Polish => "pl",
            Self::Portuguese => "pt",
            Self::Russian => "ru",
            Self::Sanskrit => "sa",
            Self::Serbian => "sr",
            Self::Slovak => "sk",
            Self::Slovenian => "sl",
            Self::Spanish => "es",
            Self::Swedish => "sv",
            Self::Tamil => "ta",
            Self::Telugu => "te",
            Self::Turkish => "tr",
            Self::Turkmen => "tk",
            Self::Ukrainian => "uk",
        }
    }

    /// The language's patterns, as built into the program: an encoded
    /// automaton, for [`hyphenate`].
    pub fn patterns(self) -> &'static [u8] {
        match self {
            Self::Afrikaans => include_bytes!("../tries/af.bin"),
            Self::Albanian => include_bytes!("../tries/sq.bin"),
            Self::Assamese => include_bytes!("../tries/as.bin"),
            Self::Belarusian => include_bytes!("../tries/be.bin"),
            Self::Bengali => include_bytes!("../tries/bn.bin"),
            Self::Bulgarian => include_bytes!("../tries/bg.bin"),
            Self::Catalan => include_bytes!("../tries/ca.bin"),
            Self::Croatian => include_bytes!("../tries/hr.bin"),
            Self::Czech => include_bytes!("../tries/cs.bin"),
            Self::Danish => include_bytes!("../tries/da.bin"),
            Self::Dutch => include_bytes!("../tries/nl.bin"),
            Self::English => include_bytes!("../tries/en.bin"),
            Self::Estonian => include_bytes!("../tries/et.bin"),
            Self::Finnish => include_bytes!("../tries/fi.bin"),
            Self::French => include_bytes!("../tries/fr.bin"),
            Self::Galician => include_bytes!("../tries/gl.bin"),
            Self::Georgian => include_bytes!("../tries/ka.bin"),
            Self::German => include_bytes!("../tries/de.bin"),
            Self::Greek => include_bytes!("../tries/el.bin"),
            Self::Gujarati => include_bytes!("../tries/gu.bin"),
            Self::Hindi => include_bytes!("../tries/hi.bin"),
            Self::Hungarian => include_bytes!("../tries/hu.bin"),
            Self::Icelandic => include_bytes!("../tries/is.bin"),
            Self::Italian => include_bytes!("../tries/it.bin"),
            Self::Kannada => include_bytes!("../tries/kn.bin"),
            Self::Kurmanji => include_bytes!("../tries/ku.bin"),
            Self::Latin => include_bytes!("../tries/la.bin"),
            Self::Lithuanian => include_bytes!("../tries/lt.bin"),
            Self::Malayalam => include_bytes!("../tries/ml.bin"),
            Self::Marathi => include_bytes!("../tries/mr.bin"),
            Self::Mongolian => include_bytes!("../tries/mn.bin"),
            Self::Norwegian => include_bytes!("../tries/no.bin"),
            Self::Oriya => include_bytes!("../tries/or.bin"),
            Self::Panjabi => include_bytes!("../tries/pa.bin"),
            Self::Polish => include_bytes!("../tries/pl.bin"),
            Self::Portuguese => include_bytes!("../tries/pt.bin"),
            Self::Russian => include_bytes!("../tries/ru.bin"),
            Self::Sanskrit => include_bytes!("../tries/sa.bin"),
            Self::Serbian => include_bytes!("../tries/sr.bin"),
            Self::Slovak => include_bytes!("../tries/sk.bin"),
            Self::Slovenian => include_bytes!("../tries/sl.bin"),
            Self::Spanish => include_bytes!("../tries/es.bin"),
            Self::Swedish => include_bytes!("../tries/sv.bin"),
            Self::Tamil => include_bytes!("../tries/ta.bin"),
            Self::Telugu => include_bytes!("../tries/te.bin"),
            Self::Turkish => include_bytes!("../tries/tr.bin"),
            Self::Turkmen => include_bytes!("../tries/tk.bin"),
            Self::Ukrainian => include_bytes!("../tries/uk.bin"),
        }
    }
}
