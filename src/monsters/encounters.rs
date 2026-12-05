use rand::Rng;

use crate::consts::ASCENSION_DOUBLE_BOSS_LEVEL;
use crate::consts::NUM_ENCOUNTERS_EASY_ACT1;
use crate::consts::NUM_ENCOUNTERS_EASY_ACT2;
use crate::consts::NUM_ENCOUNTERS_EASY_ACT3;
use crate::consts::NUM_ENCOUNTERS_ELITE;
use crate::consts::NUM_ENCOUNTERS_HARD;
use crate::effect::Effect;
use crate::effect::EffectKind;
use crate::effect::TARGET_CHARACTER;
use crate::effect::TARGET_MONSTERS_ALL;
use crate::effect::Target;
use crate::effect::effect_from_template;
use crate::game::GameState;
use crate::modifier::ModifierKind;
use crate::monsters::GREMLIN_POOL;
use crate::monsters::gremlin_leader::EFFECT_GREMLIN_SUMMON;
use crate::types::MonsterEncounter;
use crate::types::MonsterName;
use crate::utils::flush_effects_from_buf_to_queue_front;
use crate::utils::shuffle;

// One list per act and tier, in draw order; an encounter can sit in several lists
const ENC_POOL_EASY_ACT_1: &[(MonsterEncounter, f32)] = &[
    (MonsterEncounter::Cultist, 2.0),
    (MonsterEncounter::JawWorm, 2.0),
    (MonsterEncounter::SmallSlimes, 2.0),
    (MonsterEncounter::TwoLouse, 2.0),
];
const ENC_POOL_HARD_ACT_1: &[(MonsterEncounter, f32)] = &[
    (MonsterEncounter::BlueSlaver, 2.0),
    (MonsterEncounter::ExordiumThugs, 1.5),
    (MonsterEncounter::ExordiumWildlife, 1.5),
    (MonsterEncounter::GremlinGang, 1.0),
    (MonsterEncounter::LargeSlime, 2.0),
    (MonsterEncounter::Looter, 2.0),
    (MonsterEncounter::LotsOfSlimes, 1.0),
    (MonsterEncounter::RedSlaver, 1.0),
    (MonsterEncounter::ThreeLouse, 2.0),
    (MonsterEncounter::TwoFungiBeasts, 2.0),
];
const ENC_POOL_ELITE_ACT_1: &[(MonsterEncounter, f32)] = &[
    (MonsterEncounter::GremlinNob, 1.0),
    (MonsterEncounter::Lagavulin, 1.0),
    (MonsterEncounter::ThreeSentries, 1.0),
];
const ENC_POOL_EASY_ACT_2: &[(MonsterEncounter, f32)] = &[
    (MonsterEncounter::SphericGuardian, 2.0),
    (MonsterEncounter::Chosen, 2.0),
    (MonsterEncounter::ShelledParasite, 2.0),
    (MonsterEncounter::ThreeByrds, 2.0),
    (MonsterEncounter::TwoThieves, 2.0),
];
const ENC_POOL_HARD_ACT_2: &[(MonsterEncounter, f32)] = &[
    (MonsterEncounter::SnakePlant, 6.0),
    (MonsterEncounter::CenturionAndHealer, 6.0),
    (MonsterEncounter::Snecko, 4.0),
    (MonsterEncounter::CultistAndChosen, 3.0),
    (MonsterEncounter::ThreeCultists, 3.0),
    (MonsterEncounter::ShelledParasiteAndFungi, 3.0),
    (MonsterEncounter::ChosenAndByrds, 2.0),
    (MonsterEncounter::SentryAndSphere, 2.0),
];
const ENC_POOL_ELITE_ACT_2: &[(MonsterEncounter, f32)] = &[
    (MonsterEncounter::GremlinLeader, 1.0),
    (MonsterEncounter::Slavers, 1.0),
    (MonsterEncounter::BookOfStabbing, 1.0),
];
const ENC_POOL_EASY_ACT_3: &[(MonsterEncounter, f32)] = &[
    (MonsterEncounter::ThreeDarklings, 2.0),
    (MonsterEncounter::OrbWalker, 2.0),
    (MonsterEncounter::ThreeShapes, 2.0),
];
const ENC_POOL_HARD_ACT_3: &[(MonsterEncounter, f32)] = &[
    (MonsterEncounter::SpireGrowth, 1.0),
    (MonsterEncounter::Transient, 1.0),
    (MonsterEncounter::FourShapes, 1.0),
    (MonsterEncounter::Maw, 1.0),
    (MonsterEncounter::SphereAndTwoShapes, 1.0),
    (MonsterEncounter::JawWormHorde, 1.0),
    (MonsterEncounter::ThreeDarklings, 1.0),
    (MonsterEncounter::WrithingMass, 1.0),
];
const ENC_POOL_ELITE_ACT_3: &[(MonsterEncounter, f32)] = &[
    (MonsterEncounter::GiantHead, 2.0),
    (MonsterEncounter::Nemesis, 2.0),
    (MonsterEncounter::Reptomancer, 2.0),
];

// Act 4's one fight; the no-repeat roll can't take a second pick from one entry, so its counts keep each stage to one
const ENC_POOL_ACT_4: &[(MonsterEncounter, f32)] = &[(MonsterEncounter::ShieldAndSpear, 1.0)];

// Sort ascending by weight (stable for ties), normalize to sum 1.0
fn normalize_weights(pool: &[(MonsterEncounter, f32)]) -> Vec<(MonsterEncounter, f32)> {
    let mut encounter_table = pool.to_vec();

    // Stable ascending sort
    encounter_table.sort_by(|a, b| a.1.partial_cmp(&b.1).unwrap());

    // Divide by total so cumulative sum across the table reaches 1.0
    let total: f32 = encounter_table.iter().map(|(_, w)| *w).sum();
    for (_, w) in &mut encounter_table {
        *w /= total;
    }
    encounter_table
}

fn roll_encounter(encounter_table: &[(MonsterEncounter, f32)], value: f32) -> MonsterEncounter {
    let mut weight_cum = 0.0;
    for &(encounter, weight) in encounter_table {
        weight_cum += weight;
        // A draw landing exactly on a boundary belongs to the next entry
        if value < weight_cum {
            return encounter;
        }
    }
    // Float rounding can leave the final cumulative just below 1.0; return last
    encounter_table.last().unwrap().0
}

fn populate_encounter_list(
    encounter_list: &mut Vec<MonsterEncounter>,
    encounter_table: &[(MonsterEncounter, f32)],
    num: usize,
    elites: bool,
    rng: &mut impl Rng,
) {
    let mut count = 0;
    while count < num {
        if encounter_list.is_empty() {
            // Initial roll
            encounter_list.push(roll_encounter(encounter_table, rng.random_range(0.0..1.0)));
            count += 1;
            continue;
        }

        // Roll candidate
        let encounter_candidate = roll_encounter(encounter_table, rng.random_range(0.0..1.0));

        // If candidate is equal to the last roll, skip
        if encounter_candidate == *encounter_list.last().unwrap() {
            continue;
        }

        // If candidate is equal to second-to-last roll, skip
        if !elites
            && encounter_list.len() >= 2
            && encounter_candidate == encounter_list[encounter_list.len() - 2]
        {
            continue;
        }

        // Push candidate
        encounter_list.push(encounter_candidate);
        count += 1;
    }
}

fn populate_first_hard_encounter(
    encounter_list: &mut Vec<MonsterEncounter>,
    encounter_table: &[(MonsterEncounter, f32)],
    encounter_exclusions: &[MonsterEncounter],
    rng: &mut impl Rng,
) {
    loop {
        let encounter = roll_encounter(encounter_table, rng.random_range(0.0..1.0));
        if !encounter_exclusions.contains(&encounter) {
            encounter_list.push(encounter);
            return;
        }
    }
}

// First-hard exclusions, keyed on the act and its last easy entry
fn get_act_exclusions(
    act: u8,
    encounter_last_easy: MonsterEncounter,
) -> &'static [MonsterEncounter] {
    match (act, encounter_last_easy) {
        (1, MonsterEncounter::TwoLouse) => &[MonsterEncounter::ThreeLouse],
        (1, MonsterEncounter::SmallSlimes) => {
            &[MonsterEncounter::LargeSlime, MonsterEncounter::LotsOfSlimes]
        }
        (2, MonsterEncounter::SphericGuardian) => &[MonsterEncounter::SentryAndSphere],
        (2, MonsterEncounter::ThreeByrds) => &[MonsterEncounter::ChosenAndByrds],
        (2, MonsterEncounter::Chosen) => &[
            MonsterEncounter::ChosenAndByrds,
            MonsterEncounter::CultistAndChosen,
        ],
        (3, MonsterEncounter::ThreeDarklings) => &[MonsterEncounter::ThreeDarklings],
        (3, MonsterEncounter::ThreeShapes) => &[MonsterEncounter::FourShapes],
        (1..=4, _) => &[],
        _ => unreachable!("no exclusions for act {act}"),
    }
}

pub fn generate_act_monsters(
    act: u8,
    encounter_list: &mut Vec<MonsterEncounter>,
    elite_list: &mut Vec<MonsterEncounter>,
    rng: &mut impl Rng,
) {
    // Per-act pools and fight counts; the first hard fight is always one more
    let (pool_easy, pool_hard, num_easy_enc, num_hard_enc) = match act {
        1 => (
            ENC_POOL_EASY_ACT_1,
            ENC_POOL_HARD_ACT_1,
            NUM_ENCOUNTERS_EASY_ACT1,
            NUM_ENCOUNTERS_HARD,
        ),
        2 => (
            ENC_POOL_EASY_ACT_2,
            ENC_POOL_HARD_ACT_2,
            NUM_ENCOUNTERS_EASY_ACT2,
            NUM_ENCOUNTERS_HARD,
        ),
        3 => (
            ENC_POOL_EASY_ACT_3,
            ENC_POOL_HARD_ACT_3,
            NUM_ENCOUNTERS_EASY_ACT3,
            NUM_ENCOUNTERS_HARD,
        ),
        4 => (ENC_POOL_ACT_4, ENC_POOL_ACT_4, 1, 0),
        _ => unreachable!("no encounter pools for act {act}"),
    };

    // Get normalized encounter tables for each pool
    let encounter_table_easy = normalize_weights(pool_easy);
    let encounter_table_hard = normalize_weights(pool_hard);

    // Sample easy encounters
    populate_encounter_list(
        encounter_list,
        &encounter_table_easy,
        num_easy_enc,
        false,
        rng,
    );

    // Get exclusions based on last easy encounter
    let encounter_exclusions = get_act_exclusions(act, *encounter_list.last().unwrap());

    // Populate the first hard encounter
    populate_first_hard_encounter(
        encounter_list,
        &encounter_table_hard,
        encounter_exclusions,
        rng,
    );

    // Populate rest of hard encounters
    populate_encounter_list(
        encounter_list,
        &encounter_table_hard,
        num_hard_enc,
        false,
        rng,
    );

    generate_act_elites(act, elite_list, rng);
}

// One act's elite list; room entry rolls a fresh one when the act runs out
pub fn generate_act_elites(act: u8, elite_list: &mut Vec<MonsterEncounter>, rng: &mut impl Rng) {
    let (pool_elite, num_elite_enc) = match act {
        1 => (ENC_POOL_ELITE_ACT_1, NUM_ENCOUNTERS_ELITE),
        2 => (ENC_POOL_ELITE_ACT_2, NUM_ENCOUNTERS_ELITE),
        3 => (ENC_POOL_ELITE_ACT_3, NUM_ENCOUNTERS_ELITE),
        4 => (ENC_POOL_ACT_4, 1),
        _ => unreachable!("no elite pool for act {act}"),
    };
    populate_encounter_list(
        elite_list,
        &normalize_weights(pool_elite),
        num_elite_enc,
        true,
        rng,
    );
}

// Boss arrays are in draw order, so entries never move
pub fn roll_boss(act: u8, rng: &mut impl Rng) -> MonsterEncounter {
    const BOSSES_ACT1: [MonsterEncounter; 3] = [
        MonsterEncounter::TheGuardian,
        MonsterEncounter::Hexaghost,
        MonsterEncounter::SlimeBoss,
    ];
    const BOSSES_ACT2: [MonsterEncounter; 3] = [
        MonsterEncounter::BronzeAutomaton,
        MonsterEncounter::TheCollector,
        MonsterEncounter::Champ,
    ];
    const BOSSES_ACT3: [MonsterEncounter; 3] = [
        MonsterEncounter::AwakenedOne,
        MonsterEncounter::TimeEater,
        MonsterEncounter::DonuAndDeca,
    ];
    const BOSSES_ACT4: [MonsterEncounter; 1] = [MonsterEncounter::CorruptHeart];
    let pool: &[MonsterEncounter] = match act {
        1 => &BOSSES_ACT1,
        2 => &BOSSES_ACT2,
        3 => &BOSSES_ACT3,
        4 => &BOSSES_ACT4,
        _ => unreachable!("no bosses for act {act}"),
    };
    pool[rng.random_range(0..pool.len())]
}

// The act's boss fights after `encounter_boss`'s: from A20, Act 3's first boss is followed by one of the other two
pub fn roll_boss_pool(
    act: u8,
    ascension: u8,
    encounter_boss: MonsterEncounter,
    rng: &mut impl Rng,
) -> Vec<MonsterEncounter> {
    if act != 3 || ascension < ASCENSION_DOUBLE_BOSS_LEVEL {
        return Vec::new();
    }

    loop {
        let encounter = roll_boss(act, rng);
        if encounter != encounter_boss {
            return vec![encounter];
        }
    }
}

fn roll_louse(rng: &mut impl Rng) -> MonsterName {
    if rng.random_bool(0.5) {
        MonsterName::LouseNormal
    } else {
        MonsterName::LouseDefensive
    }
}

fn roll_slaver(rng: &mut impl Rng) -> MonsterName {
    if rng.random_bool(0.5) {
        MonsterName::SlaverRed
    } else {
        MonsterName::SlaverBlue
    }
}

fn roll_wildlife_weak(rng: &mut impl Rng) -> MonsterName {
    match rng.random_range(0..3) {
        0 => roll_louse(rng),
        1 => MonsterName::SlimeSpikeMedium,
        2 => MonsterName::SlimeAcidMedium,
        _ => unreachable!(),
    }
}

fn roll_wildlife_strong(rng: &mut impl Rng) -> MonsterName {
    if rng.random_bool(0.5) {
        MonsterName::FungiBeast
    } else {
        MonsterName::JawWorm
    }
}

fn roll_humanoid_strong(rng: &mut impl Rng) -> MonsterName {
    match rng.random_range(0..3) {
        0 => MonsterName::Cultist,
        1 => roll_slaver(rng),
        2 => MonsterName::Looter,
        _ => unreachable!(),
    }
}

// Two of each Shape; 3 Shapes and 4 Shapes take the first three or four after a shuffle
const SHAPE_POOL: [MonsterName; 6] = [
    MonsterName::Repulsor,
    MonsterName::Repulsor,
    MonsterName::Exploder,
    MonsterName::Exploder,
    MonsterName::Spiker,
    MonsterName::Spiker,
];

fn roll_shape(rng: &mut impl Rng) -> MonsterName {
    match rng.random_range(0..3) {
        0 => MonsterName::Spiker,
        1 => MonsterName::Repulsor,
        2 => MonsterName::Exploder,
        _ => unreachable!(),
    }
}

fn push_monster_spawn(effects: &mut Vec<(Option<usize>, Effect)>, name: MonsterName, slot: usize) {
    effects.push((
        None,
        Effect {
            effect_kind: EffectKind::MonsterSpawn {
                name,
                minion: false,
                slot,
            },
            target: None,
        },
    ));
}

// Queues the encounter's spawns, each into its roster slot, followed by `EffectKind::CombatStart`
pub fn spawn_encounter_monsters(state: &mut GameState, encounter: MonsterEncounter, elite: bool) {
    state.effect_buf.clear();
    let effects = &mut state.effect_buf;
    let rng = &mut state.rng;
    match encounter {
        MonsterEncounter::Cultist => push_monster_spawn(effects, MonsterName::Cultist, 0),
        MonsterEncounter::JawWorm => push_monster_spawn(effects, MonsterName::JawWorm, 0),
        MonsterEncounter::TwoLouse => {
            for slot in 0..2 {
                push_monster_spawn(effects, roll_louse(rng), slot);
            }
        }
        MonsterEncounter::SmallSlimes => {
            let (small, medium) = if rng.random_bool(0.5) {
                (MonsterName::SlimeSpikeSmall, MonsterName::SlimeAcidMedium)
            } else {
                (MonsterName::SlimeAcidSmall, MonsterName::SlimeSpikeMedium)
            };
            push_monster_spawn(effects, small, 0);
            push_monster_spawn(effects, medium, 1);
        }
        MonsterEncounter::BlueSlaver => push_monster_spawn(effects, MonsterName::SlaverBlue, 0),
        MonsterEncounter::RedSlaver => push_monster_spawn(effects, MonsterName::SlaverRed, 0),
        MonsterEncounter::Looter => push_monster_spawn(effects, MonsterName::Looter, 0),
        MonsterEncounter::TwoFungiBeasts => {
            push_monster_spawn(effects, MonsterName::FungiBeast, 0);
            push_monster_spawn(effects, MonsterName::FungiBeast, 1);
        }
        MonsterEncounter::ThreeLouse => {
            for slot in 0..3 {
                push_monster_spawn(effects, roll_louse(rng), slot);
            }
        }
        MonsterEncounter::LargeSlime => {
            let name = if rng.random_bool(0.5) {
                MonsterName::SlimeAcidLarge
            } else {
                MonsterName::SlimeSpikeLarge
            };

            // Slot 1 leaves slot 0 free for the split's left child
            push_monster_spawn(effects, name, 1);
        }
        MonsterEncounter::LotsOfSlimes => {
            let mut pool = [
                MonsterName::SlimeSpikeSmall,
                MonsterName::SlimeSpikeSmall,
                MonsterName::SlimeSpikeSmall,
                MonsterName::SlimeAcidSmall,
                MonsterName::SlimeAcidSmall,
            ];
            shuffle(&mut pool, rng);
            for (slot, &name) in pool.iter().enumerate() {
                push_monster_spawn(effects, name, slot);
            }
        }
        MonsterEncounter::GremlinGang => {
            let mut pool = GREMLIN_POOL;
            shuffle(&mut pool, rng);
            for (slot, &name) in pool[..4].iter().enumerate() {
                push_monster_spawn(effects, name, slot);
            }
        }
        MonsterEncounter::ExordiumThugs => {
            push_monster_spawn(effects, roll_wildlife_weak(rng), 0);
            push_monster_spawn(effects, roll_humanoid_strong(rng), 1);
        }
        MonsterEncounter::ExordiumWildlife => {
            push_monster_spawn(effects, roll_wildlife_strong(rng), 0);
            push_monster_spawn(effects, roll_wildlife_weak(rng), 1);
        }
        MonsterEncounter::GremlinNob => push_monster_spawn(effects, MonsterName::GremlinNob, 0),
        MonsterEncounter::Lagavulin => push_monster_spawn(effects, MonsterName::Lagavulin, 0),
        MonsterEncounter::ThreeSentries => {
            for slot in 0..3 {
                push_monster_spawn(effects, MonsterName::Sentry, slot);
            }
        }
        // Every Act 1 boss stands in slot 2, in its Boss Room as in Mind Bloom's I am War
        MonsterEncounter::TheGuardian => push_monster_spawn(effects, MonsterName::TheGuardian, 2),
        MonsterEncounter::Hexaghost => push_monster_spawn(effects, MonsterName::Hexaghost, 2),
        MonsterEncounter::SlimeBoss => {
            // Slot 2 leaves room for the Larges in slots 1 and 3, and for their splits
            push_monster_spawn(effects, MonsterName::SlimeBoss, 2)
        }
        MonsterEncounter::ThreeFungiBeasts => {
            for slot in 0..3 {
                push_monster_spawn(effects, MonsterName::FungiBeast, slot);
            }
        }
        MonsterEncounter::LagavulinEvent => {
            // The event copy starts awake: no sleep kit, and it opens with Siphon Soul
            push_monster_spawn(effects, MonsterName::Lagavulin, 0);
            for kind in [
                EffectKind::BlockSet { amount: 0 },
                EffectKind::ModifierRemove {
                    modifier_kind: ModifierKind::Asleep,
                },
                EffectKind::ModifierRemove {
                    modifier_kind: ModifierKind::Metallicize,
                },
            ] {
                effects.push((
                    None,
                    Effect {
                        effect_kind: kind,
                        target: Some(Target::Resolve(TARGET_MONSTERS_ALL)),
                    },
                ));
            }
        }
        MonsterEncounter::SphericGuardian => {
            push_monster_spawn(effects, MonsterName::SphericGuardian, 0)
        }
        MonsterEncounter::Chosen => push_monster_spawn(effects, MonsterName::Chosen, 0),
        MonsterEncounter::ShelledParasite => {
            push_monster_spawn(effects, MonsterName::ShelledParasite, 0)
        }
        MonsterEncounter::ThreeByrds => {
            for slot in 0..3 {
                push_monster_spawn(effects, MonsterName::Byrd, slot);
            }
        }
        MonsterEncounter::TwoThieves => {
            push_monster_spawn(effects, MonsterName::Looter, 0);
            push_monster_spawn(effects, MonsterName::Mugger, 1);
        }
        MonsterEncounter::SnakePlant => push_monster_spawn(effects, MonsterName::SnakePlant, 0),
        MonsterEncounter::CenturionAndHealer => {
            push_monster_spawn(effects, MonsterName::Centurion, 0);
            push_monster_spawn(effects, MonsterName::Healer, 1);
        }
        MonsterEncounter::Snecko => push_monster_spawn(effects, MonsterName::Snecko, 0),
        MonsterEncounter::CultistAndChosen => {
            push_monster_spawn(effects, MonsterName::Cultist, 0);
            push_monster_spawn(effects, MonsterName::Chosen, 1);
        }
        MonsterEncounter::ThreeCultists => {
            for slot in 0..3 {
                push_monster_spawn(effects, MonsterName::Cultist, slot);
            }
        }
        MonsterEncounter::ShelledParasiteAndFungi => {
            push_monster_spawn(effects, MonsterName::ShelledParasite, 0);
            push_monster_spawn(effects, MonsterName::FungiBeast, 1);
        }
        MonsterEncounter::ChosenAndByrds => {
            push_monster_spawn(effects, MonsterName::Byrd, 0);
            push_monster_spawn(effects, MonsterName::Chosen, 1);
        }
        MonsterEncounter::SentryAndSphere => {
            push_monster_spawn(effects, MonsterName::Sentry, 0);
            push_monster_spawn(effects, MonsterName::SphericGuardian, 1);
        }
        MonsterEncounter::GremlinLeader => {
            // Two weighted gremlins take the first two posts as Minions, then the leader
            for _ in 0..2 {
                effects.push((None, effect_from_template(EFFECT_GREMLIN_SUMMON)));
            }
            push_monster_spawn(effects, MonsterName::GremlinLeader, 3);
        }
        MonsterEncounter::Slavers => {
            push_monster_spawn(effects, MonsterName::SlaverBlue, 0);
            push_monster_spawn(effects, MonsterName::Taskmaster, 1);
            push_monster_spawn(effects, MonsterName::SlaverRed, 2);
        }
        MonsterEncounter::BookOfStabbing => {
            push_monster_spawn(effects, MonsterName::BookOfStabbing, 0)
        }
        MonsterEncounter::BronzeAutomaton => {
            // Slot 1 leaves slots 0 and 2 for the Orbs
            push_monster_spawn(effects, MonsterName::BronzeAutomaton, 1)
        }
        MonsterEncounter::TheCollector => {
            // Slot 2 leaves slots 0 and 1 for the Torch Heads
            push_monster_spawn(effects, MonsterName::TheCollector, 2)
        }
        MonsterEncounter::Champ => push_monster_spawn(effects, MonsterName::Champ, 0),
        MonsterEncounter::OrbWalker => push_monster_spawn(effects, MonsterName::OrbWalker, 0),
        MonsterEncounter::ThreeDarklings => {
            for slot in 0..3 {
                push_monster_spawn(effects, MonsterName::Darkling, slot);
            }
        }
        MonsterEncounter::ThreeShapes => {
            let mut pool = SHAPE_POOL;
            shuffle(&mut pool, rng);
            for (slot, &name) in pool[..3].iter().enumerate() {
                push_monster_spawn(effects, name, slot);
            }
        }
        MonsterEncounter::FourShapes => {
            let mut pool = SHAPE_POOL;
            shuffle(&mut pool, rng);
            for (slot, &name) in pool[..4].iter().enumerate() {
                push_monster_spawn(effects, name, slot);
            }
        }
        MonsterEncounter::JawWormHorde => {
            for slot in 0..3 {
                push_monster_spawn(effects, MonsterName::JawWormHard, slot);
            }
        }
        MonsterEncounter::Maw => push_monster_spawn(effects, MonsterName::Maw, 0),
        MonsterEncounter::SphereAndTwoShapes => {
            push_monster_spawn(effects, roll_shape(rng), 0);
            push_monster_spawn(effects, roll_shape(rng), 1);
            push_monster_spawn(effects, MonsterName::SphericGuardian, 2);
        }
        MonsterEncounter::DonuAndDeca => {
            push_monster_spawn(effects, MonsterName::Deca, 0);
            push_monster_spawn(effects, MonsterName::Donu, 1);
        }
        MonsterEncounter::TimeEater => push_monster_spawn(effects, MonsterName::TimeEater, 0),
        MonsterEncounter::AwakenedOne => {
            push_monster_spawn(effects, MonsterName::Cultist, 0);
            push_monster_spawn(effects, MonsterName::Cultist, 1);
            push_monster_spawn(effects, MonsterName::AwakenedOne, 2);
        }
        MonsterEncounter::Transient => push_monster_spawn(effects, MonsterName::Transient, 0),
        MonsterEncounter::WrithingMass => push_monster_spawn(effects, MonsterName::WrithingMass, 0),
        MonsterEncounter::GiantHead => push_monster_spawn(effects, MonsterName::GiantHead, 0),
        MonsterEncounter::Nemesis => push_monster_spawn(effects, MonsterName::Nemesis, 0),
        MonsterEncounter::Reptomancer => {
            // The opening daggers hold the first two posts, slots 1 and 4, around Reptomancer's slot 2
            push_monster_spawn(effects, MonsterName::SnakeDagger, 1);
            push_monster_spawn(effects, MonsterName::Reptomancer, 2);
            push_monster_spawn(effects, MonsterName::SnakeDagger, 4);
        }
        MonsterEncounter::SpireGrowth => push_monster_spawn(effects, MonsterName::SpireGrowth, 0),
        MonsterEncounter::ShieldAndSpear => {
            push_monster_spawn(effects, MonsterName::SpireShield, 0);
            push_monster_spawn(effects, MonsterName::SpireSpear, 1);

            // The Character opens between the pair; the Shield behind it spawns holding Back Attack
            effects.push((
                None,
                Effect {
                    effect_kind: EffectKind::ModifierDelta {
                        modifier_kind: ModifierKind::Surrounded,
                        stacks: 1,
                    },
                    target: Some(Target::Resolve(TARGET_CHARACTER)),
                },
            ));
        }
        MonsterEncounter::CorruptHeart => push_monster_spawn(effects, MonsterName::CorruptHeart, 0),
    }

    effects.push((
        None,
        Effect {
            effect_kind: EffectKind::CombatStart { elite },
            target: None,
        },
    ));
    flush_effects_from_buf_to_queue_front(state);
}
