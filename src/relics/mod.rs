mod abacus;
mod akabeko;
mod anchor;
mod ancient_tea_set;
mod art_of_war;
mod astrolabe;
mod bag_of_marbles;
mod bag_of_preparation;
mod bird_faced_urn;
mod black_star;
mod blood_vial;
mod bloody_idol;
mod blue_candle;
mod boot;
mod bottled_flame;
mod bottled_lightning;
mod bottled_tornado;
mod bronze_scales;
mod busted_crown;
mod calipers;
mod calling_bell;
mod captains_wheel;
mod cauldron;
mod centennial_puzzle;
mod ceramic_fish;
mod chemical_x;
mod circlet;
mod clockwork_souvenir;
mod coffee_dripper;
mod cultist_headpiece;
mod cursed_key;
mod darkstone_periapt;
mod dead_branch;
mod dollys_mirror;
mod dream_catcher;
mod du_vu_doll;
mod ectoplasm;
mod egg_frozen;
mod egg_molten;
mod egg_toxic;
mod empty_cage;
mod enchiridion;
mod eternal_feather;
mod face_of_cleric;
mod fossilized_helix;
mod frozen_eye;
mod fusion_hammer;
mod gambling_chip;
mod ginger;
mod girya;
mod golden_idol;
mod gremlin_horn;
mod gremlin_visage;
mod hand_drill;
mod happy_flower;
mod horn_cleat;
mod hovering_kite;
mod ice_cream;
mod incense_burner;
mod ink_bottle;
mod juzu_bracelet;
mod kunai;
mod lantern;
mod lees_waffle;
mod letter_opener;
mod lizard_tail;
mod mango;
mod mark_of_the_bloom;
mod matryoshka;
mod maw_bank;
mod meal_ticket;
mod meat_on_the_bone;
mod medical_kit;
mod membership_card;
mod mercury_hourglass;
mod mummified_hand;
mod mutagenic_strength;
mod necronomicon;
mod neows_lament;
mod nilrys_codex;
mod ninja_scroll;
mod nloths_gift;
mod nloths_hungry_face;
mod nunchaku;
mod odd_mushroom;
mod oddly_smooth_stone;
mod old_coin;
mod omamori;
mod orange_pellets;
mod orichalcum;
mod ornamental_fan;
mod orrery;
mod pandoras_box;
mod pantograph;
mod paper_krane;
mod peace_pipe;
mod pear;
mod pen_nib;
mod philosopher_stone;
mod pocketwatch;
mod potion_belt;
mod prayer_wheel;
mod preserved_insect;
mod question_card;
mod red_mask;
mod regal_pillow;
mod ring_of_the_serpent;
mod ring_of_the_snake;
mod runic_dome;
mod runic_pyramid;
mod sacred_bark;
mod shovel;
mod shuriken;
mod singing_bowl;
mod slavers_collar;
mod sling_of_courage;
mod smiling_mask;
mod snecko_eye;
mod snecko_skull;
mod sozu;
mod spirit_poop;
mod ssserpent_head;
mod stone_calendar;
mod strange_spoon;
mod strawberry;
mod strike_dummy;
mod sundial;
mod the_courier;
mod the_specimen;
mod thread_and_needle;
mod tingsha;
mod tiny_chest;
mod tiny_house;
mod toolbox;
mod torii;
mod tough_bandages;
mod toy_ornithopter;
mod tungsten_rod;
mod turnip;
mod twisted_funnel;
mod unceasing_top;
mod vajra;
mod velvet_choker;
mod war_paint;
mod warped_tongs;
mod whetstone;
mod white_beast_statue;
mod wing_boots;
mod wrist_blade;

use strum::EnumCount;

use crate::consts::MAX_EFFECTS_PER_RELIC_COMBAT_END;
use crate::consts::MAX_EFFECTS_PER_RELIC_COMBAT_START;
use crate::consts::MAX_EFFECTS_PER_RELIC_COUNTER;
use crate::consts::MAX_EFFECTS_PER_RELIC_ON_PICKUP;
use crate::consts::MAX_EFFECTS_PER_RELIC_ON_REST;
use crate::consts::MAX_EFFECTS_PER_RELIC_TURN_END;
use crate::consts::MAX_EFFECTS_PER_RELIC_TURN_START;
use crate::effect::EffectTemplate;
use crate::effect::effects_from_templates;
use crate::entity::ENTITY_ZERO;
use crate::entity::Entity;
use crate::entity::EntityKind;
use crate::types::CardKind;
use crate::types::RelicName;
use crate::types::RelicTier;

// Totality relies on the len == COUNT and no-duplicate asserts below
const fn build_relic_template_by_name() -> [&'static RelicTemplate; RelicName::COUNT] {
    let mut buf = [ALL_RELICS[0]; RelicName::COUNT];
    let mut idx = 0;
    while idx < ALL_RELICS.len() {
        buf[ALL_RELICS[idx].name as usize] = ALL_RELICS[idx];
        idx += 1;
    }
    buf
}

static RELIC_TEMPLATE_BY_NAME: [&'static RelicTemplate; RelicName::COUNT] =
    build_relic_template_by_name();

pub fn relic_template(name: RelicName) -> &'static RelicTemplate {
    RELIC_TEMPLATE_BY_NAME[name as usize]
}

pub fn get_relic(name: RelicName) -> Entity {
    instance_relic_from_template(RELIC_TEMPLATE_BY_NAME[name as usize])
}

// Bump a Relic's counter; at its reset threshold zero it and report that it fired
pub fn trigger_relic_counter(relic: &mut Entity) -> bool {
    relic.relic_counter += 1;

    // Reset if needed
    if relic.relic_counter >= relic.relic_counter_reset {
        relic.relic_counter = 0;
        return true;
    }
    false
}

// Frozen / Molten / Toxic Egg: Cards of the matching kind are obtained upgraded
pub fn egg_upgrades_kind(kind: CardKind, id_relics: &[Option<usize>; RelicName::COUNT]) -> bool {
    let egg = match kind {
        CardKind::Power => RelicName::EggFrozen,
        CardKind::Attack => RelicName::EggMolten,
        CardKind::Skill => RelicName::EggToxic,
        _ => return false,
    };
    id_relics[egg as usize].is_some()
}

// Per-turn Relic counters; reset at the Character's turn start
pub const RELIC_COUNTERS_PER_TURN: &[RelicName] = &[
    RelicName::Kunai,
    RelicName::Shuriken,
    RelicName::OrnamentalFan,
    RelicName::LetterOpener,
    RelicName::ArtOfWar,
    RelicName::HoveringKite,
    RelicName::Necronomicon,
    RelicName::Pocketwatch,
    RelicName::VelvetChoker,
];

// Front-queued combat-start relics: run before the turn-1 draw, newest pickup first
pub const RELICS_COMBAT_START_TOP: &[RelicName] = &[
    RelicName::Akabeko,
    RelicName::BloodVial,
    RelicName::BronzeScales,
    RelicName::ClockworkSouvenir,
    RelicName::Lantern,
    RelicName::MutagenicStrength,
    RelicName::OddlySmoothStone,
    RelicName::ThreadAndNeedle,
    RelicName::Vajra,
];

// First combat-start relics: ahead of the innate overflow draw and the front-queued relics
pub const RELICS_COMBAT_START_FIRST: &[RelicName] = &[RelicName::Enchiridion, RelicName::SneckoEye];

// Pre-draw combat-start relics: after the turn-1 energy, before the draw
pub const RELICS_COMBAT_START_PRE_DRAW: &[RelicName] =
    &[RelicName::NinjaScroll, RelicName::Toolbox];

// Post-draw turn-start relics: after the draw and every back-queued combat-start relic
pub const RELICS_TURN_START_POST_DRAW: &[RelicName] =
    &[RelicName::GamblingChip, RelicName::WarpedTongs];

// Per-combat Relic counters; reset at combat start
pub const RELIC_COUNTERS_PER_COMBAT: &[RelicName] = &[
    RelicName::StoneCalendar,
    RelicName::HornCleat,
    RelicName::CaptainsWheel,
    RelicName::CentennialPuzzle,
];

// Relic counters and latches that move only in combat; they read 0 between combats
pub const RELIC_COUNTERS_COMBAT_ONLY: &[RelicName] = &[
    RelicName::Kunai,
    RelicName::Shuriken,
    RelicName::OrnamentalFan,
    RelicName::LetterOpener,
    RelicName::Pocketwatch,
    RelicName::VelvetChoker,
    RelicName::StoneCalendar,
    RelicName::HornCleat,
    RelicName::CaptainsWheel,
    RelicName::ArtOfWar,
    RelicName::HoveringKite,
    RelicName::Necronomicon,
    RelicName::CentennialPuzzle,
];

pub const ALL_RELICS: &[&'static RelicTemplate] = &[
    &ring_of_the_snake::RING_OF_THE_SNAKE,
    &abacus::ABACUS,
    &akabeko::AKABEKO,
    &anchor::ANCHOR,
    &ancient_tea_set::ANCIENT_TEA_SET,
    &art_of_war::ART_OF_WAR,
    &bag_of_marbles::BAG_OF_MARBLES,
    &bag_of_preparation::BAG_OF_PREPARATION,
    &bird_faced_urn::BIRD_FACED_URN,
    &blood_vial::BLOOD_VIAL,
    &blue_candle::BLUE_CANDLE,
    &boot::BOOT,
    &bronze_scales::BRONZE_SCALES,
    &calipers::CALIPERS,
    &captains_wheel::CAPTAINS_WHEEL,
    &centennial_puzzle::CENTENNIAL_PUZZLE,
    &ceramic_fish::CERAMIC_FISH,
    &chemical_x::CHEMICAL_X,
    &circlet::CIRCLET,
    &clockwork_souvenir::CLOCKWORK_SOUVENIR,
    &darkstone_periapt::DARKSTONE_PERIAPT,
    &dead_branch::DEAD_BRANCH,
    &dollys_mirror::DOLLYS_MIRROR,
    &du_vu_doll::DU_VU_DOLL,
    &empty_cage::EMPTY_CAGE,
    &eternal_feather::ETERNAL_FEATHER,
    &fossilized_helix::FOSSILIZED_HELIX,
    &egg_frozen::EGG_FROZEN,
    &ginger::GINGER,
    &golden_idol::GOLDEN_IDOL,
    &gremlin_horn::GREMLIN_HORN,
    &gremlin_visage::GREMLIN_VISAGE,
    &hand_drill::HAND_DRILL,
    &happy_flower::HAPPY_FLOWER,
    &horn_cleat::HORN_CLEAT,
    &ice_cream::ICE_CREAM,
    &incense_burner::INCENSE_BURNER,
    &ink_bottle::INK_BOTTLE,
    &juzu_bracelet::JUZU_BRACELET,
    &kunai::KUNAI,
    &lantern::LANTERN,
    &lees_waffle::LEES_WAFFLE,
    &letter_opener::LETTER_OPENER,
    &lizard_tail::LIZARD_TAIL,
    &mango::MANGO,
    &mark_of_the_bloom::MARK_OF_THE_BLOOM,
    &maw_bank::MAW_BANK,
    &meal_ticket::MEAL_TICKET,
    &meat_on_the_bone::MEAT_ON_THE_BONE,
    &medical_kit::MEDICAL_KIT,
    &mercury_hourglass::MERCURY_HOURGLASS,
    &egg_molten::EGG_MOLTEN,
    &mummified_hand::MUMMIFIED_HAND,
    &ninja_scroll::NINJA_SCROLL,
    &nunchaku::NUNCHAKU,
    &oddly_smooth_stone::ODDLY_SMOOTH_STONE,
    &old_coin::OLD_COIN,
    &omamori::OMAMORI,
    &orange_pellets::ORANGE_PELLETS,
    &orichalcum::ORICHALCUM,
    &ornamental_fan::ORNAMENTAL_FAN,
    &pandoras_box::PANDORAS_BOX,
    &pantograph::PANTOGRAPH,
    &paper_krane::PAPER_KRANE,
    &pear::PEAR,
    &pen_nib::PEN_NIB,
    &pocketwatch::POCKETWATCH,
    &potion_belt::POTION_BELT,
    &preserved_insect::PRESERVED_INSECT,
    &red_mask::RED_MASK,
    &regal_pillow::REGAL_PILLOW,
    &shuriken::SHURIKEN,
    &sling_of_courage::SLING_OF_COURAGE,
    &smiling_mask::SMILING_MASK,
    &snecko_skull::SNECKO_SKULL,
    &stone_calendar::STONE_CALENDAR,
    &strange_spoon::STRANGE_SPOON,
    &strawberry::STRAWBERRY,
    &strike_dummy::STRIKE_DUMMY,
    &sundial::SUNDIAL,
    &the_specimen::THE_SPECIMEN,
    &thread_and_needle::THREAD_AND_NEEDLE,
    &tingsha::TINGSHA,
    &tiny_chest::TINY_CHEST,
    &torii::TORII,
    &tough_bandages::TOUGH_BANDAGES,
    &egg_toxic::EGG_TOXIC,
    &toy_ornithopter::TOY_ORNITHOPTER,
    &tungsten_rod::TUNGSTEN_ROD,
    &turnip::TURNIP,
    &twisted_funnel::TWISTED_FUNNEL,
    &unceasing_top::UNCEASING_TOP,
    &vajra::VAJRA,
    &war_paint::WAR_PAINT,
    &whetstone::WHETSTONE,
    &white_beast_statue::WHITE_BEAST_STATUE,
    &spirit_poop::SPIRIT_POOP,
    &warped_tongs::WARPED_TONGS,
    &cultist_headpiece::CULTIST_HEADPIECE,
    &face_of_cleric::FACE_OF_CLERIC,
    &nloths_hungry_face::NLOTHS_HUNGRY_FACE,
    &ssserpent_head::SSSERPENT_HEAD,
    &odd_mushroom::ODD_MUSHROOM,
    &philosopher_stone::PHILOSOPHER_STONE,
    &coffee_dripper::COFFEE_DRIPPER,
    &fusion_hammer::FUSION_HAMMER,
    &sozu::SOZU,
    &cursed_key::CURSED_KEY,
    &busted_crown::BUSTED_CROWN,
    &slavers_collar::SLAVERS_COLLAR,
    &ectoplasm::ECTOPLASM,
    &velvet_choker::VELVET_CHOKER,
    &wrist_blade::WRIST_BLADE,
    &hovering_kite::HOVERING_KITE,
    &dream_catcher::DREAM_CATCHER,
    &cauldron::CAULDRON,
    &membership_card::MEMBERSHIP_CARD,
    &the_courier::THE_COURIER,
    &gambling_chip::GAMBLING_CHIP,
    &bottled_flame::BOTTLED_FLAME,
    &bottled_lightning::BOTTLED_LIGHTNING,
    &bottled_tornado::BOTTLED_TORNADO,
    &matryoshka::MATRYOSHKA,
    &orrery::ORRERY,
    &toolbox::TOOLBOX,
    &snecko_eye::SNECKO_EYE,
    &astrolabe::ASTROLABE,
    &calling_bell::CALLING_BELL,
    &tiny_house::TINY_HOUSE,
    &black_star::BLACK_STAR,
    &girya::GIRYA,
    &peace_pipe::PEACE_PIPE,
    &shovel::SHOVEL,
    &wing_boots::WING_BOOTS,
    &question_card::QUESTION_CARD,
    &singing_bowl::SINGING_BOWL,
    &prayer_wheel::PRAYER_WHEEL,
    &runic_pyramid::RUNIC_PYRAMID,
    &ring_of_the_serpent::RING_OF_THE_SERPENT,
    &sacred_bark::SACRED_BARK,
    &neows_lament::NEOWS_LAMENT,
    &necronomicon::NECRONOMICON,
    &enchiridion::ENCHIRIDION,
    &nilrys_codex::NILRYS_CODEX,
    &mutagenic_strength::MUTAGENIC_STRENGTH,
    &nloths_gift::NLOTHS_GIFT,
    &bloody_idol::BLOODY_IDOL,
    &frozen_eye::FROZEN_EYE,
    &runic_dome::RUNIC_DOME,
];
// Assert all Relics are included without duplicates
const _: () = assert!(ALL_RELICS.len() == RelicName::COUNT);
const _: () = {
    let mut seen = [false; RelicName::COUNT];
    let mut idx = 0;
    while idx < ALL_RELICS.len() {
        let idx_name = ALL_RELICS[idx].name as usize;
        assert!(!seen[idx_name], "ALL_RELICS contains a duplicate RelicName");
        seen[idx_name] = true;
        idx += 1;
    }
};

// Every Relic's lists fit an Entity's arrays
const _: () = {
    let mut idx = 0;
    while idx < ALL_RELICS.len() {
        let relic = ALL_RELICS[idx];
        assert!(
            relic.effect_templates_combat_start.len() <= MAX_EFFECTS_PER_RELIC_COMBAT_START
                && relic.effect_templates_turn_start.len() <= MAX_EFFECTS_PER_RELIC_TURN_START
                && relic.effect_templates_turn_end.len() <= MAX_EFFECTS_PER_RELIC_TURN_END
                && relic.effect_templates_combat_end.len() <= MAX_EFFECTS_PER_RELIC_COMBAT_END
                && relic.effect_templates_pickup.len() <= MAX_EFFECTS_PER_RELIC_ON_PICKUP
                && relic.effect_templates_rest.len() <= MAX_EFFECTS_PER_RELIC_ON_REST
                && relic.effect_templates_counter.len() <= MAX_EFFECTS_PER_RELIC_COUNTER,
            "A Relic's list is longer than its Entity array"
        );
        idx += 1;
    }
};

const fn relic_tier_eq(lhs: RelicTier, rhs: RelicTier) -> bool {
    lhs as u8 == rhs as u8
}

const fn count_pool(tier: RelicTier) -> usize {
    let mut count = 0;
    let mut idx = 0;
    while idx < ALL_RELICS.len() {
        if relic_tier_eq(ALL_RELICS[idx].tier, tier) {
            count += 1;
        }
        idx += 1;
    }
    count
}

const fn build_pool<const N: usize>(tier: RelicTier) -> [RelicName; N] {
    let mut buf = [RelicName::RingOfTheSnake; N];
    let mut idx_pool = 0;
    let mut idx_all = 0;
    while idx_all < ALL_RELICS.len() {
        let relic = ALL_RELICS[idx_all];
        if relic_tier_eq(relic.tier, tier) {
            buf[idx_pool] = relic.name;
            idx_pool += 1;
        }
        idx_all += 1;
    }
    buf
}

// Get number of Potions per tier-pool
const NUM_COMMON: usize = count_pool(RelicTier::Common);
const NUM_UNCOMMON: usize = count_pool(RelicTier::Uncommon);
const NUM_RARE: usize = count_pool(RelicTier::Rare);
const NUM_BOSS: usize = count_pool(RelicTier::Boss);
const NUM_SHOP: usize = count_pool(RelicTier::Shop);

// Compute tier-pools
pub const POOL_COMMON_RELIC: &[RelicName] = &build_pool::<NUM_COMMON>(RelicTier::Common);
pub const POOL_UNCOMMON_RELIC: &[RelicName] = &build_pool::<NUM_UNCOMMON>(RelicTier::Uncommon);
pub const POOL_RARE_RELIC: &[RelicName] = &build_pool::<NUM_RARE>(RelicTier::Rare);
pub const POOL_BOSS_RELIC: &[RelicName] = &build_pool::<NUM_BOSS>(RelicTier::Boss);
pub const POOL_SHOP_RELIC: &[RelicName] = &build_pool::<NUM_SHOP>(RelicTier::Shop);

pub struct RelicTemplate {
    pub name: RelicName,
    pub tier: RelicTier,
    pub counter_init: i16,
    pub counter_reset: i16, // Threshold the counter fires at; 0 = no firing counter
    pub effect_templates_combat_start: &'static [EffectTemplate],
    pub effect_templates_turn_start: &'static [EffectTemplate],
    pub effect_templates_turn_end: &'static [EffectTemplate],
    pub effect_templates_combat_end: &'static [EffectTemplate],
    pub effect_templates_pickup: &'static [EffectTemplate],
    pub effect_templates_rest: &'static [EffectTemplate],
    pub effect_templates_counter: &'static [EffectTemplate],
}

pub const fn instance_relic_from_template(template: &RelicTemplate) -> Entity {
    Entity {
        kind: EntityKind::Relic,
        relic_name: template.name,
        relic_tier: template.tier,
        relic_counter: template.counter_init,
        relic_used_up: false,
        relic_effects_combat_start: effects_from_templates(template.effect_templates_combat_start),
        relic_effects_combat_start_len: template.effect_templates_combat_start.len() as u8,
        relic_effects_turn_start: effects_from_templates(template.effect_templates_turn_start),
        relic_effects_turn_start_len: template.effect_templates_turn_start.len() as u8,
        relic_effects_turn_end: effects_from_templates(template.effect_templates_turn_end),
        relic_effects_turn_end_len: template.effect_templates_turn_end.len() as u8,
        relic_effects_combat_end: effects_from_templates(template.effect_templates_combat_end),
        relic_effects_combat_end_len: template.effect_templates_combat_end.len() as u8,
        relic_effects_on_rest: effects_from_templates(template.effect_templates_rest),
        relic_effects_on_rest_len: template.effect_templates_rest.len() as u8,
        relic_effects_on_pickup: effects_from_templates(template.effect_templates_pickup),
        relic_effects_on_pickup_len: template.effect_templates_pickup.len() as u8,
        relic_counter_reset: template.counter_reset,
        relic_effects_counter: effects_from_templates(template.effect_templates_counter),
        relic_effects_counter_len: template.effect_templates_counter.len() as u8,
        ..ENTITY_ZERO
    }
}
