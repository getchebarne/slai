use pyo3::prelude::*;

use super::macros::mirror_enum;

use crate::effect::RelicExclusion;
use crate::game::GameState;
use crate::types::RelicName;
use crate::types::RelicTier;

use super::effect::PyEffect;
use super::effect::snapshot_effects;
use super::identity_hash;

mirror_enum!(PyRelicName from RelicName, "RelicName", {
    RingOfTheSnake, Akabeko, Anchor, BagOfMarbles, BagOfPreparation, BloodVial, BronzeScales, Kunai,
    MarkOfTheBloom, NinjaScroll, OddlySmoothStone, Shuriken, ThreadAndNeedle, TwistedFunnel, Vajra,
    Circlet, GoldenIdol, Lantern, ClockworkSouvenir, GremlinVisage, RedMask, Nunchaku, InkBottle,
    LetterOpener, OrnamentalFan, BirdFacedUrn, MummifiedHand, OrangePellets, StrangeSpoon,
    ChemicalX, ArtOfWar, Orichalcum, Pocketwatch, StoneCalendar, Abacus, Sundial,
    WhiteBeastStatue, DollysMirror, LeesWaffle, HappyFlower, IncenseBurner, MercuryHourglass,
    HornCleat, CaptainsWheel, Calipers, IceCream, SneckoSkull, Ginger, Turnip, Tingsha,
    ToughBandages, GremlinHorn, TheSpecimen, LizardTail, Boot, Torii, TungstenRod, HandDrill,
    StrikeDummy, PaperKrane, CentennialPuzzle, MealTicket, MawBank, JuzuBracelet, TinyChest,
    EternalFeather, AncientTeaSet, RegalPillow, MeatOnTheBone, Omamori, DarkstonePeriapt,
    CeramicFish, EggFrozen, EggMolten, EggToxic, ToyOrnithopter, SmilingMask, DeadBranch,
    DuVuDoll, Pantograph, SlingOfCourage, Strawberry, Pear, Mango, OldCoin, PotionBelt,
    WarPaint, Whetstone, EmptyCage, PandorasBox, PenNib, FossilizedHelix, PreservedInsect,
    UnceasingTop, BlueCandle, MedicalKit, SpiritPoop, WarpedTongs, CultistHeadpiece,
    FaceOfCleric, NlothsHungryFace, SsserpentHead, OddMushroom, PhilosopherStone,
    CoffeeDripper, FusionHammer, Sozu, CursedKey, BustedCrown, SlaversCollar, Ectoplasm,
    VelvetChoker, WristBlade, HoveringKite, DreamCatcher, Cauldron, MembershipCard, TheCourier,
    GamblingChip, BottledFlame, BottledLightning, BottledTornado, Matryoshka, Orrery, Toolbox,
    SneckoEye, Astrolabe, CallingBell, TinyHouse, BlackStar, Girya, PeacePipe, Shovel,
    WingBoots, QuestionCard, SingingBowl, PrayerWheel, RunicPyramid, RingOfTheSerpent,
    SacredBark, NeowsLament, Necronomicon, Enchiridion, NilrysCodex, MutagenicStrength,
    NlothsGift, BloodyIdol, FrozenEye, RunicDome,
});

mirror_enum!(PyRelicTier from RelicTier, "RelicTier", {
    Starter, Common, Uncommon, Rare, Boss, Shop, Special,
});

mirror_enum!(PyRelicExclusion from RelicExclusion, "RelicExclusion", {
    Unfiltered, Screenless, NonCampfire,
});

#[pyclass(eq, hash, frozen, get_all, name = "Relic", module = "slai._slai")]
#[derive(Debug, PartialEq, Eq, Hash)]
pub struct PyRelic {
    pub id: usize,
    pub name: PyRelicName,
    pub tier: PyRelicTier,
    pub counter: i16,
    pub counter_reset: i16,
    pub used_up: bool,
    pub effects_combat_start: Vec<PyEffect>,
    pub effects_turn_start: Vec<PyEffect>,
    pub effects_turn_end: Vec<PyEffect>,
    pub effects_combat_end: Vec<PyEffect>,
    pub effects_pickup: Vec<PyEffect>,
    pub effects_rest: Vec<PyEffect>,
    pub effects_counter: Vec<PyEffect>,
    pub price: Option<u16>, // While the Shop offers it
    identity_hash: u64,     // Hash of every field but the id; private: no struct update elsewhere
}

pub(crate) fn snapshot_relic(state: &GameState, id: usize) -> PyRelic {
    let entity = &state.entities[id];
    let py_relic = PyRelic {
        id: 0,
        name: entity.relic_name.into(),
        tier: entity.relic_tier.into(),
        counter: entity.relic_counter,
        counter_reset: entity.relic_counter_reset,
        used_up: entity.relic_used_up,
        effects_combat_start: snapshot_effects(
            state,
            &entity.relic_effects_combat_start[..entity.relic_effects_combat_start_len as usize],
            None,
        ),
        effects_turn_start: snapshot_effects(
            state,
            &entity.relic_effects_turn_start[..entity.relic_effects_turn_start_len as usize],
            None,
        ),
        effects_turn_end: snapshot_effects(
            state,
            &entity.relic_effects_turn_end[..entity.relic_effects_turn_end_len as usize],
            None,
        ),
        effects_combat_end: snapshot_effects(
            state,
            &entity.relic_effects_combat_end[..entity.relic_effects_combat_end_len as usize],
            None,
        ),
        effects_pickup: snapshot_effects(
            state,
            &entity.relic_effects_on_pickup[..entity.relic_effects_on_pickup_len as usize],
            None,
        ),
        effects_rest: snapshot_effects(
            state,
            &entity.relic_effects_on_rest[..entity.relic_effects_on_rest_len as usize],
            None,
        ),
        effects_counter: snapshot_effects(
            state,
            &entity.relic_effects_counter[..entity.relic_effects_counter_len as usize],
            None,
        ),
        price: entity.price,
        identity_hash: 0,
    };

    // The hash is taken before the id is set, so it leaves the id out
    PyRelic {
        id,
        identity_hash: identity_hash(&py_relic),
        ..py_relic
    }
}
