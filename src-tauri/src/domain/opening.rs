//! Chess.com opening of a game, stored as a number. Hand-written (not sqlite-forge generated), same API as `SyncStatus`.
//!
//! The Chess.com name (the slug after `openings/` in the `eco` url, without the moves) maps to a member:
//!
//! ```ignore
//! Opening::from_slug("Vienna-Game");   // Some(Opening::ViennaGame)
//! Opening::ViennaGame.slug();          // "Vienna-Game"
//! Opening::ViennaGame.value();         // stored number
//! Opening::from_value(0);              // Some(Opening::Undefined)
//! ```
//!
//! In JSON (Tauri commands) and in SQLite it travels as the number. `Undefined` (0) is used when the slug is unknown.
//! TypeScript twin: `src/types/opening.ts`.
use serde::{Deserialize, Deserializer, Serialize, Serializer};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(i64)]
pub enum Opening {
    Undefined = 0,
    AlekhinesDefense = 1,
    AlekhinesDefenseMaroczyVariation = 2,
    AlekhinesDefenseScandinavianVariation = 3,
    AlekhinesDefenseTwoPawnsAttack = 4,
    AnderssenOpening = 5,
    BirdsOpening = 6,
    BirdsOpeningDutchVariation = 7,
    BirdsOpeningFromsGambit = 8,
    BishopsOpening = 9,
    CaroKannDefense = 10,
    CaroKannDefenseAdvanceVariation = 11,
    CaroKannDefenseBreyerVariation = 12,
    CaroKannDefenseClassicalVariation = 13,
    CaroKannDefenseExchangeVariation = 14,
    CaroKannDefenseFantasyVariation = 15,
    CaroKannDefenseGoldmanVariation = 16,
    CaroKannDefenseMainLine = 17,
    CaroKannDefenseModernVariation = 107,
    CaroKannDefenseTartakowerVariation = 18,
    CaroKannDefenseTwoKnightsAttack = 19,
    CenterGame = 20,
    CenterGameAcceptedNormalVariation = 116,
    ClosedSicilianDefenseTraditionalLine = 108,
    ColleSystem = 21,
    EnglishDefense = 22,
    EnglishOpening = 23,
    EnglishOpeningCaroKannDefensiveSystem = 24,
    EnglishOpeningSymmetricalVariation = 25,
    EnglundGambit = 26,
    EnglundGambitMosquitoGambit = 27,
    FourKnightsGame = 28,
    FourKnightsGameItalianVariation = 29,
    FourKnightsGameScotchVariation = 30,
    FourKnightsGameSpanishVariation = 31,
    FrenchDefenseClassicalBurnVariation = 32,
    FrenchDefenseNormalVariation = 33,
    FrenchDefenseQueensKnightVariation = 34,
    GrobOpeningGrobGambitWith2Bg2 = 35,
    IndianGame = 36,
    IndianGameEastIndianLondonSystem = 37,
    IndianGameKnightsVariationEastIndianDefense = 38,
    ItalianGame = 39,
    KingsFianchettoOpening = 40,
    KingsGambitAcceptedParisGambit = 41,
    KingsGambitAcceptedSchalloppDefense = 42,
    KingsGambitDeclinedQueensKnightDefense = 43,
    KingsIndianAttack = 44,
    KingsIndianAttackSicilianVariation = 45,
    KingsPawnOpening = 46,
    KingsPawnOpeningKingsKnightGunderamDefense = 110,
    KingsPawnOpeningKingsKnightKonstantinopolskyVariation = 47,
    KingsPawnOpeningKingsKnightVariation = 48,
    KingsPawnOpeningLeonardisVariation = 49,
    KingsPawnOpeningTortoiseOpening = 115,
    MiesesOpening = 50,
    ModernDefenseWith1D4 = 51,
    ModernDefenseWith1E4 = 52,
    NimzowitschDefense = 53,
    NimzowitschDefenseDeclined = 54,
    NimzowitschDefenseKennedyLinksspringerVariation = 55,
    NimzowitschDefenseKennedyVariation = 56,
    NimzowitschDefenseScandinavianBogoljubovVariation = 57,
    OldBenoniDefense = 58,
    PetrovsDefense = 59,
    PetrovsDefenseClassicalPaulsenAttack = 60,
    PetrovsDefenseThreeKnightsGame = 61,
    PhilidorDefense = 62,
    PircDefense = 63,
    PircDefenseMainLineKholmovSystem = 64,
    PircDefenseMaroczyDefense = 65,
    PircDefenseModernDefenseGellerSystem = 66,
    QueensGambitAccepted = 67,
    QueensGambitDeclinedChigorinExchangeVariation = 114,
    QueensGambitDeclinedChigorinMainLine = 68,
    QueensPawnOpening = 69,
    QueensPawnOpeningAcceleratedLondonSystem = 70,
    QueensPawnOpeningBlackmarDiemerLembergerEndgameVariation = 71,
    QueensPawnOpeningBlackmarGambit = 72,
    QueensPawnOpeningChigorinVariation = 73,
    QueensPawnOpeningEnglishRatDefense = 74,
    QueensPawnOpeningHorwitzDefense = 75,
    QueensPawnOpeningKrauseVariation = 76,
    QueensPawnOpeningMikenasDefense = 77,
    QueensPawnOpeningSymmetricalVariation = 78,
    QueensPawnOpeningTartakowerVariation = 79,
    QueensPawnOpeningZukertortVariation = 80,
    RetiOpening = 81,
    RetiOpeningKingsideFianchettoVariation = 82,
    RichterVeresovAttack = 83,
    RuyLopezOpeningBerlinDefense = 84,
    SaragossaOpening = 85,
    ScandinavianDefense = 86,
    ScandinavianDefenseClosed = 87,
    ScandinavianDefenseMiesesKotrcVariation = 88,
    ScandinavianDefenseModernVariation = 89,
    ScotchGame = 90,
    SicilianDefense = 91,
    SicilianDefenseBowdlerAttack = 92,
    SicilianDefenseCowboyAttack = 112,
    SicilianDefenseOpenAcceleratedDragonModernVariation = 109,
    SicilianDefenseSmithMorraGambit = 93,
    SlavDefense = 111,
    SlavDefenseModernBishopsGame = 94,
    SlavDefenseModernLine = 113,
    ThreeKnightsOpening = 95,
    VanGeetOpening = 96,
    VanGeetOpeningReversedNimzowitschNapoleonAttack = 97,
    VanTKruijsOpening = 98,
    ViennaGame = 99,
    ViennaGameAnderssenDefense = 100,
    ViennaGameFalkbeerMiesesPaulsenVariationPollockGambit = 101,
    ViennaGameFalkbeerMiesesVariation = 102,
    ViennaGameFalkbeerVariation = 103,
    ViennaGameFalkbeerViennaGambit = 104,
    ViennaGameMaxLangeDefense = 105,
    ViennaGameMaxLangePaulsenVariation = 106,
}

impl Opening {
    /// Every member, in declaration order.
    pub const ALL: [Opening; 117] = [
        Opening::Undefined,
        Opening::AlekhinesDefense,
        Opening::AlekhinesDefenseMaroczyVariation,
        Opening::AlekhinesDefenseScandinavianVariation,
        Opening::AlekhinesDefenseTwoPawnsAttack,
        Opening::AnderssenOpening,
        Opening::BirdsOpening,
        Opening::BirdsOpeningDutchVariation,
        Opening::BirdsOpeningFromsGambit,
        Opening::BishopsOpening,
        Opening::CaroKannDefense,
        Opening::CaroKannDefenseAdvanceVariation,
        Opening::CaroKannDefenseBreyerVariation,
        Opening::CaroKannDefenseClassicalVariation,
        Opening::CaroKannDefenseExchangeVariation,
        Opening::CaroKannDefenseFantasyVariation,
        Opening::CaroKannDefenseGoldmanVariation,
        Opening::CaroKannDefenseMainLine,
        Opening::CaroKannDefenseModernVariation,
        Opening::CaroKannDefenseTartakowerVariation,
        Opening::CaroKannDefenseTwoKnightsAttack,
        Opening::CenterGame,
        Opening::CenterGameAcceptedNormalVariation,
        Opening::ClosedSicilianDefenseTraditionalLine,
        Opening::ColleSystem,
        Opening::EnglishDefense,
        Opening::EnglishOpening,
        Opening::EnglishOpeningCaroKannDefensiveSystem,
        Opening::EnglishOpeningSymmetricalVariation,
        Opening::EnglundGambit,
        Opening::EnglundGambitMosquitoGambit,
        Opening::FourKnightsGame,
        Opening::FourKnightsGameItalianVariation,
        Opening::FourKnightsGameScotchVariation,
        Opening::FourKnightsGameSpanishVariation,
        Opening::FrenchDefenseClassicalBurnVariation,
        Opening::FrenchDefenseNormalVariation,
        Opening::FrenchDefenseQueensKnightVariation,
        Opening::GrobOpeningGrobGambitWith2Bg2,
        Opening::IndianGame,
        Opening::IndianGameEastIndianLondonSystem,
        Opening::IndianGameKnightsVariationEastIndianDefense,
        Opening::ItalianGame,
        Opening::KingsFianchettoOpening,
        Opening::KingsGambitAcceptedParisGambit,
        Opening::KingsGambitAcceptedSchalloppDefense,
        Opening::KingsGambitDeclinedQueensKnightDefense,
        Opening::KingsIndianAttack,
        Opening::KingsIndianAttackSicilianVariation,
        Opening::KingsPawnOpening,
        Opening::KingsPawnOpeningKingsKnightGunderamDefense,
        Opening::KingsPawnOpeningKingsKnightKonstantinopolskyVariation,
        Opening::KingsPawnOpeningKingsKnightVariation,
        Opening::KingsPawnOpeningLeonardisVariation,
        Opening::KingsPawnOpeningTortoiseOpening,
        Opening::MiesesOpening,
        Opening::ModernDefenseWith1D4,
        Opening::ModernDefenseWith1E4,
        Opening::NimzowitschDefense,
        Opening::NimzowitschDefenseDeclined,
        Opening::NimzowitschDefenseKennedyLinksspringerVariation,
        Opening::NimzowitschDefenseKennedyVariation,
        Opening::NimzowitschDefenseScandinavianBogoljubovVariation,
        Opening::OldBenoniDefense,
        Opening::PetrovsDefense,
        Opening::PetrovsDefenseClassicalPaulsenAttack,
        Opening::PetrovsDefenseThreeKnightsGame,
        Opening::PhilidorDefense,
        Opening::PircDefense,
        Opening::PircDefenseMainLineKholmovSystem,
        Opening::PircDefenseMaroczyDefense,
        Opening::PircDefenseModernDefenseGellerSystem,
        Opening::QueensGambitAccepted,
        Opening::QueensGambitDeclinedChigorinExchangeVariation,
        Opening::QueensGambitDeclinedChigorinMainLine,
        Opening::QueensPawnOpening,
        Opening::QueensPawnOpeningAcceleratedLondonSystem,
        Opening::QueensPawnOpeningBlackmarDiemerLembergerEndgameVariation,
        Opening::QueensPawnOpeningBlackmarGambit,
        Opening::QueensPawnOpeningChigorinVariation,
        Opening::QueensPawnOpeningEnglishRatDefense,
        Opening::QueensPawnOpeningHorwitzDefense,
        Opening::QueensPawnOpeningKrauseVariation,
        Opening::QueensPawnOpeningMikenasDefense,
        Opening::QueensPawnOpeningSymmetricalVariation,
        Opening::QueensPawnOpeningTartakowerVariation,
        Opening::QueensPawnOpeningZukertortVariation,
        Opening::RetiOpening,
        Opening::RetiOpeningKingsideFianchettoVariation,
        Opening::RichterVeresovAttack,
        Opening::RuyLopezOpeningBerlinDefense,
        Opening::SaragossaOpening,
        Opening::ScandinavianDefense,
        Opening::ScandinavianDefenseClosed,
        Opening::ScandinavianDefenseMiesesKotrcVariation,
        Opening::ScandinavianDefenseModernVariation,
        Opening::ScotchGame,
        Opening::SicilianDefense,
        Opening::SicilianDefenseBowdlerAttack,
        Opening::SicilianDefenseCowboyAttack,
        Opening::SicilianDefenseOpenAcceleratedDragonModernVariation,
        Opening::SicilianDefenseSmithMorraGambit,
        Opening::SlavDefense,
        Opening::SlavDefenseModernBishopsGame,
        Opening::SlavDefenseModernLine,
        Opening::ThreeKnightsOpening,
        Opening::VanGeetOpening,
        Opening::VanGeetOpeningReversedNimzowitschNapoleonAttack,
        Opening::VanTKruijsOpening,
        Opening::ViennaGame,
        Opening::ViennaGameAnderssenDefense,
        Opening::ViennaGameFalkbeerMiesesPaulsenVariationPollockGambit,
        Opening::ViennaGameFalkbeerMiesesVariation,
        Opening::ViennaGameFalkbeerVariation,
        Opening::ViennaGameFalkbeerViennaGambit,
        Opening::ViennaGameMaxLangeDefense,
        Opening::ViennaGameMaxLangePaulsenVariation,
    ];
}

impl Opening {
    /// value -> key. `None` if `value` is not a member.
    pub fn from_value(value: i64) -> Option<Self> {
        Self::ALL
            .iter()
            .copied()
            .find(|member| member.value() == value)
    }

    /// key -> value.
    pub fn value(self) -> i64 {
        self as i64
    }

    /// key -> its name as text.
    pub fn name(self) -> &'static str {
        match self {
            Opening::Undefined => "Undefined",
            Opening::AlekhinesDefense => "AlekhinesDefense",
            Opening::AlekhinesDefenseMaroczyVariation => "AlekhinesDefenseMaroczyVariation",
            Opening::AlekhinesDefenseScandinavianVariation => {
                "AlekhinesDefenseScandinavianVariation"
            }
            Opening::AlekhinesDefenseTwoPawnsAttack => "AlekhinesDefenseTwoPawnsAttack",
            Opening::AnderssenOpening => "AnderssenOpening",
            Opening::BirdsOpening => "BirdsOpening",
            Opening::BirdsOpeningDutchVariation => "BirdsOpeningDutchVariation",
            Opening::BirdsOpeningFromsGambit => "BirdsOpeningFromsGambit",
            Opening::BishopsOpening => "BishopsOpening",
            Opening::CaroKannDefense => "CaroKannDefense",
            Opening::CaroKannDefenseAdvanceVariation => "CaroKannDefenseAdvanceVariation",
            Opening::CaroKannDefenseBreyerVariation => "CaroKannDefenseBreyerVariation",
            Opening::CaroKannDefenseClassicalVariation => "CaroKannDefenseClassicalVariation",
            Opening::CaroKannDefenseExchangeVariation => "CaroKannDefenseExchangeVariation",
            Opening::CaroKannDefenseFantasyVariation => "CaroKannDefenseFantasyVariation",
            Opening::CaroKannDefenseGoldmanVariation => "CaroKannDefenseGoldmanVariation",
            Opening::CaroKannDefenseMainLine => "CaroKannDefenseMainLine",
            Opening::CaroKannDefenseModernVariation => "CaroKannDefenseModernVariation",
            Opening::CaroKannDefenseTartakowerVariation => "CaroKannDefenseTartakowerVariation",
            Opening::CaroKannDefenseTwoKnightsAttack => "CaroKannDefenseTwoKnightsAttack",
            Opening::CenterGame => "CenterGame",
            Opening::CenterGameAcceptedNormalVariation => "CenterGameAcceptedNormalVariation",
            Opening::ClosedSicilianDefenseTraditionalLine => "ClosedSicilianDefenseTraditionalLine",
            Opening::ColleSystem => "ColleSystem",
            Opening::EnglishDefense => "EnglishDefense",
            Opening::EnglishOpening => "EnglishOpening",
            Opening::EnglishOpeningCaroKannDefensiveSystem => {
                "EnglishOpeningCaroKannDefensiveSystem"
            }
            Opening::EnglishOpeningSymmetricalVariation => "EnglishOpeningSymmetricalVariation",
            Opening::EnglundGambit => "EnglundGambit",
            Opening::EnglundGambitMosquitoGambit => "EnglundGambitMosquitoGambit",
            Opening::FourKnightsGame => "FourKnightsGame",
            Opening::FourKnightsGameItalianVariation => "FourKnightsGameItalianVariation",
            Opening::FourKnightsGameScotchVariation => "FourKnightsGameScotchVariation",
            Opening::FourKnightsGameSpanishVariation => "FourKnightsGameSpanishVariation",
            Opening::FrenchDefenseClassicalBurnVariation => "FrenchDefenseClassicalBurnVariation",
            Opening::FrenchDefenseNormalVariation => "FrenchDefenseNormalVariation",
            Opening::FrenchDefenseQueensKnightVariation => "FrenchDefenseQueensKnightVariation",
            Opening::GrobOpeningGrobGambitWith2Bg2 => "GrobOpeningGrobGambitWith2Bg2",
            Opening::IndianGame => "IndianGame",
            Opening::IndianGameEastIndianLondonSystem => "IndianGameEastIndianLondonSystem",
            Opening::IndianGameKnightsVariationEastIndianDefense => {
                "IndianGameKnightsVariationEastIndianDefense"
            }
            Opening::ItalianGame => "ItalianGame",
            Opening::KingsFianchettoOpening => "KingsFianchettoOpening",
            Opening::KingsGambitAcceptedParisGambit => "KingsGambitAcceptedParisGambit",
            Opening::KingsGambitAcceptedSchalloppDefense => "KingsGambitAcceptedSchalloppDefense",
            Opening::KingsGambitDeclinedQueensKnightDefense => {
                "KingsGambitDeclinedQueensKnightDefense"
            }
            Opening::KingsIndianAttack => "KingsIndianAttack",
            Opening::KingsIndianAttackSicilianVariation => "KingsIndianAttackSicilianVariation",
            Opening::KingsPawnOpening => "KingsPawnOpening",
            Opening::KingsPawnOpeningKingsKnightGunderamDefense => {
                "KingsPawnOpeningKingsKnightGunderamDefense"
            }
            Opening::KingsPawnOpeningKingsKnightKonstantinopolskyVariation => {
                "KingsPawnOpeningKingsKnightKonstantinopolskyVariation"
            }
            Opening::KingsPawnOpeningKingsKnightVariation => "KingsPawnOpeningKingsKnightVariation",
            Opening::KingsPawnOpeningLeonardisVariation => "KingsPawnOpeningLeonardisVariation",
            Opening::KingsPawnOpeningTortoiseOpening => "KingsPawnOpeningTortoiseOpening",
            Opening::MiesesOpening => "MiesesOpening",
            Opening::ModernDefenseWith1D4 => "ModernDefenseWith1D4",
            Opening::ModernDefenseWith1E4 => "ModernDefenseWith1E4",
            Opening::NimzowitschDefense => "NimzowitschDefense",
            Opening::NimzowitschDefenseDeclined => "NimzowitschDefenseDeclined",
            Opening::NimzowitschDefenseKennedyLinksspringerVariation => {
                "NimzowitschDefenseKennedyLinksspringerVariation"
            }
            Opening::NimzowitschDefenseKennedyVariation => "NimzowitschDefenseKennedyVariation",
            Opening::NimzowitschDefenseScandinavianBogoljubovVariation => {
                "NimzowitschDefenseScandinavianBogoljubovVariation"
            }
            Opening::OldBenoniDefense => "OldBenoniDefense",
            Opening::PetrovsDefense => "PetrovsDefense",
            Opening::PetrovsDefenseClassicalPaulsenAttack => "PetrovsDefenseClassicalPaulsenAttack",
            Opening::PetrovsDefenseThreeKnightsGame => "PetrovsDefenseThreeKnightsGame",
            Opening::PhilidorDefense => "PhilidorDefense",
            Opening::PircDefense => "PircDefense",
            Opening::PircDefenseMainLineKholmovSystem => "PircDefenseMainLineKholmovSystem",
            Opening::PircDefenseMaroczyDefense => "PircDefenseMaroczyDefense",
            Opening::PircDefenseModernDefenseGellerSystem => "PircDefenseModernDefenseGellerSystem",
            Opening::QueensGambitAccepted => "QueensGambitAccepted",
            Opening::QueensGambitDeclinedChigorinExchangeVariation => {
                "QueensGambitDeclinedChigorinExchangeVariation"
            }
            Opening::QueensGambitDeclinedChigorinMainLine => "QueensGambitDeclinedChigorinMainLine",
            Opening::QueensPawnOpening => "QueensPawnOpening",
            Opening::QueensPawnOpeningAcceleratedLondonSystem => {
                "QueensPawnOpeningAcceleratedLondonSystem"
            }
            Opening::QueensPawnOpeningBlackmarDiemerLembergerEndgameVariation => {
                "QueensPawnOpeningBlackmarDiemerLembergerEndgameVariation"
            }
            Opening::QueensPawnOpeningBlackmarGambit => "QueensPawnOpeningBlackmarGambit",
            Opening::QueensPawnOpeningChigorinVariation => "QueensPawnOpeningChigorinVariation",
            Opening::QueensPawnOpeningEnglishRatDefense => "QueensPawnOpeningEnglishRatDefense",
            Opening::QueensPawnOpeningHorwitzDefense => "QueensPawnOpeningHorwitzDefense",
            Opening::QueensPawnOpeningKrauseVariation => "QueensPawnOpeningKrauseVariation",
            Opening::QueensPawnOpeningMikenasDefense => "QueensPawnOpeningMikenasDefense",
            Opening::QueensPawnOpeningSymmetricalVariation => {
                "QueensPawnOpeningSymmetricalVariation"
            }
            Opening::QueensPawnOpeningTartakowerVariation => "QueensPawnOpeningTartakowerVariation",
            Opening::QueensPawnOpeningZukertortVariation => "QueensPawnOpeningZukertortVariation",
            Opening::RetiOpening => "RetiOpening",
            Opening::RetiOpeningKingsideFianchettoVariation => {
                "RetiOpeningKingsideFianchettoVariation"
            }
            Opening::RichterVeresovAttack => "RichterVeresovAttack",
            Opening::RuyLopezOpeningBerlinDefense => "RuyLopezOpeningBerlinDefense",
            Opening::SaragossaOpening => "SaragossaOpening",
            Opening::ScandinavianDefense => "ScandinavianDefense",
            Opening::ScandinavianDefenseClosed => "ScandinavianDefenseClosed",
            Opening::ScandinavianDefenseMiesesKotrcVariation => {
                "ScandinavianDefenseMiesesKotrcVariation"
            }
            Opening::ScandinavianDefenseModernVariation => "ScandinavianDefenseModernVariation",
            Opening::ScotchGame => "ScotchGame",
            Opening::SicilianDefense => "SicilianDefense",
            Opening::SicilianDefenseBowdlerAttack => "SicilianDefenseBowdlerAttack",
            Opening::SicilianDefenseCowboyAttack => "SicilianDefenseCowboyAttack",
            Opening::SicilianDefenseOpenAcceleratedDragonModernVariation => {
                "SicilianDefenseOpenAcceleratedDragonModernVariation"
            }
            Opening::SicilianDefenseSmithMorraGambit => "SicilianDefenseSmithMorraGambit",
            Opening::SlavDefense => "SlavDefense",
            Opening::SlavDefenseModernBishopsGame => "SlavDefenseModernBishopsGame",
            Opening::SlavDefenseModernLine => "SlavDefenseModernLine",
            Opening::ThreeKnightsOpening => "ThreeKnightsOpening",
            Opening::VanGeetOpening => "VanGeetOpening",
            Opening::VanGeetOpeningReversedNimzowitschNapoleonAttack => {
                "VanGeetOpeningReversedNimzowitschNapoleonAttack"
            }
            Opening::VanTKruijsOpening => "VanTKruijsOpening",
            Opening::ViennaGame => "ViennaGame",
            Opening::ViennaGameAnderssenDefense => "ViennaGameAnderssenDefense",
            Opening::ViennaGameFalkbeerMiesesPaulsenVariationPollockGambit => {
                "ViennaGameFalkbeerMiesesPaulsenVariationPollockGambit"
            }
            Opening::ViennaGameFalkbeerMiesesVariation => "ViennaGameFalkbeerMiesesVariation",
            Opening::ViennaGameFalkbeerVariation => "ViennaGameFalkbeerVariation",
            Opening::ViennaGameFalkbeerViennaGambit => "ViennaGameFalkbeerViennaGambit",
            Opening::ViennaGameMaxLangeDefense => "ViennaGameMaxLangeDefense",
            Opening::ViennaGameMaxLangePaulsenVariation => "ViennaGameMaxLangePaulsenVariation",
        }
    }

    /// key -> Chess.com name (as found in the `eco` url).
    pub fn slug(self) -> &'static str {
        match self {
            Opening::Undefined => "Undefined",
            Opening::AlekhinesDefense => "Alekhines-Defense",
            Opening::AlekhinesDefenseMaroczyVariation => "Alekhines-Defense-Maroczy-Variation",
            Opening::AlekhinesDefenseScandinavianVariation => {
                "Alekhines-Defense-Scandinavian-Variation"
            }
            Opening::AlekhinesDefenseTwoPawnsAttack => "Alekhines-Defense-Two-Pawns-Attack",
            Opening::AnderssenOpening => "Anderssen-Opening",
            Opening::BirdsOpening => "Birds-Opening",
            Opening::BirdsOpeningDutchVariation => "Birds-Opening-Dutch-Variation",
            Opening::BirdsOpeningFromsGambit => "Birds-Opening-Froms-Gambit",
            Opening::BishopsOpening => "Bishops-Opening",
            Opening::CaroKannDefense => "Caro-Kann-Defense",
            Opening::CaroKannDefenseAdvanceVariation => "Caro-Kann-Defense-Advance-Variation",
            Opening::CaroKannDefenseBreyerVariation => "Caro-Kann-Defense-Breyer-Variation",
            Opening::CaroKannDefenseClassicalVariation => "Caro-Kann-Defense-Classical-Variation",
            Opening::CaroKannDefenseExchangeVariation => "Caro-Kann-Defense-Exchange-Variation",
            Opening::CaroKannDefenseFantasyVariation => "Caro-Kann-Defense-Fantasy-Variation",
            Opening::CaroKannDefenseGoldmanVariation => "Caro-Kann-Defense-Goldman-Variation",
            Opening::CaroKannDefenseMainLine => "Caro-Kann-Defense-Main-Line",
            Opening::CaroKannDefenseModernVariation => "Caro-Kann-Defense-Modern-Variation",
            Opening::CaroKannDefenseTartakowerVariation => "Caro-Kann-Defense-Tartakower-Variation",
            Opening::CaroKannDefenseTwoKnightsAttack => "Caro-Kann-Defense-Two-Knights-Attack",
            Opening::CenterGame => "Center-Game",
            Opening::CenterGameAcceptedNormalVariation => "Center-Game-Accepted-Normal-Variation",
            Opening::ClosedSicilianDefenseTraditionalLine => {
                "Closed-Sicilian-Defense-Traditional-Line"
            }
            Opening::ColleSystem => "Colle-System",
            Opening::EnglishDefense => "English-Defense",
            Opening::EnglishOpening => "English-Opening",
            Opening::EnglishOpeningCaroKannDefensiveSystem => {
                "English-Opening-Caro-Kann-Defensive-System"
            }
            Opening::EnglishOpeningSymmetricalVariation => "English-Opening-Symmetrical-Variation",
            Opening::EnglundGambit => "Englund-Gambit",
            Opening::EnglundGambitMosquitoGambit => "Englund-Gambit-Mosquito-Gambit",
            Opening::FourKnightsGame => "Four-Knights-Game",
            Opening::FourKnightsGameItalianVariation => "Four-Knights-Game-Italian-Variation",
            Opening::FourKnightsGameScotchVariation => "Four-Knights-Game-Scotch-Variation",
            Opening::FourKnightsGameSpanishVariation => "Four-Knights-Game-Spanish-Variation",
            Opening::FrenchDefenseClassicalBurnVariation => {
                "French-Defense-Classical-Burn-Variation"
            }
            Opening::FrenchDefenseNormalVariation => "French-Defense-Normal-Variation",
            Opening::FrenchDefenseQueensKnightVariation => "French-Defense-Queens-Knight-Variation",
            Opening::GrobOpeningGrobGambitWith2Bg2 => "Grob-Opening-Grob-Gambit-with-2-Bg2",
            Opening::IndianGame => "Indian-Game",
            Opening::IndianGameEastIndianLondonSystem => "Indian-Game-East-Indian-London-System",
            Opening::IndianGameKnightsVariationEastIndianDefense => {
                "Indian-Game-Knights-Variation-East-Indian-Defense"
            }
            Opening::ItalianGame => "Italian-Game",
            Opening::KingsFianchettoOpening => "Kings-Fianchetto-Opening",
            Opening::KingsGambitAcceptedParisGambit => "Kings-Gambit-Accepted-Paris-Gambit",
            Opening::KingsGambitAcceptedSchalloppDefense => {
                "Kings-Gambit-Accepted-Schallopp-Defense"
            }
            Opening::KingsGambitDeclinedQueensKnightDefense => {
                "Kings-Gambit-Declined-Queens-Knight-Defense"
            }
            Opening::KingsIndianAttack => "Kings-Indian-Attack",
            Opening::KingsIndianAttackSicilianVariation => "Kings-Indian-Attack-Sicilian-Variation",
            Opening::KingsPawnOpening => "Kings-Pawn-Opening",
            Opening::KingsPawnOpeningKingsKnightGunderamDefense => {
                "Kings-Pawn-Opening-Kings-Knight-Gunderam-Defense"
            }
            Opening::KingsPawnOpeningKingsKnightKonstantinopolskyVariation => {
                "Kings-Pawn-Opening-Kings-Knight-Konstantinopolsky-Variation"
            }
            Opening::KingsPawnOpeningKingsKnightVariation => {
                "Kings-Pawn-Opening-Kings-Knight-Variation"
            }
            Opening::KingsPawnOpeningLeonardisVariation => "Kings-Pawn-Opening-Leonardis-Variation",
            Opening::KingsPawnOpeningTortoiseOpening => "Kings-Pawn-Opening-Tortoise-Opening",
            Opening::MiesesOpening => "Mieses-Opening",
            Opening::ModernDefenseWith1D4 => "Modern-Defense-with-1-d4",
            Opening::ModernDefenseWith1E4 => "Modern-Defense-with-1-e4",
            Opening::NimzowitschDefense => "Nimzowitsch-Defense",
            Opening::NimzowitschDefenseDeclined => "Nimzowitsch-Defense-Declined",
            Opening::NimzowitschDefenseKennedyLinksspringerVariation => {
                "Nimzowitsch-Defense-Kennedy-Linksspringer-Variation"
            }
            Opening::NimzowitschDefenseKennedyVariation => "Nimzowitsch-Defense-Kennedy-Variation",
            Opening::NimzowitschDefenseScandinavianBogoljubovVariation => {
                "Nimzowitsch-Defense-Scandinavian-Bogoljubov-Variation"
            }
            Opening::OldBenoniDefense => "Old-Benoni-Defense",
            Opening::PetrovsDefense => "Petrovs-Defense",
            Opening::PetrovsDefenseClassicalPaulsenAttack => {
                "Petrovs-Defense-Classical-Paulsen-Attack"
            }
            Opening::PetrovsDefenseThreeKnightsGame => "Petrovs-Defense-Three-Knights-Game",
            Opening::PhilidorDefense => "Philidor-Defense",
            Opening::PircDefense => "Pirc-Defense",
            Opening::PircDefenseMainLineKholmovSystem => "Pirc-Defense-Main-Line-Kholmov-System",
            Opening::PircDefenseMaroczyDefense => "Pirc-Defense-Maroczy-Defense",
            Opening::PircDefenseModernDefenseGellerSystem => {
                "Pirc-Defense-Modern-Defense-Geller-System"
            }
            Opening::QueensGambitAccepted => "Queens-Gambit-Accepted",
            Opening::QueensGambitDeclinedChigorinExchangeVariation => {
                "Queens-Gambit-Declined-Chigorin-Exchange-Variation"
            }
            Opening::QueensGambitDeclinedChigorinMainLine => {
                "Queens-Gambit-Declined-Chigorin-Main-Line"
            }
            Opening::QueensPawnOpening => "Queens-Pawn-Opening",
            Opening::QueensPawnOpeningAcceleratedLondonSystem => {
                "Queens-Pawn-Opening-Accelerated-London-System"
            }
            Opening::QueensPawnOpeningBlackmarDiemerLembergerEndgameVariation => {
                "Queens-Pawn-Opening-Blackmar-Diemer-Lemberger-Endgame-Variation"
            }
            Opening::QueensPawnOpeningBlackmarGambit => "Queens-Pawn-Opening-Blackmar-Gambit",
            Opening::QueensPawnOpeningChigorinVariation => "Queens-Pawn-Opening-Chigorin-Variation",
            Opening::QueensPawnOpeningEnglishRatDefense => {
                "Queens-Pawn-Opening-English-Rat-Defense"
            }
            Opening::QueensPawnOpeningHorwitzDefense => "Queens-Pawn-Opening-Horwitz-Defense",
            Opening::QueensPawnOpeningKrauseVariation => "Queens-Pawn-Opening-Krause-Variation",
            Opening::QueensPawnOpeningMikenasDefense => "Queens-Pawn-Opening-Mikenas-Defense",
            Opening::QueensPawnOpeningSymmetricalVariation => {
                "Queens-Pawn-Opening-Symmetrical-Variation"
            }
            Opening::QueensPawnOpeningTartakowerVariation => {
                "Queens-Pawn-Opening-Tartakower-Variation"
            }
            Opening::QueensPawnOpeningZukertortVariation => {
                "Queens-Pawn-Opening-Zukertort-Variation"
            }
            Opening::RetiOpening => "Reti-Opening",
            Opening::RetiOpeningKingsideFianchettoVariation => {
                "Reti-Opening-Kingside-Fianchetto-Variation"
            }
            Opening::RichterVeresovAttack => "Richter-Veresov-Attack",
            Opening::RuyLopezOpeningBerlinDefense => "Ruy-Lopez-Opening-Berlin-Defense",
            Opening::SaragossaOpening => "Saragossa-Opening",
            Opening::ScandinavianDefense => "Scandinavian-Defense",
            Opening::ScandinavianDefenseClosed => "Scandinavian-Defense-Closed",
            Opening::ScandinavianDefenseMiesesKotrcVariation => {
                "Scandinavian-Defense-Mieses-Kotrc-Variation"
            }
            Opening::ScandinavianDefenseModernVariation => "Scandinavian-Defense-Modern-Variation",
            Opening::ScotchGame => "Scotch-Game",
            Opening::SicilianDefense => "Sicilian-Defense",
            Opening::SicilianDefenseBowdlerAttack => "Sicilian-Defense-Bowdler-Attack",
            Opening::SicilianDefenseCowboyAttack => "Sicilian-Defense-Cowboy-Attack",
            Opening::SicilianDefenseOpenAcceleratedDragonModernVariation => {
                "Sicilian-Defense-Open-Accelerated-Dragon-Modern-Variation"
            }
            Opening::SicilianDefenseSmithMorraGambit => "Sicilian-Defense-Smith-Morra-Gambit",
            Opening::SlavDefense => "Slav-Defense",
            Opening::SlavDefenseModernBishopsGame => "Slav-Defense-Modern-Bishops-Game",
            Opening::SlavDefenseModernLine => "Slav-Defense-Modern-Line",
            Opening::ThreeKnightsOpening => "Three-Knights-Opening",
            Opening::VanGeetOpening => "Van-Geet-Opening",
            Opening::VanGeetOpeningReversedNimzowitschNapoleonAttack => {
                "Van-Geet-Opening-Reversed-Nimzowitsch-Napoleon-Attack"
            }
            Opening::VanTKruijsOpening => "Van-t-Kruijs-Opening",
            Opening::ViennaGame => "Vienna-Game",
            Opening::ViennaGameAnderssenDefense => "Vienna-Game-Anderssen-Defense",
            Opening::ViennaGameFalkbeerMiesesPaulsenVariationPollockGambit => {
                "Vienna-Game-Falkbeer-Mieses-Paulsen-Variation-Pollock-Gambit"
            }
            Opening::ViennaGameFalkbeerMiesesVariation => "Vienna-Game-Falkbeer-Mieses-Variation",
            Opening::ViennaGameFalkbeerVariation => "Vienna-Game-Falkbeer-Variation",
            Opening::ViennaGameFalkbeerViennaGambit => "Vienna-Game-Falkbeer-Vienna-Gambit",
            Opening::ViennaGameMaxLangeDefense => "Vienna-Game-Max-Lange-Defense",
            Opening::ViennaGameMaxLangePaulsenVariation => {
                "Vienna-Game-Max-Lange-Paulsen-Variation"
            }
        }
    }

    /// Chess.com name (as found in the `eco` url) -> key. `None` if it is not a member.
    pub fn from_slug(slug: &str) -> Option<Self> {
        Self::ALL
            .iter()
            .copied()
            .find(|member| member.slug() == slug)
    }
}

impl From<Opening> for i64 {
    fn from(key: Opening) -> i64 {
        key.value()
    }
}

impl TryFrom<i64> for Opening {
    type Error = String;

    fn try_from(value: i64) -> Result<Self, String> {
        Self::from_value(value).ok_or_else(|| format!("{value} is not an Opening value"))
    }
}

impl std::fmt::Display for Opening {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(self.name())
    }
}

/// Serialized as the number.
impl Serialize for Opening {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.serialize_i64(self.value())
    }
}

impl<'de> Deserialize<'de> for Opening {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let value = i64::deserialize(deserializer)?;
        Self::from_value(value)
            .ok_or_else(|| serde::de::Error::custom(format!("{value} is not an Opening value")))
    }
}

impl rusqlite::types::FromSql for Opening {
    fn column_result(value: rusqlite::types::ValueRef<'_>) -> rusqlite::types::FromSqlResult<Self> {
        let number = <i64 as rusqlite::types::FromSql>::column_result(value)?;
        Self::from_value(number).ok_or(rusqlite::types::FromSqlError::OutOfRange(number))
    }
}

impl rusqlite::types::ToSql for Opening {
    fn to_sql(&self) -> rusqlite::Result<rusqlite::types::ToSqlOutput<'_>> {
        Ok(rusqlite::types::ToSqlOutput::from(self.value()))
    }
}
