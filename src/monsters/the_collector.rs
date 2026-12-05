use crate::consts::MAX_MONSTER_MOVES;
use crate::consts::MAX_MONSTERS;
use crate::effect::EffectKind;
use crate::effect::EffectTemplate;
use crate::effect::TARGET_CHARACTER;
use crate::effect::TARGET_MONSTERS_ALL;
use crate::effect::TARGET_SOURCE;
use crate::entity::Entity;
use crate::entity::IntentKind;
use crate::modifier::ModifierKind;
use crate::monsters::MonsterMoveTemplate;
use crate::monsters::MonsterTemplate;
use crate::monsters::count_monsters_named;
use crate::monsters::make_monster_move_template;
use crate::monsters::move_attack;
use crate::types::MonsterKind;
use crate::types::MonsterName;
use rand::Rng;

// The two Torch Head posts' slots, in fill order, both left of the Collector's slot 2
const TORCH_HEAD_POSTS: [usize; 2] = [1, 0];

const fn torch_head_spawn(slot: usize) -> EffectTemplate {
    EffectTemplate {
        effect_kind: EffectKind::MonsterSpawn {
            name: MonsterName::TorchHead,
            minion: false,
            slot,
        },
        target_rule: None,
    }
}

// Spawn and Revive refill both posts: a post still held by a living Torch Head fizzles its spawn
const fn move_torch_head_spawn(name: &'static str) -> MonsterMoveTemplate {
    make_monster_move_template(
        name,
        &[
            torch_head_spawn(TORCH_HEAD_POSTS[0]),
            torch_head_spawn(TORCH_HEAD_POSTS[1]),
        ],
        IntentKind::Unknown,
    )
}

static MOVE_SPAWN: MonsterMoveTemplate = move_torch_head_spawn("Spawn");
static MOVE_REVIVE: MonsterMoveTemplate = move_torch_head_spawn("Revive");

// Buff: block for the Collector, Strength for the whole side
const fn move_buff_side(block: u16, strength: i16) -> MonsterMoveTemplate {
    make_monster_move_template(
        "Buff",
        &[
            EffectTemplate {
                effect_kind: EffectKind::BlockGain { amount: block },
                target_rule: Some(TARGET_SOURCE),
            },
            EffectTemplate {
                effect_kind: EffectKind::ModifierDelta {
                    modifier_kind: ModifierKind::Strength,
                    stacks: strength,
                },
                target_rule: Some(TARGET_MONSTERS_ALL),
            },
        ],
        IntentKind::BlockBuff,
    )
}

// Mega Debuff: Weak, Vulnerable and Frail all at once
const fn move_mega_debuff(stacks: i16) -> MonsterMoveTemplate {
    make_monster_move_template(
        "Mega Debuff",
        &[
            EffectTemplate {
                effect_kind: EffectKind::ModifierDelta {
                    modifier_kind: ModifierKind::Weak,
                    stacks,
                },
                target_rule: Some(TARGET_CHARACTER),
            },
            EffectTemplate {
                effect_kind: EffectKind::ModifierDelta {
                    modifier_kind: ModifierKind::Vulnerable,
                    stacks,
                },
                target_rule: Some(TARGET_CHARACTER),
            },
            EffectTemplate {
                effect_kind: EffectKind::ModifierDelta {
                    modifier_kind: ModifierKind::Frail,
                    stacks,
                },
                target_rule: Some(TARGET_CHARACTER),
            },
        ],
        IntentKind::DebuffPowerful,
    )
}

static MOVE_FIREBALL_18: MonsterMoveTemplate = move_attack("Fireball", 18, 1);
static MOVE_FIREBALL_21: MonsterMoveTemplate = move_attack("Fireball", 21, 1);

static MOVES_ASC0: [MonsterMoveTemplate; 5] = [
    MOVE_SPAWN,
    MOVE_FIREBALL_18,
    move_buff_side(15, 3),
    move_mega_debuff(3),
    MOVE_REVIVE,
];
static MOVES_ASC4: [MonsterMoveTemplate; 5] = [
    MOVE_SPAWN,
    MOVE_FIREBALL_21,
    move_buff_side(15, 4),
    move_mega_debuff(3),
    MOVE_REVIVE,
];
static MOVES_ASC9: [MonsterMoveTemplate; 5] = [
    MOVE_SPAWN,
    MOVE_FIREBALL_21,
    move_buff_side(18, 4),
    move_mega_debuff(3),
    MOVE_REVIVE,
];
static MOVES_ASC19: [MonsterMoveTemplate; 5] = [
    MOVE_SPAWN,
    MOVE_FIREBALL_21,
    move_buff_side(23, 5),
    move_mega_debuff(5),
    MOVE_REVIVE,
];

const IDX_MOVE_SPAWN: usize = 0;
const IDX_MOVE_FIREBALL: usize = 1;
const IDX_MOVE_BUFF: usize = 2;
pub const IDX_MOVE_MEGA_DEBUFF: usize = 3;
const IDX_MOVE_REVIVE: usize = 4;

pub static THE_COLLECTOR: MonsterTemplate = MonsterTemplate {
    name: MonsterName::TheCollector,
    kind: MonsterKind::Boss,
    health_tiers: &[(0, (282, 282)), (9, (300, 300))],
    block_tiers: &[],
    move_tiers: &[
        (0, &[&MOVES_ASC0]),
        (4, &[&MOVES_ASC4]),
        (9, &[&MOVES_ASC9]),
        (19, &[&MOVES_ASC19]),
    ],
    modifier_tiers: &[],
};

pub fn get_next_move_the_collector(
    move_history: &[u8],
    move_uses: &[u8; MAX_MONSTER_MOVES],
    entities: &[Entity],
    id_monsters: &[Option<usize>; MAX_MONSTERS],
    rng: &mut impl Rng,
) -> usize {
    let torch_heads_alive = count_monsters_named(entities, id_monsters, MonsterName::TorchHead);

    if move_history.is_empty() {
        return IDX_MOVE_SPAWN;
    }

    // The ultimate lands once, guaranteed on the fourth turn
    let ult_used = move_uses[IDX_MOVE_MEGA_DEBUFF] > 0;
    if move_history.len() >= 3 && !ult_used {
        return IDX_MOVE_MEGA_DEBUFF;
    }

    let move_last = *move_history.last().unwrap() as usize;
    let roll = rng.random_range(0..=99);
    if roll <= 25 && torch_heads_alive < TORCH_HEAD_POSTS.len() && move_last != IDX_MOVE_REVIVE {
        IDX_MOVE_REVIVE
    } else if roll <= 70
        && !move_history.ends_with(&[IDX_MOVE_FIREBALL as u8, IDX_MOVE_FIREBALL as u8])
    {
        IDX_MOVE_FIREBALL
    } else if move_last == IDX_MOVE_BUFF {
        IDX_MOVE_FIREBALL
    } else {
        IDX_MOVE_BUFF
    }
}
