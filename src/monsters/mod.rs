pub mod awakened_one;
pub mod bandit_bear;
pub mod bandit_leader;
pub mod bandit_pointy;
pub mod book_of_stabbing;
pub mod bronze_automaton;
pub mod bronze_orb;
pub mod byrd;
pub mod centurion;
pub mod champ;
pub mod chosen;
pub mod corrupt_heart;
pub mod cultist;
pub mod darkling;
pub mod deca;
pub mod donu;
pub mod encounters;
pub mod exploder;
pub mod fungi_beast;
pub mod giant_head;
pub mod gremlin_fat;
pub mod gremlin_leader;
pub mod gremlin_nob;
pub mod gremlin_thief;
pub mod gremlin_tsundere;
pub mod gremlin_warrior;
pub mod gremlin_wizard;
pub mod healer;
pub mod hexaghost;
pub mod jaw_worm;
pub mod lagavulin;
pub mod looter;
pub mod louse_green;
pub mod louse_red;
pub mod maw;
pub mod mugger;
pub mod nemesis;
pub mod orb_walker;
pub mod reptomancer;
pub mod repulsor;
pub mod sentry;
pub mod shelled_parasite;
pub mod slaver_blue;
pub mod slaver_red;
pub mod slime_acid_large;
pub mod slime_acid_medium;
pub mod slime_acid_small;
pub mod slime_boss;
pub mod slime_spike_large;
pub mod slime_spike_medium;
pub mod slime_spike_small;
pub mod snake_dagger;
pub mod snake_plant;
pub mod snecko;
pub mod spheric_guardian;
pub mod spiker;
pub mod spire_growth;
pub mod spire_shield;
pub mod spire_spear;
pub mod taskmaster;
pub mod the_collector;
pub mod the_guardian;
pub mod time_eater;
pub mod torch_head;
pub mod transient;
pub mod writhing_mass;

use crate::consts::MAX_EFFECT_TEMPLATES_PER_MOVE;
use crate::consts::MAX_MONSTER_MOVES;
use crate::consts::MAX_MONSTERS;
use crate::consts::MAX_MOVE_HISTORY;
use crate::effect::EFFECT_TEMPLATE_ZERO;
use crate::effect::EffectKind;
use crate::effect::EffectTemplate;
use crate::effect::ScaledAt;
use crate::effect::TARGET_CHARACTER;
use crate::effect::TARGET_SOURCE;
use crate::effect::effects_from_templates;
use crate::entity::ENTITY_ZERO;
use crate::entity::Entity;
use crate::entity::EntityKind;
use crate::entity::IntentKind;
use crate::entity::MONSTER_MOVE_ZERO;
use crate::entity::MonsterMove;
use crate::modifier::MODIFIERS_ZERO;
use crate::modifier::ModifierKind;
use crate::modifier::Modifiers;
use crate::modifier::has_modifier;
use crate::modifier::modifier_apply;
use crate::types::CardName;
use crate::types::CardPile;
use crate::types::MonsterKind;
use strum::EnumCount;

use crate::types::MonsterName;
use crate::types::Vitals;
use crate::utils::monsters_alive;
use rand::Rng;
use std::ops::RangeInclusive;

// Static definition of a Monster: everything spawn-time except per-Monster rolls
#[derive(Debug, Clone, Copy)]
pub struct ModifierSpawn {
    pub kind: ModifierKind,
    pub stacks_min: i16,
    pub stacks_max: i16,
}

pub const fn modifier_fixed(kind: ModifierKind, stacks: i16) -> ModifierSpawn {
    ModifierSpawn {
        kind,
        stacks_min: stacks,
        stacks_max: stacks,
    }
}

pub const fn modifier_rolled(
    kind: ModifierKind,
    stacks_min: i16,
    stacks_max: i16,
) -> ModifierSpawn {
    ModifierSpawn {
        kind,
        stacks_min,
        stacks_max,
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct MonsterMoveTemplate {
    pub name: &'static str,
    pub effect_templates: [EffectTemplate; MAX_EFFECT_TEMPLATES_PER_MOVE],
    pub effect_templates_len: u8,
    pub intent: IntentKind,
}

pub struct MonsterTemplate {
    pub name: MonsterName,
    pub kind: MonsterKind,
    pub health_tiers: &'static [(u8, (u16, u16))],
    pub block_tiers: &'static [(u8, u16)],
    pub move_tiers: &'static [(u8, &'static [&'static [MonsterMoveTemplate]])],
    pub modifier_tiers: &'static [(u8, &'static [ModifierSpawn])],
}

// Every MonsterTemplate, for compile-time validation and template enumeration
pub const ALL_MONSTERS: &[&'static MonsterTemplate] = &[
    &awakened_one::AWAKENED_ONE,
    &bandit_bear::BANDIT_BEAR,
    &bandit_leader::BANDIT_LEADER,
    &bandit_pointy::BANDIT_POINTY,
    &book_of_stabbing::BOOK_OF_STABBING,
    &bronze_automaton::BRONZE_AUTOMATON,
    &bronze_orb::BRONZE_ORB,
    &byrd::BYRD,
    &centurion::CENTURION,
    &champ::CHAMP,
    &chosen::CHOSEN,
    &corrupt_heart::CORRUPT_HEART,
    &cultist::CULTIST,
    &darkling::DARKLING,
    &deca::DECA,
    &donu::DONU,
    &exploder::EXPLODER,
    &fungi_beast::FUNGI_BEAST,
    &giant_head::GIANT_HEAD,
    &gremlin_fat::GREMLIN_FAT,
    &gremlin_leader::GREMLIN_LEADER,
    &gremlin_nob::GREMLIN_NOB,
    &gremlin_thief::GREMLIN_THIEF,
    &gremlin_tsundere::GREMLIN_TSUNDERE,
    &gremlin_warrior::GREMLIN_WARRIOR,
    &gremlin_wizard::GREMLIN_WIZARD,
    &healer::HEALER,
    &hexaghost::HEXAGHOST,
    &jaw_worm::JAW_WORM,
    &jaw_worm::JAW_WORM_HARD,
    &lagavulin::LAGAVULIN,
    &looter::LOOTER,
    &louse_green::LOUSE_DEFENSIVE,
    &louse_red::LOUSE_NORMAL,
    &maw::MAW,
    &mugger::MUGGER,
    &orb_walker::ORB_WALKER,
    &nemesis::NEMESIS,
    &reptomancer::REPTOMANCER,
    &repulsor::REPULSOR,
    &sentry::SENTRY,
    &shelled_parasite::SHELLED_PARASITE,
    &slaver_blue::SLAVER_BLUE,
    &slaver_red::SLAVER_RED,
    &slime_acid_large::SLIME_ACID_LARGE,
    &slime_acid_medium::SLIME_ACID_MEDIUM,
    &slime_acid_small::SLIME_ACID_SMALL,
    &slime_boss::SLIME_BOSS,
    &slime_spike_large::SLIME_SPIKE_LARGE,
    &slime_spike_medium::SLIME_SPIKE_MEDIUM,
    &slime_spike_small::SLIME_SPIKE_SMALL,
    &snake_dagger::SNAKE_DAGGER,
    &snake_plant::SNAKE_PLANT,
    &snecko::SNECKO,
    &spheric_guardian::SPHERIC_GUARDIAN,
    &spiker::SPIKER,
    &spire_growth::SPIRE_GROWTH,
    &spire_shield::SPIRE_SHIELD,
    &spire_spear::SPIRE_SPEAR,
    &taskmaster::TASKMASTER,
    &the_collector::THE_COLLECTOR,
    &the_guardian::THE_GUARDIAN,
    &time_eater::TIME_EATER,
    &torch_head::TORCH_HEAD,
    &transient::TRANSIENT,
    &writhing_mass::WRITHING_MASS,
];
const _: () = assert!(ALL_MONSTERS.len() == MonsterName::COUNT);

// Tier tables are looked up by descending scan, so they must ascend by threshold
const fn assert_tiers_ascend<T: Copy>(tiers: &[(u8, T)]) {
    let mut idx = 1;
    while idx < tiers.len() {
        assert!(tiers[idx - 1].0 < tiers[idx].0, "monster tiers must ascend");
        idx += 1;
    }
}
const _: () = {
    let mut idx = 0;
    while idx < ALL_MONSTERS.len() {
        assert_tiers_ascend(ALL_MONSTERS[idx].health_tiers);
        assert_tiers_ascend(ALL_MONSTERS[idx].block_tiers);
        assert_tiers_ascend(ALL_MONSTERS[idx].move_tiers);
        assert_tiers_ascend(ALL_MONSTERS[idx].modifier_tiers);
        idx += 1;
    }
};

// An attack's intent shows its one hit: an attack kind holds one DamagePhysical, any other none
const fn assert_attacks_hit(monster_move_templates: &[MonsterMoveTemplate]) {
    let mut idx_move = 0;
    while idx_move < monster_move_templates.len() {
        let monster_move_template = &monster_move_templates[idx_move];
        let mut num_damage_physical = 0;
        let mut idx_effect = 0;
        while idx_effect < monster_move_template.effect_templates_len as usize {
            if matches!(
                monster_move_template.effect_templates[idx_effect].effect_kind,
                EffectKind::DamagePhysical { .. }
            ) {
                num_damage_physical += 1;
            }
            idx_effect += 1;
        }
        let is_attack = matches!(
            monster_move_template.intent,
            IntentKind::Attack
                | IntentKind::AttackBlock
                | IntentKind::AttackBuff
                | IntentKind::AttackDebuff
        );
        assert!(
            num_damage_physical == is_attack as usize,
            "An attack kind holds one DamagePhysical, any other kind none"
        );
        idx_move += 1;
    }
}

// A Monster's moves and move-use counts are indexed by move, so every move table must fit them
const _: () = {
    let mut idx = 0;
    while idx < ALL_MONSTERS.len() {
        let move_tiers = ALL_MONSTERS[idx].move_tiers;
        let mut idx_tier = 0;
        while idx_tier < move_tiers.len() {
            let movesets = move_tiers[idx_tier].1;
            let mut idx_set = 0;
            while idx_set < movesets.len() {
                assert!(
                    movesets[idx_set].len() <= MAX_MONSTER_MOVES,
                    "move table larger than MAX_MONSTER_MOVES"
                );
                assert_attacks_hit(movesets[idx_set]);
                idx_set += 1;
            }
            idx_tier += 1;
        }
        idx += 1;
    }
};

// None iff `tiers` is empty (the block and modifier tables most Monsters leave blank)
pub fn tier_at<T: Copy>(tiers: &'static [(u8, T)], ascension_level: u8) -> Option<T> {
    tiers
        .iter()
        .rev()
        .find(|&&(threshold, _)| ascension_level >= threshold)
        .map(|&(_, value)| value)
}

fn instance_monster_from_template(
    template: &MonsterTemplate,
    ascension_level: u8,
    rng: &mut impl Rng,
) -> Entity {
    // Health
    let (health_min, health_max) =
        tier_at(template.health_tiers, ascension_level).expect("health_tiers is never empty");
    let health_max = if health_min == health_max {
        health_min
    } else {
        rng.random_range(health_min..=health_max)
    };

    // Moves before Modifiers: the rolled monsters draw their move set first
    let movesets =
        tier_at(template.move_tiers, ascension_level).expect("move_tiers is never empty");
    let monster_move_templates = if movesets.len() == 1 {
        movesets[0]
    } else {
        movesets[rng.random_range(0..movesets.len())]
    };

    // Modifiers
    let mut modifiers = MODIFIERS_ZERO;
    for spawn in tier_at(template.modifier_tiers, ascension_level).unwrap_or(&[]) {
        let stacks = if spawn.stacks_min == spawn.stacks_max {
            spawn.stacks_min
        } else {
            rng.random_range(spawn.stacks_min..=spawn.stacks_max)
        };
        modifier_apply(&mut modifiers, spawn.kind, stacks);
    }

    // Instance
    make_entity_monster(
        template.name,
        template.kind,
        Vitals {
            health: health_max,
            health_max,
            block: tier_at(template.block_tiers, ascension_level).unwrap_or(0),
        },
        modifiers,
        monster_move_templates,
    )
}

pub fn spawn_monster(monster_name: MonsterName, ascension_level: u8, rng: &mut impl Rng) -> Entity {
    instance_monster_from_template(monster_template(monster_name), ascension_level, rng)
}

// The once-per-combat move that `Monster.ultimate_used` reports; an opener every fight starts with isn't one
pub fn move_ultimate(monster_name: MonsterName) -> Option<usize> {
    match monster_name {
        MonsterName::SlaverRed => Some(slaver_red::IDX_MOVE_ENTANGLE),
        MonsterName::Champ => Some(champ::IDX_MOVE_ANGER),
        MonsterName::BronzeOrb => Some(bronze_orb::IDX_MOVE_STASIS),
        MonsterName::TheCollector => Some(the_collector::IDX_MOVE_MEGA_DEBUFF),
        MonsterName::TimeEater => Some(time_eater::IDX_MOVE_HASTE),
        MonsterName::WrithingMass => Some(writhing_mass::IDX_MOVE_IMPLANT),
        _ => None,
    }
}

// The entries that are one move's successive stages: the history tells the stage, not the intent
pub fn move_stages(monster_name: MonsterName) -> Option<RangeInclusive<usize>> {
    match monster_name {
        MonsterName::CorruptHeart => {
            Some(corrupt_heart::IDX_MOVE_BUFF_FIRST..=corrupt_heart::IDX_MOVE_BUFF_LAST)
        }
        MonsterName::GiantHead => {
            Some(giant_head::IDX_MOVE_IT_IS_TIME_FIRST..=giant_head::IDX_MOVE_IT_IS_TIME_LAST)
        }
        MonsterName::Hexaghost => {
            Some(hexaghost::IDX_MOVE_SEAR_PRE..=hexaghost::IDX_MOVE_SEAR_POST)
        }
        MonsterName::Lagavulin => Some(lagavulin::IDX_MOVE_SLEEP..=lagavulin::IDX_MOVE_WAKE_UP),
        MonsterName::Transient => Some(0..=MAX_MONSTER_MOVES - 1), // Every entry
        _ => None,
    }
}

// Named arms: a new MonsterName fails compilation here until it has a template
pub fn monster_template(monster_name: MonsterName) -> &'static MonsterTemplate {
    match monster_name {
        MonsterName::AwakenedOne => &awakened_one::AWAKENED_ONE,
        MonsterName::Cultist => &cultist::CULTIST,
        MonsterName::Darkling => &darkling::DARKLING,
        MonsterName::JawWorm => &jaw_worm::JAW_WORM,
        MonsterName::JawWormHard => &jaw_worm::JAW_WORM_HARD,
        MonsterName::TheGuardian => &the_guardian::THE_GUARDIAN,
        MonsterName::FungiBeast => &fungi_beast::FUNGI_BEAST,
        MonsterName::SlaverBlue => &slaver_blue::SLAVER_BLUE,
        MonsterName::SlimeAcidSmall => &slime_acid_small::SLIME_ACID_SMALL,
        MonsterName::SlimeSpikeSmall => &slime_spike_small::SLIME_SPIKE_SMALL,
        MonsterName::GremlinFat => &gremlin_fat::GREMLIN_FAT,
        MonsterName::GremlinNob => &gremlin_nob::GREMLIN_NOB,
        MonsterName::GremlinThief => &gremlin_thief::GREMLIN_THIEF,
        MonsterName::GremlinTsundere => &gremlin_tsundere::GREMLIN_TSUNDERE,
        MonsterName::GremlinWarrior => &gremlin_warrior::GREMLIN_WARRIOR,
        MonsterName::GremlinWizard => &gremlin_wizard::GREMLIN_WIZARD,
        MonsterName::Hexaghost => &hexaghost::HEXAGHOST,
        MonsterName::Lagavulin => &lagavulin::LAGAVULIN,
        MonsterName::Looter => &looter::LOOTER,
        MonsterName::LouseDefensive => &louse_green::LOUSE_DEFENSIVE,
        MonsterName::LouseNormal => &louse_red::LOUSE_NORMAL,
        MonsterName::Sentry => &sentry::SENTRY,
        MonsterName::SlaverRed => &slaver_red::SLAVER_RED,
        MonsterName::SlimeAcidLarge => &slime_acid_large::SLIME_ACID_LARGE,
        MonsterName::SlimeAcidMedium => &slime_acid_medium::SLIME_ACID_MEDIUM,
        MonsterName::SlimeBoss => &slime_boss::SLIME_BOSS,
        MonsterName::SlimeSpikeLarge => &slime_spike_large::SLIME_SPIKE_LARGE,
        MonsterName::SlimeSpikeMedium => &slime_spike_medium::SLIME_SPIKE_MEDIUM,
        MonsterName::Byrd => &byrd::BYRD,
        MonsterName::Centurion => &centurion::CENTURION,
        MonsterName::Chosen => &chosen::CHOSEN,
        MonsterName::Healer => &healer::HEALER,
        MonsterName::Mugger => &mugger::MUGGER,
        MonsterName::ShelledParasite => &shelled_parasite::SHELLED_PARASITE,
        MonsterName::SnakePlant => &snake_plant::SNAKE_PLANT,
        MonsterName::Snecko => &snecko::SNECKO,
        MonsterName::SphericGuardian => &spheric_guardian::SPHERIC_GUARDIAN,
        MonsterName::BookOfStabbing => &book_of_stabbing::BOOK_OF_STABBING,
        MonsterName::GremlinLeader => &gremlin_leader::GREMLIN_LEADER,
        MonsterName::Taskmaster => &taskmaster::TASKMASTER,
        MonsterName::BronzeAutomaton => &bronze_automaton::BRONZE_AUTOMATON,
        MonsterName::BronzeOrb => &bronze_orb::BRONZE_ORB,
        MonsterName::Champ => &champ::CHAMP,
        MonsterName::TheCollector => &the_collector::THE_COLLECTOR,
        MonsterName::TorchHead => &torch_head::TORCH_HEAD,
        MonsterName::BanditBear => &bandit_bear::BANDIT_BEAR,
        MonsterName::BanditLeader => &bandit_leader::BANDIT_LEADER,
        MonsterName::BanditPointy => &bandit_pointy::BANDIT_POINTY,
        MonsterName::Maw => &maw::MAW,
        MonsterName::Deca => &deca::DECA,
        MonsterName::Donu => &donu::DONU,
        MonsterName::OrbWalker => &orb_walker::ORB_WALKER,
        MonsterName::TimeEater => &time_eater::TIME_EATER,
        MonsterName::Transient => &transient::TRANSIENT,
        MonsterName::WrithingMass => &writhing_mass::WRITHING_MASS,
        MonsterName::Nemesis => &nemesis::NEMESIS,
        MonsterName::SpireGrowth => &spire_growth::SPIRE_GROWTH,
        MonsterName::Exploder => &exploder::EXPLODER,
        MonsterName::Repulsor => &repulsor::REPULSOR,
        MonsterName::Spiker => &spiker::SPIKER,
        MonsterName::Reptomancer => &reptomancer::REPTOMANCER,
        MonsterName::SnakeDagger => &snake_dagger::SNAKE_DAGGER,
        MonsterName::GiantHead => &giant_head::GIANT_HEAD,
        MonsterName::SpireShield => &spire_shield::SPIRE_SHIELD,
        MonsterName::SpireSpear => &spire_spear::SPIRE_SPEAR,
        MonsterName::CorruptHeart => &corrupt_heart::CORRUPT_HEART,
    }
}

// Weighted gremlin pool: Warrior/Thief/Fat twice, Tsundere/Wizard once
pub const GREMLIN_POOL: [MonsterName; 8] = [
    MonsterName::GremlinWarrior,
    MonsterName::GremlinWarrior,
    MonsterName::GremlinThief,
    MonsterName::GremlinThief,
    MonsterName::GremlinFat,
    MonsterName::GremlinFat,
    MonsterName::GremlinTsundere,
    MonsterName::GremlinWizard,
];

pub fn push_move_history(entity: &mut Entity, move_idx: u8) {
    let len = entity.monster_move_history_len as usize;

    // A newly chosen move hasn't run yet
    if len < MAX_MOVE_HISTORY {
        entity.monster_move_history[len] = move_idx;
        entity.monster_move_history_exec[len] = false;
        entity.monster_move_history_len += 1;
    } else {
        // Past `MAX_MOVE_HISTORY` choices the oldest drops out; Reactive's re-rolls get there in an ordinary fight
        entity.monster_move_history.copy_within(1.., 0);
        entity.monster_move_history[MAX_MOVE_HISTORY - 1] = move_idx;
        entity.monster_move_history_exec.copy_within(1.., 0);
        entity.monster_move_history_exec[MAX_MOVE_HISTORY - 1] = false;
    }
}

fn get_move_history_slice(entity: &Entity) -> &[u8] {
    &entity.monster_move_history[..entity.monster_move_history_len as usize]
}

pub fn count_monsters_named(
    entities: &[Entity],
    id_monsters: &[Option<usize>; MAX_MONSTERS],
    name: MonsterName,
) -> usize {
    id_monsters
        .iter()
        .flatten()
        .filter(|&&id| entities[id].monster_name == name)
        .count()
}

// Takes the whole arena: some AIs read other Monsters' state (ally counts, party HP) or the Character's Modifiers
pub fn get_next_move(
    entities: &[Entity],
    entity_id: usize,
    id_monsters: &[Option<usize>; MAX_MONSTERS],
    id_character: usize,
    ascension_level: u8,
    rng: &mut impl Rng,
) -> usize {
    let entity = &entities[entity_id];
    let history = get_move_history_slice(entity);
    match entity.monster_name {
        // Single-move Monsters
        MonsterName::SlimeSpikeSmall
        | MonsterName::GremlinFat
        | MonsterName::GremlinThief
        | MonsterName::GremlinWarrior => 0,
        MonsterName::Transient => transient::get_next_move_transient(history),
        MonsterName::AwakenedOne => awakened_one::get_next_move_awakened_one(
            entity.monster_move_current,
            history,
            &entity.modifiers,
            rng,
        ),
        MonsterName::Cultist => cultist::get_next_move_cultist(entity.monster_move_current),
        MonsterName::Darkling => {
            let slot = id_monsters
                .iter()
                .position(|&slot| slot == Some(entity_id))
                .expect("a rolling Darkling holds its slot");
            darkling::get_next_move_darkling(
                entity.monster_move_current,
                history,
                slot,
                entity.monster_half_dead,
                rng,
            )
        }
        MonsterName::JawWorm => {
            jaw_worm::get_next_move_jaw_worm(entity.monster_move_current, history, rng)
        }
        MonsterName::JawWormHard => jaw_worm::get_next_move_jaw_worm_hard(history, rng),
        MonsterName::TheGuardian => the_guardian::get_next_move_the_guardian_full(
            entity.monster_move_current,
            history,
            &entity.modifiers,
        ),
        MonsterName::FungiBeast => fungi_beast::get_next_move_fungi_beast(history, rng),
        MonsterName::SlaverBlue => {
            slaver_blue::get_next_move_slaver_blue(history, ascension_level, rng)
        }
        MonsterName::SlimeAcidSmall => slime_acid_small::get_next_move_slime_acid_small(
            entity.monster_move_current,
            history,
            ascension_level,
            rng,
        ),
        MonsterName::GremlinNob => gremlin_nob::get_next_move_gremlin_nob(
            history,
            &entity.monster_move_uses,
            ascension_level,
            rng,
        ),
        MonsterName::GremlinWizard => gremlin_wizard::get_next_move_gremlin_wizard(
            entity.monster_move_current,
            history,
            ascension_level,
        ),
        MonsterName::Hexaghost => {
            hexaghost::get_next_move_hexaghost(entity.monster_move_current, history)
        }
        MonsterName::GremlinTsundere => {
            let other_alive_count = id_monsters
                .iter()
                .flatten()
                .filter(|&&id| id != entity_id)
                .count() as u8;
            gremlin_tsundere::get_next_move_gremlin_tsundere(
                entity.monster_move_current,
                other_alive_count,
            )
        }
        MonsterName::Lagavulin => lagavulin::get_next_move_lagavulin(
            entity.monster_move_current,
            history,
            &entity.modifiers,
        ),
        MonsterName::Looter => {
            looter::get_next_move_looter(entity.monster_move_current, history, rng)
        }
        MonsterName::LouseDefensive => {
            louse_green::get_next_move_louse_green(history, ascension_level, rng)
        }
        MonsterName::LouseNormal => {
            louse_red::get_next_move_louse_red(history, ascension_level, rng)
        }
        MonsterName::Sentry => sentry::get_next_move_sentry(
            entity.monster_move_current,
            history,
            entity_id,
            id_monsters,
        ),
        MonsterName::SlaverRed => slaver_red::get_next_move_slaver_red(
            entity.monster_move_current,
            history,
            &entity.monster_move_uses,
            ascension_level,
            rng,
        ),
        MonsterName::SlimeAcidLarge => {
            slime_acid_large::get_next_move_slime_acid_large(history, ascension_level, rng)
        }
        MonsterName::SlimeAcidMedium => {
            slime_acid_medium::get_next_move_slime_acid_medium(history, ascension_level, rng)
        }
        MonsterName::SlimeBoss => {
            slime_boss::get_next_move_slime_boss(entity.monster_move_current, history)
        }
        MonsterName::SlimeSpikeLarge => {
            slime_spike_large::get_next_move_slime_spike_large(history, ascension_level, rng)
        }
        MonsterName::SlimeSpikeMedium => {
            slime_spike_medium::get_next_move_slime_spike(history, ascension_level, rng)
        }
        MonsterName::Byrd => {
            byrd::get_next_move_byrd(entity.monster_move_current, history, &entity.modifiers, rng)
        }
        MonsterName::Centurion => {
            centurion::get_next_move_centurion(history, entity_id, id_monsters, rng)
        }
        MonsterName::Chosen => chosen::get_next_move_chosen(history, ascension_level, rng),
        MonsterName::Healer => {
            healer::get_next_move_healer(history, entities, id_monsters, ascension_level, rng)
        }
        // Same script as the Looter
        MonsterName::Mugger => {
            looter::get_next_move_looter(entity.monster_move_current, history, rng)
        }
        MonsterName::ShelledParasite => shelled_parasite::get_next_move_shelled_parasite(
            entity.monster_move_current,
            history,
            ascension_level,
            rng,
        ),
        MonsterName::SnakePlant => {
            snake_plant::get_next_move_snake_plant(history, ascension_level, rng)
        }
        MonsterName::Snecko => {
            snecko::get_next_move_snecko(entity.monster_move_current, history, rng)
        }
        MonsterName::SphericGuardian => spheric_guardian::get_next_move_spheric_guardian(history),
        MonsterName::BookOfStabbing => {
            book_of_stabbing::get_next_move_book_of_stabbing(history, rng)
        }
        MonsterName::GremlinLeader => {
            gremlin_leader::get_next_move_gremlin_leader(history, entity_id, id_monsters, rng)
        }
        MonsterName::Taskmaster => 0,
        MonsterName::BronzeAutomaton => {
            bronze_automaton::get_next_move_bronze_automaton(history, ascension_level)
        }
        MonsterName::BronzeOrb => {
            bronze_orb::get_next_move_bronze_orb(history, &entity.monster_move_uses, rng)
        }
        MonsterName::Champ => champ::get_next_move_champ(
            history,
            &entity.monster_move_uses,
            entity.vitals.health,
            entity.vitals.health_max,
            ascension_level,
            rng,
        ),
        MonsterName::TheCollector => the_collector::get_next_move_the_collector(
            history,
            &entity.monster_move_uses,
            entities,
            id_monsters,
            rng,
        ),
        MonsterName::TorchHead => 0,
        MonsterName::BanditBear => {
            bandit_bear::get_next_move_bandit_bear(entity.monster_move_current, history)
        }
        MonsterName::BanditLeader => bandit_leader::get_next_move_bandit_leader(
            entity.monster_move_current,
            history,
            ascension_level,
        ),
        MonsterName::BanditPointy => 0,
        MonsterName::Maw => maw::get_next_move_maw(entity.monster_move_current, history, rng),
        MonsterName::Deca => deca::get_next_move_deca(entity.monster_move_current),
        MonsterName::Donu => donu::get_next_move_donu(entity.monster_move_current),
        MonsterName::OrbWalker => orb_walker::get_next_move_orb_walker(history, rng),
        MonsterName::TimeEater => time_eater::get_next_move_time_eater(
            history,
            &entity.monster_move_uses,
            entity.vitals.health,
            entity.vitals.health_max,
            rng,
        ),
        MonsterName::WrithingMass => writhing_mass::get_next_move_writhing_mass(
            entity.monster_move_current,
            history,
            &entity.monster_move_uses,
            rng,
        ),
        MonsterName::Nemesis => {
            nemesis::get_next_move_nemesis(entity.monster_move_current, history, rng)
        }
        MonsterName::SpireGrowth => spire_growth::get_next_move_spire_growth(
            history,
            has_modifier(&entities[id_character].modifiers, ModifierKind::Constricted),
            ascension_level,
            rng,
        ),
        MonsterName::Exploder => exploder::get_next_move_exploder(history),
        MonsterName::Repulsor => repulsor::get_next_move_repulsor(history, rng),
        MonsterName::Spiker => {
            spiker::get_next_move_spiker(history, &entity.monster_move_uses, rng)
        }
        MonsterName::Reptomancer => {
            reptomancer::get_next_move_reptomancer(history, entity_id, id_monsters, rng)
        }
        MonsterName::SnakeDagger => snake_dagger::get_next_move_snake_dagger(history),
        MonsterName::GiantHead => giant_head::get_next_move_giant_head(
            history,
            &entity.monster_move_uses,
            ascension_level,
            rng,
        ),
        MonsterName::SpireShield => spire_shield::get_next_move_spire_shield(history, rng),
        MonsterName::SpireSpear => spire_spear::get_next_move_spire_spear(history, rng),
        MonsterName::CorruptHeart => corrupt_heart::get_next_move_corrupt_heart(
            entity.monster_move_current,
            history,
            &entity.monster_move_uses,
            rng,
        ),
    }
}

// A Monster brought to 0 HP dies unless its own rule makes it half-dead
pub fn monster_half_dies(
    entities: &[Entity],
    id_monster: usize,
    id_monsters: &[Option<usize>; MAX_MONSTERS],
) -> bool {
    let monster = &entities[id_monster];
    match monster.monster_name {
        // The Awakened One's first form, which holds Unawakened
        MonsterName::AwakenedOne => has_modifier(&monster.modifiers, ModifierKind::Unawakened),

        // A Darkling, while another Darkling still stands
        MonsterName::Darkling => monsters_alive(entities, id_monsters)
            .any(|id| id != id_monster && entities[id].monster_name == MonsterName::Darkling),
        _ => false,
    }
}

// The repeated Monster move shapes; each spells out one EffectTemplate array longhand
pub const fn move_attack(name: &'static str, damage: u16, instances: u8) -> MonsterMoveTemplate {
    make_monster_move_template(
        name,
        &[EffectTemplate {
            effect_kind: EffectKind::DamagePhysical {
                amount: damage,
                instances: instances as u16,
                lifesteal: false,
                if_poisoned: false,
                block_from_hit: false,
                scaled_at: ScaledAt::Now,
            },
            target_rule: Some(TARGET_CHARACTER),
        }],
        IntentKind::Attack,
    )
}

pub const fn move_buff(name: &'static str, kind: ModifierKind, stacks: i16) -> MonsterMoveTemplate {
    make_monster_move_template(
        name,
        &[EffectTemplate {
            effect_kind: EffectKind::ModifierDelta {
                modifier_kind: kind,
                stacks,
            },
            target_rule: Some(TARGET_SOURCE),
        }],
        IntentKind::Buff,
    )
}

pub const fn move_debuff(
    name: &'static str,
    kind: ModifierKind,
    stacks: i16,
    intent: IntentKind,
) -> MonsterMoveTemplate {
    make_monster_move_template(
        name,
        &[EffectTemplate {
            effect_kind: EffectKind::ModifierDelta {
                modifier_kind: kind,
                stacks,
            },
            target_rule: Some(TARGET_CHARACTER),
        }],
        intent,
    )
}

pub const fn move_attack_debuff(
    name: &'static str,
    damage: u16,
    kind: ModifierKind,
    stacks: i16,
) -> MonsterMoveTemplate {
    make_monster_move_template(
        name,
        &[
            EffectTemplate {
                effect_kind: EffectKind::DamagePhysical {
                    amount: damage,
                    instances: 1,
                    lifesteal: false,
                    if_poisoned: false,
                    block_from_hit: false,
                    scaled_at: ScaledAt::Now,
                },
                target_rule: Some(TARGET_CHARACTER),
            },
            EffectTemplate {
                effect_kind: EffectKind::ModifierDelta {
                    modifier_kind: kind,
                    stacks,
                },
                target_rule: Some(TARGET_CHARACTER),
            },
        ],
        IntentKind::AttackDebuff,
    )
}

pub const fn move_attack_card_add(
    name: &'static str,
    damage: u16,
    card_name: CardName,
    count: u16,
    upgraded: bool,
) -> MonsterMoveTemplate {
    make_monster_move_template(
        name,
        &[
            EffectTemplate {
                effect_kind: EffectKind::DamagePhysical {
                    amount: damage,
                    instances: 1,
                    lifesteal: false,
                    if_poisoned: false,
                    block_from_hit: false,
                    scaled_at: ScaledAt::Now,
                },
                target_rule: Some(TARGET_CHARACTER),
            },
            EffectTemplate {
                effect_kind: EffectKind::CardAdd {
                    card_name,
                    card_pile: CardPile::Discard,
                    count,
                    upgraded,
                },
                target_rule: None,
            },
        ],
        IntentKind::AttackDebuff,
    )
}

pub const fn move_block(name: &'static str, block: u16) -> MonsterMoveTemplate {
    make_monster_move_template(
        name,
        &[EffectTemplate {
            effect_kind: EffectKind::BlockGain { amount: block },
            target_rule: Some(TARGET_SOURCE),
        }],
        IntentKind::Block,
    )
}

// Self-buff then block; the order matches the jaw_worm sites this serves
pub const fn move_block_buff(name: &'static str, block: u16, strength: i16) -> MonsterMoveTemplate {
    make_monster_move_template(
        name,
        &[
            EffectTemplate {
                effect_kind: EffectKind::ModifierDelta {
                    modifier_kind: ModifierKind::Strength,
                    stacks: strength,
                },
                target_rule: Some(TARGET_SOURCE),
            },
            EffectTemplate {
                effect_kind: EffectKind::BlockGain { amount: block },
                target_rule: Some(TARGET_SOURCE),
            },
        ],
        IntentKind::BlockBuff,
    )
}

// Each child lands at its own offset from the parent's slot; offset 0 takes over the parent's slot
pub const fn move_split(
    name: &'static str,
    first: MonsterName,
    first_slot_offset: isize,
    second: MonsterName,
    second_slot_offset: isize,
) -> MonsterMoveTemplate {
    make_monster_move_template(
        name,
        &[
            EffectTemplate {
                effect_kind: EffectKind::MonsterSplit {
                    name: first,
                    slot_offset: first_slot_offset,
                },
                target_rule: Some(TARGET_SOURCE),
            },
            EffectTemplate {
                effect_kind: EffectKind::MonsterSplit {
                    name: second,
                    slot_offset: second_slot_offset,
                },
                target_rule: Some(TARGET_SOURCE),
            },
            EffectTemplate {
                effect_kind: EffectKind::MonsterRemove,
                target_rule: Some(TARGET_SOURCE),
            },
        ],
        IntentKind::Unknown,
    )
}

pub const fn make_monster_move_template(
    name: &'static str,
    effect_templates: &[EffectTemplate],
    intent: IntentKind,
) -> MonsterMoveTemplate {
    let mut effect_templates_padded = [EFFECT_TEMPLATE_ZERO; MAX_EFFECT_TEMPLATES_PER_MOVE];
    let mut idx = 0;
    while idx < effect_templates.len() {
        effect_templates_padded[idx] = effect_templates[idx];
        idx += 1;
    }
    MonsterMoveTemplate {
        name,
        effect_templates: effect_templates_padded,
        effect_templates_len: effect_templates.len() as u8,
        intent,
    }
}

pub const fn make_entity_monster(
    name: MonsterName,
    monster_kind: MonsterKind,
    vitals: Vitals,
    modifiers: Modifiers,
    monster_move_templates: &[MonsterMoveTemplate],
) -> Entity {
    let mut monster_moves = [MONSTER_MOVE_ZERO; MAX_MONSTER_MOVES];
    let mut idx = 0;
    while idx < monster_move_templates.len() {
        monster_moves[idx] = MonsterMove {
            effects: effects_from_templates(&monster_move_templates[idx].effect_templates),
            effects_len: monster_move_templates[idx].effect_templates_len,
            intent: monster_move_templates[idx].intent,
        };
        idx += 1;
    }

    Entity {
        kind: EntityKind::Monster,
        vitals,
        modifiers,
        monster_name: name,
        monster_kind,
        monster_moves,
        monster_moves_len: monster_move_templates.len() as u8,
        ..ENTITY_ZERO
    }
}
