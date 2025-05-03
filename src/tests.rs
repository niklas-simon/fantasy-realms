use serde::Serialize;

#[derive(Serialize)]
pub struct Test {
    pub hand: &'static str,
    pub message: &'static str,
    pub expected: i32
}

pub static TESTS: [Test;34] = [
    Test {
        hand: "FR12,FR08,FR22+",
        expected: 35,
        message: ""
    },
    Test {
        hand: "FR13,FR24,FR45+",
        expected: 50,
        message: ""
    },
    Test {
        hand: "FR17,FR13,FR24,FR45+",
        expected: 44,
        message: ""
    },
    Test {
        hand: "FR21,FR24,FR25,FR31,FR32,FR43,FR46+",
        expected: 265,
        message: ""
    },
    Test {
        hand: "FR06,FR07,FR08,FR09,FR10,FR11,FR26+",
        expected: 326,
        message: ""
    },
    Test {
        hand: "FR18,FR22,FR31,FR32,FR43,FR46,FR47+",
        expected: 351,
        message: "Max score without special cards?"
    },
    Test {
        hand: "FR01,FR08,FR13,FR14,FR15,FR16,FR52+FR52:FR11",
        expected: 260,
        message: "Rulebook example I"
    },
    Test {
        hand: "FR03,FR17,FR32,FR43,FR46,FR47,FR49+FR49:FR47:Wizard",
        expected: 380,
        message: "Rulebook example II"
    },
    Test {
        hand: "FR03,FR17,FR28,FR38,FR43,FR46,FR47,FR49+FR49:FR03:Leader",
        expected: 397,
        message: "Best hand ever?"
    },
    Test {
        hand: "FR02,FR03,FR05,FR17,FR26,FR28,FR47,FR49+FR49:FR17:Land",
        expected: 388,
        message: "Second best"
    },
    Test {
        hand: "FR03,FR17,FR28,FR32,FR43,FR46,FR47,FR49+FR49:FR03:Army",
        expected: 388,
        message: "Second best"
    },
    Test {
        hand: "FR28,FR29,FR31,FR32,FR34,FR35,FR51,FR53+FR51:FR31,FR53:FR29",
        expected: -74,
        message: "Worst hand ever?"
    },
    Test {
        hand: "FR37,FR53+FR53:FR37",
        expected: 0,
        message: "2 Basilisks should blank eachother"
    },
    Test {
        hand: "FR24,FR53+FR53:FR24",
        expected: 26,
        message: "2 Dwarvish Infantries should penalty eachother"
    },
    Test {
        hand: "FR09,FR12,FR16,FR37+FR09:FR16",
        expected: 95,
        message: "Island can be used even when blanked"
    },
    Test {
        hand: "FR10,FR53+FR53:FR10",
        expected: 23,
        message: "Elementals count their Doppelgänger"
    },
    Test {
        hand: "FR26,FR27,FR30,FR36,FR38,FR39,FR40+",
        expected: 193,
        message: "Collector can score multiple sets"
    },
    Test {
        hand: "FR26,FR46,FR47,FR51,FR53+FR51:FR46,FR53:FR46",
        expected: 20,
        message: "Collector does not score duplicated cards"
    },
    Test {
        hand: "FR22,FR31,FR36,FR43,FR44,FR46,FR47+",
        expected: 206,
        message: "Gem of Order can score multiple sets"
    },
    Test {
        hand: "FR46,FR47,FR02,FR05,FR25,FR32+",
        expected: 105,
        message: "Gem of Order can score multiple identical sets"
    },
    Test {
        hand: "FR16,FR49,FR11,FR12+FR49:FR12:flood",
        expected: 11,
        message: "Blanking I"
    },
    Test {
        hand: "FR12,FR08,FR16,FR49+FR49:FR12:beast",
        expected: 3,
        message: "Blanking II"
    },
    Test {
        hand: "FR49,FR41,FR37,FR21+FR49:FR37:flood",
        expected: 73,
        message: "Blanking III"
    },
    Test {
        hand: "FR49,FR41,FR24,FR22+FR49:FR24:flood",
        expected: 56,
        message: "Blanking IV"
    },
    Test {
        hand: "FR49,FR41,FR06,FR08,FR22+FR49:FR08:wizard",
        expected: 82,
        message: "Blanking V"
    },
    Test {
        hand: "FR08,FR12,FR16+",
        expected: 65,
        message: "Blanking cycle (base case) - Rulebook Q&A"
    },
    Test {
        hand: "FR02,FR08,FR12,FR16+",
        expected: 62,
        message: "Blanking cycle (with cavern) - Rulebook Q&A"
    },
    Test {
        hand: "FR08,FR12,FR16,FR49+FR49:FR12:beast",
        expected: 3,
        message: "Blanking cycle (with book changing Blizzard to beast)"
    },
    Test {
        hand: "FR02,FR08,FR12,FR16,FR49+FR49:FR12:beast",
        expected: 9,
        message: "Blanking cycle (with cavern and book)"
    },
    Test {
        hand: "FR49,FR41,FR45,FR23,FR15+FR49:FR45:flood",
        expected: 24,
        message: "War Dirigible and Warship are blanked"
    },
    Test {
        hand: "FR49,FR41,FR45+FR49:FR45:flood",
        expected: 61,
        message: "War Dirigible does not need Army when Army cleared from penalty"
    },
    Test {
        hand: "FR49,FR45,FR25+FR49:FR25:land",
        expected: 53,
        message: "War Dirigible does not need Army when Army cleared from penalty"
    },
    Test {
        hand: "FR21,FR45,FR13+",
        expected: 47,
        message: "War Dirigible + Smoke"
    },
    Test {
        hand: "FR21,FR13,FR45+",
        expected: 47,
        message: "Smoke + War Dirigible"
    }
];