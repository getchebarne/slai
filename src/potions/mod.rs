mod ancient;
mod attack;
mod blessing_of_the_forge;
mod block;
mod colorless;
mod cultist;
mod cunning;
mod dexterity;
mod distilled_chaos;
mod duplication;
mod energy;
mod entropic_brew;
mod essence_of_steel;
mod explosive;
mod fairy;
mod fear;
mod fire;
mod fruit_juice;
mod gamblers_brew;
mod ghost_in_a_jar;
mod liquid_bronze;
mod liquid_memories;
mod poison;
mod power;
mod regeneration;
mod skill;
mod smoke_bomb;
mod snecko_oil;
mod speed;
mod steroid;
mod strength;
mod swift;
mod weak;

use rand::Rng;
use strum::EnumCount;

use crate::consts::MAX_EFFECTS_PER_POTION;
use crate::consts::POTION_TH_COMMON;
use crate::consts::POTION_TH_UNCOMMON;
use crate::effect::EffectTemplate;
use crate::effect::effects_from_templates;
use crate::entity::ENTITY_ZERO;
use crate::entity::Entity;
use crate::entity::EntityKind;
use crate::types::PotionName;
use crate::types::PotionRarity;

// Totality relies on the len == COUNT and no-duplicate asserts below
const fn build_potion_by_name() -> [&'static PotionTemplate; PotionName::COUNT] {
    let mut buf = [ALL_POTIONS[0]; PotionName::COUNT];
    let mut idx = 0;
    while idx < ALL_POTIONS.len() {
        buf[ALL_POTIONS[idx].name as usize] = ALL_POTIONS[idx];
        idx += 1;
    }
    buf
}

static POTION_BY_NAME: [&'static PotionTemplate; PotionName::COUNT] = build_potion_by_name();

// Sacred Bark held when a Potion is made gives it the doubled variant for good
pub fn get_potion(name: PotionName, doubled: bool) -> Entity {
    instance_potion_from_template(get_potion_template(name, doubled))
}

pub const fn get_potion_template(name: PotionName, doubled: bool) -> &'static PotionTemplate {
    if !doubled {
        return POTION_BY_NAME[name as usize];
    }

    // Named, not `_`, so a new PotionName missing its _DOUBLED arm stays a compile error
    match name {
        PotionName::Energy => &energy::ENERGY_DOUBLED,
        PotionName::Block => &block::BLOCK_DOUBLED,
        PotionName::Strength => &strength::STRENGTH_DOUBLED,
        PotionName::Dexterity => &dexterity::DEXTERITY_DOUBLED,
        PotionName::Fire => &fire::FIRE_DOUBLED,
        PotionName::Explosive => &explosive::EXPLOSIVE_DOUBLED,
        PotionName::Weak => &weak::WEAK_DOUBLED,
        PotionName::Fear => &fear::FEAR_DOUBLED,
        PotionName::Poison => &poison::POISON_DOUBLED,
        PotionName::Swift => &swift::SWIFT_DOUBLED,
        PotionName::Attack => &attack::ATTACK_DOUBLED,
        PotionName::Skill => &skill::SKILL_DOUBLED,
        PotionName::Power => &power::POWER_DOUBLED,
        PotionName::FruitJuice => &fruit_juice::FRUIT_JUICE_DOUBLED,
        PotionName::Ancient => &ancient::ANCIENT_DOUBLED,
        PotionName::LiquidBronze => &liquid_bronze::LIQUID_BRONZE_DOUBLED,
        PotionName::EssenceOfSteel => &essence_of_steel::ESSENCE_OF_STEEL_DOUBLED,
        PotionName::GhostInAJar => &ghost_in_a_jar::GHOST_IN_A_JAR_DOUBLED,
        PotionName::Cultist => &cultist::CULTIST_DOUBLED,
        PotionName::Cunning => &cunning::CUNNING_DOUBLED,
        PotionName::DistilledChaos => &distilled_chaos::DISTILLED_CHAOS_DOUBLED,
        PotionName::Regeneration => &regeneration::REGENERATION_DOUBLED,
        PotionName::Steroid => &steroid::STEROID_DOUBLED,
        PotionName::Speed => &speed::SPEED_DOUBLED,
        PotionName::Duplication => &duplication::DUPLICATION_DOUBLED,
        PotionName::Colorless => &colorless::COLORLESS_DOUBLED,
        PotionName::LiquidMemories => &liquid_memories::LIQUID_MEMORIES_DOUBLED,
        PotionName::SneckoOil => &snecko_oil::SNECKO_OIL_DOUBLED,
        PotionName::Fairy => &fairy::FAIRY_DOUBLED,
        PotionName::BlessingOfTheForge
        | PotionName::EntropicBrew
        | PotionName::GamblersBrew
        | PotionName::SmokeBomb => POTION_BY_NAME[name as usize],
    }
}

pub const ALL_POTIONS: &[&'static PotionTemplate] = &[
    &energy::ENERGY,
    &block::BLOCK,
    &strength::STRENGTH,
    &dexterity::DEXTERITY,
    &fire::FIRE,
    &explosive::EXPLOSIVE,
    &weak::WEAK,
    &fear::FEAR,
    &poison::POISON,
    &swift::SWIFT,
    &attack::ATTACK,
    &skill::SKILL,
    &power::POWER,
    &fruit_juice::FRUIT_JUICE,
    &ancient::ANCIENT,
    &liquid_bronze::LIQUID_BRONZE,
    &essence_of_steel::ESSENCE_OF_STEEL,
    &ghost_in_a_jar::GHOST_IN_A_JAR,
    &cultist::CULTIST,
    &cunning::CUNNING,
    &distilled_chaos::DISTILLED_CHAOS,
    &blessing_of_the_forge::BLESSING_OF_THE_FORGE,
    &entropic_brew::ENTROPIC_BREW,
    &regeneration::REGENERATION,
    &steroid::STEROID,
    &speed::SPEED,
    &duplication::DUPLICATION,
    &colorless::COLORLESS,
    &gamblers_brew::GAMBLERS_BREW,
    &liquid_memories::LIQUID_MEMORIES,
    &snecko_oil::SNECKO_OIL,
    &fairy::FAIRY,
    &smoke_bomb::SMOKE_BOMB,
];
// Assert all Potions are included without duplicates
const _: () = assert!(ALL_POTIONS.len() == PotionName::COUNT);
const _: () = {
    let mut seen = [false; PotionName::COUNT];
    let mut idx = 0;
    while idx < ALL_POTIONS.len() {
        let idx_name = ALL_POTIONS[idx].name as usize;
        assert!(
            !seen[idx_name],
            "ALL_POTIONS contains a duplicate PotionName"
        );
        seen[idx_name] = true;
        idx += 1;
    }
};

// Every Potion's list, its doubled variant's included, fits an Entity's array
const _: () = {
    let mut idx = 0;
    while idx < ALL_POTIONS.len() {
        let potion = ALL_POTIONS[idx];
        let potion_doubled = get_potion_template(potion.name, true);
        assert!(
            potion.effect_templates.len() <= MAX_EFFECTS_PER_POTION
                && potion_doubled.effect_templates.len() <= MAX_EFFECTS_PER_POTION,
            "A Potion's list is longer than its Entity array"
        );
        idx += 1;
    }
};

const fn potion_rarity_eq(lhs: PotionRarity, rhs: PotionRarity) -> bool {
    lhs as u8 == rhs as u8
}

const fn count_pool(rarity: PotionRarity) -> usize {
    let mut count = 0;
    let mut idx = 0;
    while idx < ALL_POTIONS.len() {
        if potion_rarity_eq(ALL_POTIONS[idx].rarity, rarity) {
            count += 1;
        }
        idx += 1;
    }
    count
}

const fn build_pool<const N: usize>(rarity: PotionRarity) -> [PotionName; N] {
    let mut buf = [PotionName::Energy; N];
    let mut idx_pool = 0;
    let mut idx_all = 0;
    while idx_all < ALL_POTIONS.len() {
        let potion = ALL_POTIONS[idx_all];
        if potion_rarity_eq(potion.rarity, rarity) {
            buf[idx_pool] = potion.name;
            idx_pool += 1;
        }
        idx_all += 1;
    }
    buf
}

// Get number of Potions per rarity-pool
const NUM_COMMON: usize = count_pool(PotionRarity::Common);
const NUM_UNCOMMON: usize = count_pool(PotionRarity::Uncommon);
const NUM_RARE: usize = count_pool(PotionRarity::Rare);

// Compute rarity-pools
const POOL_COMMON_POTION: &[PotionName] = &build_pool::<NUM_COMMON>(PotionRarity::Common);
const POOL_UNCOMMON_POTION: &[PotionName] = &build_pool::<NUM_UNCOMMON>(PotionRarity::Uncommon);
const POOL_RARE_POTION: &[PotionName] = &build_pool::<NUM_RARE>(PotionRarity::Rare);

// 65/25/10 tier roll; fall back to Common when the rolled tier is empty
pub fn get_random_potion_name(rng: &mut impl Rng, limited: bool) -> PotionName {
    let roll = rng.random_range(0..100) as u8;
    let pool: &[PotionName] = if roll < POTION_TH_COMMON {
        POOL_COMMON_POTION
    } else if roll < POTION_TH_UNCOMMON {
        if POOL_UNCOMMON_POTION.is_empty() {
            POOL_COMMON_POTION
        } else {
            POOL_UNCOMMON_POTION
        }
    } else if POOL_RARE_POTION.is_empty() {
        POOL_COMMON_POTION
    } else {
        POOL_RARE_POTION
    };
    // The rarity is fixed; only the Potion within it re-rolls past Fruit Juice
    loop {
        let name = pool[rng.random_range(0..pool.len())];
        if !(limited && name == PotionName::FruitJuice) {
            return name;
        }
    }
}

// Uniform over every Potion, ignoring rarity (Neow's Potions offer)
pub fn get_random_potion_name_uniform(rng: &mut impl Rng) -> PotionName {
    ALL_POTIONS[rng.random_range(0..ALL_POTIONS.len())].name
}

pub fn belt_has_room(id_potions: &[usize], slots_max: u8) -> bool {
    id_potions.len() < slots_max as usize
}

// Drop the first belt entry holding id_potion, closing the gap; no-op if absent
pub fn remove_potion(id_potions: &mut Vec<usize>, id_potion_target: usize) {
    if let Some(idx) = id_potions.iter().position(|&id| id == id_potion_target) {
        id_potions.remove(idx);
    }
}

pub struct PotionTemplate {
    pub name: PotionName,
    pub rarity: PotionRarity,
    pub combat_only: bool,
    pub doubled: bool, // Sacred Bark's variant
    pub effect_templates: &'static [EffectTemplate],
}

pub const fn instance_potion_from_template(template: &PotionTemplate) -> Entity {
    Entity {
        kind: EntityKind::Potion,
        potion_name: template.name,
        potion_rarity: template.rarity,
        potion_combat_only: template.combat_only,
        potion_doubled: template.doubled,
        potion_effects: effects_from_templates(template.effect_templates),
        potion_effects_len: template.effect_templates.len() as u8,
        ..ENTITY_ZERO
    }
}
