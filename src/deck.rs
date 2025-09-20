use core::fmt;
use std::{collections::HashSet, fmt::{Debug, Display, Formatter}};

use rocket::serde::Serialize;

#[derive(PartialEq, Clone, Copy, Eq, Hash, Serialize)]
pub enum Suits {
    Land,
    Flood,
    Weather,
    Flame,
    Army,
    Wizard,
    Leader,
    Beast,
    Weapon,
    Artifact,
    Wild
}

impl From<&str> for Suits {
    fn from(value: &str) -> Self {
        match value.to_lowercase().as_str() {
            "land" => Suits::Land,
            "flood" => Suits::Flood,
            "weather" => Suits::Weather,
            "flame" => Suits::Flame,
            "army" => Suits::Army,
            "wizard" => Suits::Wizard,
            "leader" => Suits::Leader,
            "beast" => Suits::Beast,
            "weapon" => Suits::Weapon,
            "artifact" => Suits::Artifact,
            "wild" => Suits::Wild,
            _ => Suits::Land
        }
    }
}

impl Display for Suits {
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        match self {
            Suits::Land => write!(f, "Land"),
            Suits::Flood => write!(f, "Flood"),
            Suits::Weather => write!(f, "Weather"),
            Suits::Flame => write!(f, "Flame"),
            Suits::Army => write!(f, "Army"),
            Suits::Wizard => write!(f, "Wizard"),
            Suits::Leader => write!(f, "Leader"),
            Suits::Beast => write!(f, "Beast"),
            Suits::Weapon => write!(f, "Weapon"),
            Suits::Artifact => write!(f, "Artifact"),
            Suits::Wild => write!(f, "Wild")
        }
    }
}

pub const ALL_SUITS: [Suits;11] = [
    Suits::Land,
    Suits::Flood,
    Suits::Weather,
    Suits::Flame,
    Suits::Army,
    Suits::Wizard,
    Suits::Leader,
    Suits::Beast,
    Suits::Weapon,
    Suits::Artifact,
    Suits::Wild 
];

#[derive(PartialEq, Clone, Eq, Hash, Serialize)]
pub struct Card {
    pub id: Cards,
    pub suit: Suits,
    pub name: &'static str,
    pub strength: i32,
    pub bonus: bool,
    pub penalty: bool,
    pub blanked: bool,
    pub action: bool
}

#[derive(PartialEq, Clone, Copy, Hash, Eq, Serialize)]
#[repr(u8)]
pub enum Cards {
    /** Mountain
     */
    FR01,
    /** Cavern
     */
    FR02,
    /** Bell Tower
     */
    FR03,
    /** Forest
     */
    FR04,
    /** Earth Elemental
     */
    FR05,
    /** Fountain of Life
     */
    FR06,
    /** Swamp
     */
    FR07,
    /** Great Flood
     */
    FR08,
    /** Island
     */
    FR09,
    /** Water Elemental
     */
    FR10,
    /** Rainstorm
     */
    FR11,
    /** Blizzard
     */
    FR12,
    /** Smoke
     */
    FR13,
    /** Whirlwind
     */
    FR14,
    /** Air Elemental
     */
    FR15,
    /** Wildfire
     */
    FR16,
    /** Candle
     */
    FR17,
    /** Forge
     */
    FR18,
    /** Lightning
     */
    FR19,
    /** Fire Elemental
     */
    FR20,
    /** Knights
     */
    FR21,
    /** Elven Archers
     */
    FR22,
    /** Light Cavalry
     */
    FR23,
    /** Dwarvish Infantry
     */
    FR24,
    /** Rangers
     */
    FR25,
    /** Collector
     */
    FR26,
    /** Beastmaster
     */
    FR27,
    /** Necromancer
     */
    FR28,
    /** Warlock Lord
     */
    FR29,
    /** Enchantress
     */
    FR30,
    /** King
     */
    FR31,
    /** Queen
     */
    FR32,
    /** Princess
     */
    FR33,
    /** Warlord
     */
    FR34,
    /** Empress
     */
    FR35,
    /** Unicorn
     */
    FR36,
    /** Basilisk
     */
    FR37,
    /** Warhorse
     */
    FR38,
    /** Dragon
     */
    FR39,
    /** Hydra
     */
    FR40,
    /** Warship
     */
    FR41,
    /** Magic Wand
     */
    FR42,
    /** Sword of Keth
     */
    FR43,
    /** Elven Longbow
     */
    FR44,
    /** War Dirigible
     */
    FR45,
    /** Shield of Keth
     */
    FR46,
    /** Gem of Order
     */
    FR47,
    /** World Tree
     */
    FR48,
    /** Book of Changes
     */
    FR49,
    /** Protection Rune
     */
    FR50,
    /** Shapeshifter
     */
    FR51,
    /** Mirage
     */
    FR52,
    /** Doppelgänger
     */
    FR53
}

impl From<&str> for Cards {
    fn from(value: &str) -> Self {
        match value {
            "FR01" => Cards::FR01,
            "FR02" => Cards::FR02,
            "FR03" => Cards::FR03,
            "FR04" => Cards::FR04,
            "FR05" => Cards::FR05,
            "FR06" => Cards::FR06,
            "FR07" => Cards::FR07,
            "FR08" => Cards::FR08,
            "FR09" => Cards::FR09,
            "FR10" => Cards::FR10,
            "FR11" => Cards::FR11,
            "FR12" => Cards::FR12,
            "FR13" => Cards::FR13,
            "FR14" => Cards::FR14,
            "FR15" => Cards::FR15,
            "FR16" => Cards::FR16,
            "FR17" => Cards::FR17,
            "FR18" => Cards::FR18,
            "FR19" => Cards::FR19,
            "FR20" => Cards::FR20,
            "FR21" => Cards::FR21,
            "FR22" => Cards::FR22,
            "FR23" => Cards::FR23,
            "FR24" => Cards::FR24,
            "FR25" => Cards::FR25,
            "FR26" => Cards::FR26,
            "FR27" => Cards::FR27,
            "FR28" => Cards::FR28,
            "FR29" => Cards::FR29,
            "FR30" => Cards::FR30,
            "FR31" => Cards::FR31,
            "FR32" => Cards::FR32,
            "FR33" => Cards::FR33,
            "FR34" => Cards::FR34,
            "FR35" => Cards::FR35,
            "FR36" => Cards::FR36,
            "FR37" => Cards::FR37,
            "FR38" => Cards::FR38,
            "FR39" => Cards::FR39,
            "FR40" => Cards::FR40,
            "FR41" => Cards::FR41,
            "FR42" => Cards::FR42,
            "FR43" => Cards::FR43,
            "FR44" => Cards::FR44,
            "FR45" => Cards::FR45,
            "FR46" => Cards::FR46,
            "FR47" => Cards::FR47,
            "FR48" => Cards::FR48,
            "FR49" => Cards::FR49,
            "FR50" => Cards::FR50,
            "FR51" => Cards::FR51,
            "FR52" => Cards::FR52,
            "FR53" => Cards::FR53,
            _ => Cards::FR01
        }
    }
}

impl TryFrom<u8> for Cards {
    fn try_from(value: u8) -> Result<Self, Self::Error> {
        match ALL_CARDS.get(value as usize) {
            Some(c) => Ok(*c),
            None => Err(String::from("index out of bounds"))
        }
    }
    
    type Error = String;
}

impl From<Cards> for u8 {    
    fn from(value: Cards) -> Self {
        value as u8
    }
}

impl Cards {
    pub fn as_bytes(self) -> [u8;1] {
        [self as u8]
    }
}

impl Display for Cards {
    fn fmt(&self, f: &mut Formatter) -> fmt::Result {
        match self {
            Cards::FR01 => write!(f, "FR01"),
            Cards::FR02 => write!(f, "FR02"),
            Cards::FR03 => write!(f, "FR03"),
            Cards::FR04 => write!(f, "FR04"),
            Cards::FR05 => write!(f, "FR05"),
            Cards::FR06 => write!(f, "FR06"),
            Cards::FR07 => write!(f, "FR07"),
            Cards::FR08 => write!(f, "FR08"),
            Cards::FR09 => write!(f, "FR09"),
            Cards::FR10 => write!(f, "FR10"),
            Cards::FR11 => write!(f, "FR11"),
            Cards::FR12 => write!(f, "FR12"),
            Cards::FR13 => write!(f, "FR13"),
            Cards::FR14 => write!(f, "FR14"),
            Cards::FR15 => write!(f, "FR15"),
            Cards::FR16 => write!(f, "FR16"),
            Cards::FR17 => write!(f, "FR17"),
            Cards::FR18 => write!(f, "FR18"),
            Cards::FR19 => write!(f, "FR19"),
            Cards::FR20 => write!(f, "FR20"),
            Cards::FR21 => write!(f, "FR21"),
            Cards::FR22 => write!(f, "FR22"),
            Cards::FR23 => write!(f, "FR23"),
            Cards::FR24 => write!(f, "FR24"),
            Cards::FR25 => write!(f, "FR25"),
            Cards::FR26 => write!(f, "FR26"),
            Cards::FR27 => write!(f, "FR27"),
            Cards::FR28 => write!(f, "FR28"),
            Cards::FR29 => write!(f, "FR29"),
            Cards::FR30 => write!(f, "FR30"),
            Cards::FR31 => write!(f, "FR31"),
            Cards::FR32 => write!(f, "FR32"),
            Cards::FR33 => write!(f, "FR33"),
            Cards::FR34 => write!(f, "FR34"),
            Cards::FR35 => write!(f, "FR35"),
            Cards::FR36 => write!(f, "FR36"),
            Cards::FR37 => write!(f, "FR37"),
            Cards::FR38 => write!(f, "FR38"),
            Cards::FR39 => write!(f, "FR39"),
            Cards::FR40 => write!(f, "FR40"),
            Cards::FR41 => write!(f, "FR41"),
            Cards::FR42 => write!(f, "FR42"),
            Cards::FR43 => write!(f, "FR43"),
            Cards::FR44 => write!(f, "FR44"),
            Cards::FR45 => write!(f, "FR45"),
            Cards::FR46 => write!(f, "FR46"),
            Cards::FR47 => write!(f, "FR47"),
            Cards::FR48 => write!(f, "FR48"),
            Cards::FR49 => write!(f, "FR49"),
            Cards::FR50 => write!(f, "FR50"),
            Cards::FR51 => write!(f, "FR51"),
            Cards::FR52 => write!(f, "FR52"),
            Cards::FR53 => write!(f, "FR53")
        }
    }
}

impl Debug for Cards {
    fn fmt(&self, f: &mut Formatter) -> fmt::Result {
        match self {
            Cards::FR01 => write!(f, "FR01 (Mountain)"),
            Cards::FR02 => write!(f, "FR02 (Cavern)"),
            Cards::FR03 => write!(f, "FR03 (Bell Tower)"),
            Cards::FR04 => write!(f, "FR04 (Forest)"),
            Cards::FR05 => write!(f, "FR05 (Earth Elemental)"),
            Cards::FR06 => write!(f, "FR06 (Fountain of Life)"),
            Cards::FR07 => write!(f, "FR07 (Swamp)"),
            Cards::FR08 => write!(f, "FR08 (Great Flood)"),
            Cards::FR09 => write!(f, "FR09 (Island)"),
            Cards::FR10 => write!(f, "FR10 (Water Elemental)"),
            Cards::FR11 => write!(f, "FR11 (Rainstorm)"),
            Cards::FR12 => write!(f, "FR12 (Blizzard)"),
            Cards::FR13 => write!(f, "FR13 (Smoke)"),
            Cards::FR14 => write!(f, "FR14 (Whirlwind)"),
            Cards::FR15 => write!(f, "FR15 (Air Elemental)"),
            Cards::FR16 => write!(f, "FR16 (Wildfire)"),
            Cards::FR17 => write!(f, "FR17 (Candle)"),
            Cards::FR18 => write!(f, "FR18 (Forge)"),
            Cards::FR19 => write!(f, "FR19 (Lightning)"),
            Cards::FR20 => write!(f, "FR20 (Fire Elemental)"),
            Cards::FR21 => write!(f, "FR21 (Knights)"),
            Cards::FR22 => write!(f, "FR22 (Elven Archers)"),
            Cards::FR23 => write!(f, "FR23 (Light Cavalry)"),
            Cards::FR24 => write!(f, "FR24 (Dwarvish Infantry)"),
            Cards::FR25 => write!(f, "FR25 (Rangers)"),
            Cards::FR26 => write!(f, "FR26 (Collector)"),
            Cards::FR27 => write!(f, "FR27 (Beastmaster)"),
            Cards::FR28 => write!(f, "FR28 (Necromancer)"),
            Cards::FR29 => write!(f, "FR29 (Warlock Lord)"),
            Cards::FR30 => write!(f, "FR30 (Enchantress)"),
            Cards::FR31 => write!(f, "FR31 (King)"),
            Cards::FR32 => write!(f, "FR32 (Queen)"),
            Cards::FR33 => write!(f, "FR33 (Princess)"),
            Cards::FR34 => write!(f, "FR34 (Warlord)"),
            Cards::FR35 => write!(f, "FR35 (Empress)"),
            Cards::FR36 => write!(f, "FR36 (Unicorn)"),
            Cards::FR37 => write!(f, "FR37 (Basilisk)"),
            Cards::FR38 => write!(f, "FR38 (Warhorse)"),
            Cards::FR39 => write!(f, "FR39 (Dragon)"),
            Cards::FR40 => write!(f, "FR40 (Hydra)"),
            Cards::FR41 => write!(f, "FR41 (Warship)"),
            Cards::FR42 => write!(f, "FR42 (Magic Wand)"),
            Cards::FR43 => write!(f, "FR43 (Sword of Keth)"),
            Cards::FR44 => write!(f, "FR44 (Elven Longbow)"),
            Cards::FR45 => write!(f, "FR45 (War Dirigible)"),
            Cards::FR46 => write!(f, "FR46 (Shield of Keth)"),
            Cards::FR47 => write!(f, "FR47 (Gem of Order)"),
            Cards::FR48 => write!(f, "FR48 (World Tree)"),
            Cards::FR49 => write!(f, "FR49 (Book of Changes)"),
            Cards::FR50 => write!(f, "FR50 (Protection Rune)"),
            Cards::FR51 => write!(f, "FR51 (Shapeshifter)"),
            Cards::FR52 => write!(f, "FR52 (Mirage)"),
            Cards::FR53 => write!(f, "FR53 (Doppelgänger)")
        }
    }
}

pub const ALL_CARDS: [Cards;53] = [
    Cards::FR01,
    Cards::FR02,
    Cards::FR03,
    Cards::FR04,
    Cards::FR05,
    Cards::FR06,
    Cards::FR07,
    Cards::FR08,
    Cards::FR09,
    Cards::FR10,
    Cards::FR11,
    Cards::FR12,
    Cards::FR13,
    Cards::FR14,
    Cards::FR15,
    Cards::FR16,
    Cards::FR17,
    Cards::FR18,
    Cards::FR19,
    Cards::FR20,
    Cards::FR21,
    Cards::FR22,
    Cards::FR23,
    Cards::FR24,
    Cards::FR25,
    Cards::FR26,
    Cards::FR27,
    Cards::FR28,
    Cards::FR29,
    Cards::FR30,
    Cards::FR31,
    Cards::FR32,
    Cards::FR33,
    Cards::FR34,
    Cards::FR35,
    Cards::FR36,
    Cards::FR37,
    Cards::FR38,
    Cards::FR39,
    Cards::FR40,
    Cards::FR41,
    Cards::FR42,
    Cards::FR43,
    Cards::FR44,
    Cards::FR45,
    Cards::FR46,
    Cards::FR47,
    Cards::FR48,
    Cards::FR49,
    Cards::FR50,
    Cards::FR51,
    Cards::FR52,
    Cards::FR53
];

pub fn get_card_by_id(id: Cards) -> Card {
    match id {
        Cards::FR01 => Card {
            id: Cards::FR01,
            suit: Suits::Land,
            name: "Mountain",
            strength: 9,
            bonus: true,
            penalty: false,
            blanked: false,
            action: false
        },
        Cards::FR02 => Card {
            id: Cards::FR02,
            suit: Suits::Land,
            name: "Cavern",
            strength: 6,
            bonus: true,
            penalty: false,
            blanked: false,
            action: false
        },
        Cards::FR03 => Card {
            id: Cards::FR03,
            suit: Suits::Land,
            name: "Bell Tower",
            strength: 8,
            bonus: true,
            penalty: false,
            blanked: false,
            action: false
        },
        Cards::FR04 => Card {
            id: Cards::FR04,
            suit: Suits::Land,
            name: "Forest",
            strength: 7,
            bonus: true,
            penalty: false,
            blanked: false,
            action: false
        },
        Cards::FR05 => Card {
            id: Cards::FR05,
            suit: Suits::Land,
            name: "Earth Elemental",
            strength: 4,
            bonus: true,
            penalty: false,
            blanked: false,
            action: false
        },
        Cards::FR06 => Card {
            id: Cards::FR06,
            suit: Suits::Flood,
            name: "Fountain of Life",
            strength: 1,
            bonus: true,
            penalty: false,
            blanked: false,
            action: false
        },
        Cards::FR07 => Card {
            id: Cards::FR07,
            suit: Suits::Flood,
            name: "Swamp",
            strength: 18,
            bonus: false,
            penalty: true,
            blanked: false,
            action: false
        },
        Cards::FR08 => Card {
            id: Cards::FR08,
            suit: Suits::Flood,
            name: "Great Flood",
            strength: 32,
            bonus: false,
            penalty: true,
            blanked: false,
            action: false
        },
        Cards::FR09 => Card {
            id: Cards::FR09,
            suit: Suits::Flood,
            name: "Island",
            strength: 14,
            bonus: true,
            penalty: false,
            blanked: false,
            action: true
        },
        Cards::FR10 => Card {
            id: Cards::FR10,
            suit: Suits::Flood,
            name: "Water Elemental",
            strength: 4,
            bonus: true,
            penalty: false,
            blanked: false,
            action: false
        },
        Cards::FR11 => Card {
            id: Cards::FR11,
            suit: Suits::Weather,
            name: "Rainstorm",
            strength: 8,
            bonus: true,
            penalty: true,
            blanked: false,
            action: false
        },
        Cards::FR12 => Card {
            id: Cards::FR12,
            suit: Suits::Weather,
            name: "Blizzard",
            strength: 30,
            bonus: false,
            penalty: true,
            blanked: false,
            action: false
        },
        Cards::FR13 => Card {
            id: Cards::FR13,
            suit: Suits::Weather,
            name: "Smoke",
            strength: 27,
            bonus: false,
            penalty: true,
            blanked: false,
            action: false
        },
        Cards::FR14 => Card {
            id: Cards::FR14,
            suit: Suits::Weather,
            name: "Whirlwind",
            strength: 13,
            bonus: true,
            penalty: false,
            blanked: false,
            action: false
        },
        Cards::FR15 => Card {
            id: Cards::FR15,
            suit: Suits::Weather,
            name: "Air Elemental",
            strength: 4,
            bonus: true,
            penalty: false,
            blanked: false,
            action: false
        },
        Cards::FR16 => Card {
            id: Cards::FR16,
            suit: Suits::Flame,
            name: "Wildfire",
            strength: 40,
            bonus: false,
            penalty: true,
            blanked: false,
            action: false
        },
        Cards::FR17 => Card {
            id: Cards::FR17,
            suit: Suits::Flame,
            name: "Candle",
            strength: 2,
            bonus: true,
            penalty: false,
            blanked: false,
            action: false
        },
        Cards::FR18 => Card {
            id: Cards::FR18,
            suit: Suits::Flame,
            name: "Forge",
            strength: 9,
            bonus: true,
            penalty: false,
            blanked: false,
            action: false
        },
        Cards::FR19 => Card {
            id: Cards::FR19,
            suit: Suits::Flame,
            name: "Lightning",
            strength: 11,
            bonus: true,
            penalty: false,
            blanked: false,
            action: false
        },
        Cards::FR20 => Card {
            id: Cards::FR20,
            suit: Suits::Flame,
            name: "Fire Elemental",
            strength: 4,
            bonus: true,
            penalty: false,
            blanked: false,
            action: false
        },
        Cards::FR21 => Card {
            id: Cards::FR21,
            suit: Suits::Army,
            name: "Knights",
            strength: 20,
            bonus: false,
            penalty: true,
            blanked: false,
            action: false
        },
        Cards::FR22 => Card {
            id: Cards::FR22,
            suit: Suits::Army,
            name: "Elven Archers",
            strength: 10,
            bonus: true,
            penalty: false,
            blanked: false,
            action: false
        },
        Cards::FR23 => Card {
            id: Cards::FR23,
            suit: Suits::Army,
            name: "Light Cavalry",
            strength: 17,
            bonus: false,
            penalty: true,
            blanked: false,
            action: false
    
        },
        Cards::FR24 => Card {
            id: Cards::FR24,
            suit: Suits::Army,
            name: "Dwarvish Infantry",
            strength: 15,
            bonus: false,
            penalty: true,
            blanked: false,
            action: false
        },
        Cards::FR25 => Card {
            id: Cards::FR25,
            suit: Suits::Army,
            name: "Rangers",
            strength: 5,
            bonus: true,
            penalty: false,
            blanked: false,
            action: false
        },
        Cards::FR26 => Card {
            id: Cards::FR26,
            suit: Suits::Wizard,
            name: "Collector",
            strength: 7,
            bonus: true,
            penalty: false,
            blanked: false,
            action: false
        },
        Cards::FR27 => Card {
            id: Cards::FR27,
            suit: Suits::Wizard,
            name: "Beastmaster",
            strength: 9,
            bonus: true,
            penalty: false,
            blanked: false,
            action: false
        },
        Cards::FR28 => Card {
            id: Cards::FR28,
            suit: Suits::Wizard,
            name: "Necromancer",
            strength: 3,
            bonus: true,
            penalty: false,
            blanked: false,
            action: true
        },
        Cards::FR29 => Card {
            id: Cards::FR29,
            suit: Suits::Wizard,
            name: "Warlock Lord",
            strength: 25,
            bonus: false,
            penalty: true,
            blanked: false,
            action: false
        },
        Cards::FR30 => Card {
            id: Cards::FR30,
            suit: Suits::Wizard,
            name: "Enchantress",
            strength: 5,
            bonus: true,
            penalty: false,
            blanked: false,
            action: false
        },
        Cards::FR31 => Card {
            id: Cards::FR31,
            suit: Suits::Leader,
            name: "King",
            strength: 8,
            bonus: true,
            penalty: false,
            blanked: false,
            action: false
        },
        Cards::FR32 => Card {
            id: Cards::FR32,
            suit: Suits::Leader,
            name: "Queen",
            strength: 6,
            bonus: true,
            penalty: false,
            blanked: false,
            action: false
        },
        Cards::FR33 => Card {
            id: Cards::FR33,
            suit: Suits::Leader,
            name: "Princess",
            strength: 2,
            bonus: true,
            penalty: false,
            blanked: false,
            action: false
        },
        Cards::FR34 => Card {
            id: Cards::FR34,
            suit: Suits::Leader,
            name: "Warlord",
            strength: 4,
            bonus: true,
            penalty: false,
            blanked: false,
            action: false
        },
        Cards::FR35 => Card {
            id: Cards::FR35,
            suit: Suits::Leader,
            name: "Empress",
            strength: 15,
            bonus: true,
            penalty: true,
            blanked: false,
            action: false
        },
        Cards::FR36 => Card {
            id: Cards::FR36,
            suit: Suits::Beast,
            name: "Unicorn",
            strength: 9,
            bonus: true,
            penalty: false,
            blanked: false,
            action: false
        },
        Cards::FR37 => Card {
            id: Cards::FR37,
            suit: Suits::Beast,
            name: "Basilisk",
            strength: 35,
            bonus: false,
            penalty: true,
            blanked: false,
            action: false
        },
        Cards::FR38 => Card {
            id: Cards::FR38,
            suit: Suits::Beast,
            name: "Warhorse",
            strength: 6,
            bonus: true,
            penalty: false,
            blanked: false,
            action: false
        },
        Cards::FR39 => Card {
            id: Cards::FR39,
            suit: Suits::Beast,
            name: "Dragon",
            strength: 30,
            bonus: false,
            penalty: true,
            blanked: false,
            action: false
        },
        Cards::FR40 => Card {
            id: Cards::FR40,
            suit: Suits::Beast,
            name: "Hydra",
            strength: 12,
            bonus: true,
            penalty: false,
            blanked: false,
            action: false
        },
        Cards::FR41 => Card {
            id: Cards::FR41,
            suit: Suits::Weapon,
            name: "Warship",
            strength: 23,
            bonus: true,
            penalty: true,
            blanked: false,
            action: false
        },
        Cards::FR42 => Card {
            id: Cards::FR42,
            suit: Suits::Weapon,
            name: "Magic Wand",
            strength: 1,
            bonus: true,
            penalty: false,
            blanked: false,
            action: false
        },
        Cards::FR43 => Card {
            id: Cards::FR43,
            suit: Suits::Weapon,
            name: "Sword of Keth",
            strength: 7,
            bonus: true,
            penalty: false,
            blanked: false,
            action: false
        },
        Cards::FR44 => Card {
            id: Cards::FR44,
            suit: Suits::Weapon,
            name: "Elven Longbow",
            strength: 3,
            bonus: true,
            penalty: false,
            blanked: false,
            action: false
        },
        Cards::FR45 => Card {
            id: Cards::FR45,
            suit: Suits::Weapon,
            name: "War Dirigible",
            strength: 35,
            bonus: false,
            penalty: true,
            blanked: false,
            action: false
        },
        Cards::FR46 => Card {
            id: Cards::FR46,
            suit: Suits::Artifact,
            name: "Shield of Keth",
            strength: 4,
            bonus: true,
            penalty: false,
            blanked: false,
            action: false
        },
        Cards::FR47 => Card {
            id: Cards::FR47,
            suit: Suits::Artifact,
            name: "Gem of Order",
            strength: 5,
            bonus: true,
            penalty: false,
            blanked: false,
            action: false
        },
        Cards::FR48 => Card {
            id: Cards::FR48,
            suit: Suits::Artifact,
            name: "World Tree",
            strength: 2,
            bonus: true,
            penalty: false,
            blanked: false,
            action: false
        },
        Cards::FR49 => Card {
            id: Cards::FR49,
            suit: Suits::Artifact,
            name: "Book of Changes",
            strength: 3,
            bonus: true,
            penalty: false,
            blanked: false,
            action: true
        },
        Cards::FR50 => Card {
            id: Cards::FR50,
            suit: Suits::Artifact,
            name: "Protection Rune",
            strength: 1,
            bonus: true,
            penalty: false,
            blanked: false,
            action: false
        },
        Cards::FR51 => Card {
            id: Cards::FR51,
            suit: Suits::Wild,
            name: "Shapeshifter",
            strength: 0,
            bonus: false,
            penalty: false,
            blanked: false,
            action: true
        },
        Cards::FR52 => Card {
            id: Cards::FR52,
            suit: Suits::Wild,
            name: "Mirage",
            strength: 0,
            bonus: false,
            penalty: false,
            blanked: false,
            action: true
        },
        Cards::FR53 => Card {
            id: Cards::FR53,
            suit: Suits::Wild,
            name: "Doppelgänger",
            strength: 0,
            bonus: false,
            penalty: true,
            blanked: false,
            action: true
        }
    }
}

impl Card {
    fn bonus_score(&self, hand: &Hand) -> i32 {
        match self.id {
            Cards::FR01 => {
                if hand.contains("Smoke", false) && hand.contains("Wildfire", false) { 
                    50 
                } else { 
                    0 
                }
            },
            Cards::FR02 => {
                if hand.contains("Dwarvish Infantry", false) || hand.contains("Dragon", false) { 
                    25 
                } else { 
                    0 
                }
            },
            Cards::FR03 => {
                if hand.contains_suit(Suits::Wizard) { 15 } else { 0 }
            },
            Cards::FR04 => {
                12 * hand.count_suit(Suits::Beast) + (
                    if hand.contains("Elven Archers", false) { 12 } else { 0 }
                )
            },
            Cards::FR05 => {
                15 * hand.count_suit_excluding(Suits::Land, Cards::FR05)
            },
            Cards::FR06 => {
                hand.non_blanked_cards().into_iter()
                    .filter(|c| c.suit == Suits::Weapon || c.suit == Suits::Flood || c.suit == Suits::Flame || c.suit == Suits::Land || c.suit == Suits::Weather)
                    .map(|c| c.strength).max().unwrap_or(0)
            },
            Cards::FR10 => {
                15 * hand.count_suit_excluding(Suits::Flood, Cards::FR10)
            },
            Cards::FR11 => {
                10 * hand.count_suit(Suits::Flood)
            },
            Cards::FR14 => {
                if hand.contains("Rainstorm", false) && (hand.contains("Blizzard", false) || hand.contains("Great Flood", false)) { 
                    40 
                } else { 
                    0 
                }
            },
            Cards::FR15 => {
                15 * hand.count_suit_excluding(Suits::Weather, Cards::FR15)
            },
            Cards::FR17 => {
                if hand.contains("Book of Changes", false) && hand.contains("Bell Tower", false) && hand.contains_suit(Suits::Wizard) { 
                    100 
                } else {
                    0 
                }
            },
            Cards::FR18 => {
                9 * (hand.count_suit(Suits::Weapon) + hand.count_suit(Suits::Artifact))
            },
            Cards::FR19 => {
                if hand.contains("Rainstorm", false) { 30 } else { 0 }
            },
            Cards::FR20 => {
                15 * hand.count_suit_excluding(Suits::Flame, Cards::FR20)
            },
            Cards::FR22 => {
                if hand.contains_suit(Suits::Weather) { 0 } else { 5 }
            },
            Cards::FR25 => {
                10 * hand.count_suit(Suits::Land)
            },
            Cards::FR26 => {
                ALL_SUITS.into_iter()
                    .map(|suit| { 
                        let mut clone = hand.cards.clone();
                        clone.sort_by(|a, b| a.name.cmp(b.name));
                        clone.dedup_by(|a, b| a.name == b.name);
                        clone.iter()
                            .filter(|c| c.suit == suit)
                            .count()
                    }).map(|count| match count {
                        3 => 10,
                        4 => 40,
                        5.. => 100,
                        _ => 0
                    }).sum()
            },
            Cards::FR27 => {
                9 * hand.count_suit(Suits::Beast)
            },
            Cards::FR30 => {
                5 * (hand.count_suit(Suits::Land) + hand.count_suit(Suits::Weather) + hand.count_suit(Suits::Flood) + hand.count_suit(Suits::Flame))
            },
            Cards::FR31 => {
                (if hand.contains("Queen", false) { 
                    20 
                } else { 
                    5 
                }) * hand.count_suit(Suits::Army)
            },
            Cards::FR32 => {
                (if hand.contains("King", false) { 
                    20 
                } else { 
                    5 
                }) * hand.count_suit(Suits::Army)
            },
            Cards::FR33 => {
                8 * (hand.count_suit(Suits::Army) + hand.count_suit(Suits::Wizard) + hand.count_suit_excluding(Suits::Leader, Cards::FR33))
            },
            Cards::FR34 => {
                hand.non_blanked_cards().into_iter()
                    .filter(|c| c.suit == Suits::Army)
                    .map(|c| c.strength)
                    .sum()
            },
            Cards::FR35 => {
                10 * hand.count_suit(Suits::Army)
            },
            Cards::FR36 => {
                if hand.contains("Princess", false) { 
                    30 
                } else if hand.contains("Empress", false) || hand.contains("Queen", false) || hand.contains("Enchantress", false) { 
                    15 
                } else { 
                    0 
                }
            },
            Cards::FR38 => {
                if hand.contains_suit(Suits::Leader) || hand.contains_suit(Suits::Wizard) { 
                    14 
                } else { 
                    0 
                }
            },
            Cards::FR40 => {
                if hand.contains("Swamp", false) { 
                    28 
                } else { 
                    0 
                }
            },
            Cards::FR42 => {
                if hand.contains_suit(Suits::Wizard) { 
                    25 
                } else {
                    0 
                }
            },
            Cards::FR43 => {
                if hand.contains_suit(Suits::Leader) { 
                    if hand.contains("Shield of Keth", false) { 
                        40 
                    } else { 
                        10 
                    }
                } else { 
                    0 
                }
            },
            Cards::FR44 => {
                if hand.contains("Elven Archers", false) || hand.contains("Warlord", false) || hand.contains("Beastmaster", false) { 
                    30 
                } else { 
                    0 
                }
            },
            Cards::FR46 => {
                if hand.contains_suit(Suits::Leader) {
                    if hand.contains("Sword of Keth", false) { 
                        40 
                    } else { 
                        15 
                    } 
                } else { 
                    0 
                }
            },
            Cards::FR47 => {
                let mut strengths: Vec<i32> = hand.non_blanked_cards().into_iter()
                    .map(|card| card.strength).collect();
                let mut streaks: Vec<i32> = vec![];
                while !strengths.is_empty() {
                    let mut streak: i32 = 0;
                    let mut i = *strengths.iter().min().unwrap_or(&0);
                    while let Some(found) = strengths.iter().position(|s| *s == i) {
                        i += 1;
                        streak += 1;
                        strengths.remove(found);
                    }
                    streaks.push(streak);
                }
                streaks.into_iter().map(|s| match s {
                    3 => 10,
                    4 => 30,
                    5 => 60,
                    6 => 100,
                    7 => 150,
                    _ => 0
                }).sum()
                
            },
            Cards::FR48 => {
                if ALL_SUITS
                    .into_iter()
                    .filter(|suit| hand.count_suit(*suit) > 1)
                    .count() == 0 {
                    50
                } else {
                    0
                }
            },
            _ => 0
        }
    }

    fn penalty_score(&self, hand: &Hand) -> i32 {
        match self.id {
            Cards::FR07 => {
                (hand.count_suit(Suits::Flame) + (
                    if hand.is_army_cleared_from_penalty(self) {
                        0
                    } else {
                        hand.count_suit(Suits::Army)
                    }
                )) * -3
            },
            Cards::FR12 => {
                (hand.count_suit(Suits::Leader) + hand.count_suit(Suits::Beast) + hand.count_suit(Suits::Flame) + (
                    if hand.is_army_cleared_from_penalty(self) {
                        0
                    } else {
                        hand.count_suit(Suits::Army)
                    }
                )) * -5
            },
            Cards::FR21 => {
                if hand.contains_suit(Suits::Leader) { 0 } else { -8 }
            },
            Cards::FR23 => {
                -2 * hand.count_suit(Suits::Land)
            },
            Cards::FR24 => {
                if hand.is_army_cleared_from_penalty(self) {
                    0
                } else {
                    -2 * hand.count_suit_excluding(Suits::Army, Cards::FR24)
                }
            },
            Cards::FR29 => {
                -10 * (hand.count_suit(Suits::Leader) + hand.count_suit_excluding(Suits::Wizard, Cards::FR29))
            },
            Cards::FR35 => {
                -5 * hand.count_suit_excluding(Suits::Leader, Cards::FR35)
            },
            Cards::FR39 => {
                if hand.contains_suit(Suits::Wizard) { 
                    0 
                } else { 
                    -40 
                }
            },
            Cards::FR53 => {
                hand.cards.iter()
                    .find(|c| c.name == self.name && c.id != self.id)
                    .map_or(0, |c| c.penalty_score(hand))
            }
            _ => 0
        }
    }

    fn clears_penalty(&self, card: &Card) -> bool {
        match self.id {
            Cards::FR01 => {
                card.suit == Suits::Flood
            },
            Cards::FR02 => {
                card.suit == Suits::Weather
            },
            Cards::FR27 => {
                card.suit == Suits::Beast
            },
            Cards::FR50 => {
                true
            },
            _ => false
        }
    }

    fn blanks(&self, card: &Card, hand: &Hand, origin: Cards) -> bool {
        match self.id {
            Cards::FR08 => {
                (card.suit == Suits::Army && !hand.is_army_cleared_from_penalty(self))
                || (card.suit == Suits::Land && card.name != "Mountain")
                || (card.suit == Suits::Flame && card.name != "Lightning")
            },
            Cards::FR11 => {
                card.suit == Suits::Flame && card.name != "Lightning"
            },
            Cards::FR12 => {
                card.suit == Suits::Flood
            },
            Cards::FR16 => {
                !(
                    card.suit == Suits::Flame 
                    || card.suit == Suits::Wizard 
                    || card.suit == Suits::Weather 
                    || card.suit == Suits::Weapon 
                    || card.suit == Suits::Artifact 
                    || card.suit == Suits::Wild 
                    || card.name == "Mountain" 
                    || card.name == "Great Flood" 
                    || card.name == "Island" 
                    || card.name == "Unicorn" 
                    || card.name == "Dragon"
                )
            },
            Cards::FR37 => {
                (card.suit == Suits::Army && !hand.is_army_cleared_from_penalty(self)) 
                || card.suit == Suits::Leader 
                || (card.suit == Suits::Beast && origin != Cards::FR37)
            },
            Cards::FR53 => {
                hand.cards.iter()
                    .find(|c| c.name == self.name && c.id != self.id)
                    .is_some_and(|c| c.blanks(card, hand, Cards::FR53))
            }
            _ => false
        }
    }

    fn blanked_if(&self, hand: &Hand) -> bool {
        match self.id {
            Cards::FR13 => {
                !hand.contains_suit(Suits::Flame)
            },
            Cards::FR41 => {
                !hand.contains_suit(Suits::Flood)
            },
            Cards::FR45 => {
                (!hand.contains_suit(Suits::Army) && !hand.is_army_cleared_from_penalty(self)) || hand.contains_suit(Suits::Weather)
            },
            Cards::FR53 => {
                hand.cards.iter()
                    .find(|c| c.name == self.name && c.id != self.id)
                    .is_some_and(|c| c.blanked_if(hand))
            }
            _ => false
        }
    }

    fn related_suits(&self) -> &'static [Suits] {
        match self.id {
            Cards::FR01 => &[Suits::Flood],
            Cards::FR02 => &[Suits::Weather],
            Cards::FR03 => &[Suits::Wizard],
            Cards::FR04 => &[Suits::Beast],
            Cards::FR05 => &[Suits::Land],
            Cards::FR06 => &[Suits::Weapon, Suits::Flood, Suits::Flame, Suits::Land, Suits::Weather],
            Cards::FR07 => &[Suits::Army, Suits::Flame],
            Cards::FR08 => &[Suits::Army, Suits::Land, Suits::Flame],
            Cards::FR09 => &[Suits::Flood, Suits::Flame],
            Cards::FR10 => &[Suits::Flood],
            Cards::FR11 => &[Suits::Flood, Suits::Flame],
            Cards::FR12 => &[Suits::Leader, Suits::Beast, Suits::Flame, Suits::Army, Suits::Flood],
            Cards::FR13 => &[Suits::Flame],
            Cards::FR15 => &[Suits::Weather],
            Cards::FR16 => &ALL_SUITS,
            Cards::FR17 => &[Suits::Wizard],
            Cards::FR18 => &[Suits::Weapon, Suits::Artifact],
            Cards::FR20 => &[Suits::Flame],
            Cards::FR21 => &[Suits::Leader],
            Cards::FR22 => &[Suits::Weather],
            Cards::FR23 => &[Suits::Land],
            Cards::FR24 => &[Suits::Army],
            Cards::FR25 => &[Suits::Land, Suits::Army],
            Cards::FR26 => &ALL_SUITS,
            Cards::FR27 => &[Suits::Beast],
            Cards::FR28 => &[Suits::Army, Suits::Leader, Suits::Wizard, Suits::Beast],
            Cards::FR29 => &[Suits::Leader, Suits::Wizard],
            Cards::FR30 => &[Suits::Land, Suits::Weather, Suits::Flood, Suits::Flame],
            Cards::FR31 => &[Suits::Army],
            Cards::FR32 => &[Suits::Army],
            Cards::FR33 => &[Suits::Army, Suits::Wizard, Suits::Leader],
            Cards::FR34 => &[Suits::Army],
            Cards::FR35 => &[Suits::Army, Suits::Leader],
            Cards::FR37 => &[Suits::Army, Suits::Leader, Suits::Beast],
            Cards::FR38 => &[Suits::Leader, Suits::Wizard],
            Cards::FR39 => &[Suits::Wizard],
            Cards::FR41 => &[Suits::Army, Suits::Flood],
            Cards::FR42 => &[Suits::Wizard],
            Cards::FR43 => &[Suits::Leader],
            Cards::FR45 => &[Suits::Army, Suits::Weather],
            Cards::FR46 => &[Suits::Leader],
            Cards::FR48 => &ALL_SUITS,
            Cards::FR51 => &[Suits::Artifact, Suits::Leader, Suits::Wizard, Suits::Weapon, Suits::Beast],
            Cards::FR52 => &[Suits::Army, Suits::Land, Suits::Weather, Suits::Flood, Suits::Flame],
            _ => &[]
        }
    }

    fn related_cards(&self) -> &'static [Cards] {
        match self.id {
            Cards::FR01 => &[Cards::FR13, Cards::FR16],
            Cards::FR02 => &[Cards::FR24, Cards::FR39],
            Cards::FR03 => &[Cards::FR22],
            Cards::FR05 => &[Cards::FR01, Cards::FR19],
            Cards::FR09 => &[Cards::FR19],
            Cards::FR12 => &[Cards::FR12, Cards::FR08, Cards::FR11],
            Cards::FR15 => &[Cards::FR01, Cards::FR08, Cards::FR09, Cards::FR36, Cards::FR39],
            Cards::FR17 => &[Cards::FR49, Cards::FR03],
            Cards::FR18 => &[Cards::FR11],
            Cards::FR20 => &[Cards::FR32],
            Cards::FR32 => &[Cards::FR31],
            Cards::FR33 => &[Cards::FR33, Cards::FR35, Cards::FR32, Cards::FR30],
            Cards::FR37 => &[Cards::FR07],
            Cards::FR41 => &[Cards::FR46],
            Cards::FR44 => &[Cards::FR22, Cards::FR34, Cards::FR27],
            Cards::FR45 => &[Cards::FR43],
            _ => &[]
        }
    }
}

static ACTION_ORDER: [Cards;6] = [Cards::FR28, Cards::FR53, Cards::FR52, Cards::FR51, Cards::FR49, Cards::FR09];

#[derive(Clone, Copy)]
pub enum Actions {
    FR09(Cards),
    FR49(Cards, Suits),
    FR51(Cards),
    FR52(Cards),
    FR53(Cards),
}

static ALL_ACTION_CARDS: [Cards;5] = [
    Cards::FR09,
    Cards::FR49,
    Cards::FR51,
    Cards::FR52,
    Cards::FR53
];

impl From<&str> for Actions {
    fn from(value: &str) -> Self {
        let mut parts: Vec<&str> = value.split(':').collect();
        while parts.len() < 3 {
            parts.push("");
        }
        match parts[0] {
            "FR09" => Actions::FR09(parts[1].into()),
            "FR49" => Actions::FR49(parts[1].into(), parts[2].into()),
            "FR51" => Actions::FR51(parts[1].into()),
            "FR52" => Actions::FR52(parts[1].into()),
            "FR53" => Actions::FR53(parts[1].into()),
            _ => Actions::FR09(parts[1].into())
        }
    }
}

impl Actions {
    pub fn to_card(&self) -> Cards {
        match self {
            Actions::FR09(_) => Cards::FR09,
            Actions::FR49(_, _) => Cards::FR49,
            Actions::FR51(_) => Cards::FR51,
            Actions::FR52(_) => Cards::FR52,
            Actions::FR53(_) => Cards::FR53,
        }
    }
}

impl Display for Actions {
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        match self {
            Actions::FR09(card) => write!(f, "FR09:{card}"),
            Actions::FR49(card, suit) => write!(f, "FR09:{card}:{suit}"),
            Actions::FR51(card) => write!(f, "FR51:{card}"),
            Actions::FR52(card) => write!(f, "FR52:{card}"),
            Actions::FR53(card) => write!(f, "FR53:{card}"),
        }
    }
}

#[derive(Serialize)]
pub struct ScoreDetails {
    id: Cards,
    suit: Suits,
    name: &'static str,
    strength: i32,
    bonus: i32,
    penalty: i32,
    blanked: bool
}

#[derive(Clone)]
pub struct Hand {
    pub cards: Vec<Card>
}

impl Hand {
    pub fn parse(cards: Vec<&str>) -> Hand {
        Hand::new(&cards.into_iter().map(Cards::from).collect::<Vec<Cards>>())
    }

    pub fn new(cards: &[Cards]) -> Hand {
        Hand {
            cards: cards.iter().map(|c| get_card_by_id(*c)).collect()
        }
    }

    fn contains(&self, name: &'static str, allow_blanked: bool) -> bool {
        self.cards
            .iter()
            .any(|card| (allow_blanked || !card.blanked) && card.name == name)
    }

    fn contains_suit(&self, suit: Suits) -> bool {
        self.non_blanked_cards().into_iter().any(|card| card.suit == suit)
    }

    fn count_suit(&self, suit: Suits) -> i32 {
        self.non_blanked_cards().into_iter().filter(|card| card.suit == suit).count() as i32
    }

    fn count_suit_excluding(&self, suit: Suits, id: Cards) -> i32 {
        self.non_blanked_cards().into_iter().filter(|card| card.suit == suit && card.id != id).count() as i32
    }

    fn non_blanked_cards(&self) -> Vec<&Card> {
        self.cards.iter().filter(|card| !card.blanked).collect()
    }

    fn is_army_cleared_from_penalty(&self, card: &Card) -> bool {
        // FR25, CH19: Rangers: CLEARS the word Army from all Penalties
        // FR41: Warship: CLEARS the word Army from all Penalties of all Floods
        self.contains("Rangers", true) || (card.suit == Suits::Flood && self.contains("Warship", true))
    }

    fn reset(&mut self) -> &mut Hand {
        self.cards = self.cards.iter().map(|c| get_card_by_id(c.id)).collect();
        self
    }

    pub fn validate(&self, actions: &[Actions]) -> Result<(), Vec<&'static str>> {
        let mut errors: Vec<&'static str> = actions.iter().filter_map(|a| match a {
            Actions::FR09(card) => if [Suits::Flame, Suits::Flame].contains(&get_card_by_id(*card).suit) {
                None
            } else {
                Some("island only works on flame or flood")
            },
            Actions::FR49(card, suit) => if *card != Cards::FR49 && get_card_by_id(*card).suit != *suit {
                None
            } else {
                Some("book of changes cannot change itself")
            },
            Actions::FR51(card) => if [Suits::Artifact, Suits::Leader, Suits::Wizard, Suits::Weapon, Suits::Beast].contains(&get_card_by_id(*card).suit) {
                None
            } else {
                Some("shapeshifter can only impersonate artifacts, leaders, wizards, weapons or beasts")
            },
            Actions::FR52(card) => if [Suits::Army, Suits::Land, Suits::Weather, Suits::Flood, Suits::Flame].contains(&get_card_by_id(*card).suit) {
                None
            } else {
                Some("mirage can only impersonate armys, lands, weathers, floods or flames")
            },
            Actions::FR53(card) => if self.cards.iter().any(|c| c.id == *card) {
                None
            } else {
                Some("doppelgänger can only impersonate a card in your hand")
            },
        }).collect();
        let has_necro = self.cards.iter().any(|c| c.id == Cards::FR28);
        if self.cards.len() > 7 && (self.cards.len() > 8 || !has_necro) {
            if has_necro {
                errors.push("you can only have 8 cards in your hand")
            } else {
                errors.push("you can only have 7 cards in your hand")
            }
        }
        if errors.is_empty() {
            Result::Ok(())
        } else {
            Result::Err(errors)
        }
    }

    fn perform_card_actions(&mut self, actions: Vec<Actions>) -> &mut Hand {
        ACTION_ORDER.into_iter()
            .filter_map(|action_card| actions.iter()
                .find(|a| action_card == a.to_card())
                .map(|action| (action_card, action)))
            .for_each(|action| match action.1 {
                Actions::FR09(id) => {
                    if let Some(card) = self.cards.iter_mut().find(|c| c.id == *id) {
                        card.penalty = false;
                    }
                },
                Actions::FR49(id, suit) => {
                    if let Some(card) = self.cards.iter_mut().find(|c| c.id == *id) {
                        card.suit = *suit;
                    }
                },
                Actions::FR51(id) |
                Actions::FR52(id) => {
                    if let Some(card) = self.cards.iter_mut().find(|c| c.id == action.0) {
                        let copy_card = get_card_by_id(*id);
                        card.name = copy_card.name;
                        card.suit = copy_card.suit;
                    }
                },
                Actions::FR53(id) => {
                    if let Some(card) = self.cards.iter_mut().find(|c| c.id == action.0) {
                        let copy_card = get_card_by_id(*id);
                        card.name = copy_card.name;
                        card.suit = copy_card.suit;
                        card.strength = copy_card.strength;
                    }
                }
            }
        );
        self
    }

    fn clear_penalties(&mut self) -> &mut Hand {
        for card_a in self.cards.clone() {
            for card_b in &mut self.cards {
                if !card_b.penalty {
                    continue;
                }
                if card_a.clears_penalty(card_b) {
                    card_b.penalty = false;
                }
            }
        }
        self
    }

    fn card_blanked(&self, card: &Card, stack: &Vec<&Card>) -> bool {
        let mut blankers: Vec<&Card> = vec![];
        for by in self.non_blanked_cards() {
            if !by.penalty {
                continue;
            }
            if by.blanks(card, self, by.id) {
                blankers.push(by);
            }
        }
        if blankers.is_empty() {
            return false;
        }
        let mut effective_blankers: Vec<&Card> = vec![];
        for by in blankers {
            if card.blanks(by, self, by.id) || stack.contains(&by) {
                return true;
            }
            effective_blankers.push(by);
        }
        for by in effective_blankers {
            let mut new_stack = stack.clone();
            new_stack.push(by);
            if !self.card_blanked(by, &new_stack) {
                return true;
            }
        }
        false
    }

    fn apply_blanking(&mut self) -> &mut Hand {
        let mut blanked: Vec<Cards> = vec![];
        for i in 0..self.cards.len() {
            if self.card_blanked(&self.cards[i], &vec![&self.cards[i]]) {
                blanked.push(self.cards[i].id);
            }
        }
        for i in 0..self.cards.len() {
            if blanked.contains(&self.cards[i].id) {
                self.cards[i].blanked = true;
            }
        }
        self.cards.sort_by(|a, b| (a.id as i32).cmp(&(b.id as i32)));
        loop {
            let mut card_blanked = false;
            for i in 0..self.cards.len() {
                if self.cards[i].blanked {
                    continue;
                }
                if self.cards[i].penalty && self.cards[i].blanked_if(self) {
                    self.cards[i].blanked = true;
                    card_blanked = true;
                }
            }
            if !card_blanked {
                break;
            }
        }
        self
    }

    pub fn score(&mut self, actions: Vec<Actions>) -> (i32, Vec<ScoreDetails>) {
        self.reset()
            .perform_card_actions(actions)
            .clear_penalties()
            .apply_blanking();
        let details: Vec<ScoreDetails> = self.cards.iter()
            .map(|c| ScoreDetails {
                id: c.id,
                suit: c.suit,
                name: c.name,
                strength: c.strength,
                bonus: c.bonus_score(self),
                penalty: if c.penalty { c.penalty_score(self) } else { 0 },
                blanked: c.blanked
            }).collect();
        (details.iter()
            .filter(|c| !c.blanked)
            .map(|c| c.strength + c.bonus + c.penalty).sum(), details)
    }

    pub fn suggest_actions(&self) -> Vec<Actions> {
        let card_ids: Vec<Cards> = self.cards.iter().map(|c| c.id).collect();
        let mut action_cards: Vec<Cards> = ALL_ACTION_CARDS.into_iter()
            .filter(|a| card_ids.contains(a))
            .collect();

        if action_cards.is_empty() {
            return vec![];
        }        

        let rel_suits = self.cards.iter()
            .fold(HashSet::new(), |v, c| {
                v.union(&HashSet::from_iter(c.related_suits().iter().copied())).copied()
                    .collect()
            });
        let rel_cards = self.cards.iter()
            .fold(HashSet::new(), |v, c| {
                v.union(&HashSet::from_iter(c.related_cards().iter().copied())).copied()
                    .collect()
            });

        action_cards.reverse();

        let mut actions: Vec<Actions> = vec![];

        for card in action_cards {
            let possibilities: Vec<Actions> = match card {
                Cards::FR09 => self.cards.iter()
                    .filter(|c| c.penalty && [Suits::Flood, Suits::Flame].contains(&c.suit))
                    .map(|c| Actions::FR09(c.id))
                    .collect(),
                Cards::FR49 => self.cards.iter()
                    .filter(|c| c.id != Cards::FR49)
                    .map(|c| rel_suits.iter()
                        .filter(|s| **s != c.suit)
                        .map(|s| (c.id, *s))
                        .collect::<Vec<(Cards, Suits)>>()
                    ).collect::<Vec<Vec<(Cards, Suits)>>>()
                    .concat()
                    .iter().map(|(c, s)| Actions::FR49(*c, *s))
                    .collect(),
                Cards::FR51 => rel_cards.iter()
                    .filter(|c| [Suits::Artifact, Suits::Leader, Suits::Wizard, Suits::Weapon, Suits::Beast].contains(&get_card_by_id(**c).suit))
                    .map(|c| Actions::FR51(*c))
                    .collect(),
                Cards::FR52 => rel_cards.iter()
                    .filter(|c| [Suits::Army, Suits::Land, Suits::Weather, Suits::Flood, Suits::Flame].contains(&get_card_by_id(**c).suit))
                    .map(|c| Actions::FR52(*c))
                    .collect(),
                Cards::FR53 => self.cards.iter()
                    .filter(|c| c.id != Cards::FR53)
                    .map(|c| Actions::FR53(c.id))
                    .collect(),
                _ => vec![]
            };

            let action = possibilities.into_iter()
                .map(|a| (Some(a), self.clone().score(vec![a]).0))
                .fold((None, self.clone().score(vec![]).0), |a, b| if b.1 > a.1 { b } else { a });

            if let Some(a) = action.0 { actions.push(a) }
        }

        actions
    }
}