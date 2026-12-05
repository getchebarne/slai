use crate::consts::MAX_MONSTER_MOVES;
use crate::effect::EffectKind;
use crate::effect::EffectTemplate;
use crate::effect::ScaledAt;
use crate::effect::TARGET_CHARACTER;
use crate::effect::TARGET_SOURCE;
use crate::entity::IntentKind;
use crate::modifier::ModifierKind;
use crate::monsters::MonsterMoveTemplate;
use crate::monsters::MonsterTemplate;
use crate::monsters::make_monster_move_template;
use crate::monsters::move_attack;
use crate::monsters::move_buff;
use crate::types::MonsterKind;
use crate::types::MonsterName;
use rand::Rng;

// Defensive Stance: block plus Metallicize
const fn move_defensive_stance(block: u16, metallicize: i16) -> MonsterMoveTemplate {
    make_monster_move_template(
        "Defensive Stance",
        &[
            EffectTemplate {
                effect_kind: EffectKind::BlockGain { amount: block },
                target_rule: Some(TARGET_SOURCE),
            },
            EffectTemplate {
                effect_kind: EffectKind::ModifierDelta {
                    modifier_kind: ModifierKind::Metallicize,
                    stacks: metallicize,
                },
                target_rule: Some(TARGET_SOURCE),
            },
        ],
        IntentKind::BlockBuff,
    )
}

// Face Slap: damage plus Frail and Vulnerable
const fn move_face_slap(damage: u16) -> MonsterMoveTemplate {
    make_monster_move_template(
        "Face Slap",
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
                    modifier_kind: ModifierKind::Frail,
                    stacks: 2,
                },
                target_rule: Some(TARGET_CHARACTER),
            },
            EffectTemplate {
                effect_kind: EffectKind::ModifierDelta {
                    modifier_kind: ModifierKind::Vulnerable,
                    stacks: 2,
                },
                target_rule: Some(TARGET_CHARACTER),
            },
        ],
        IntentKind::AttackDebuff,
    )
}

// Taunt: Weak and Vulnerable
static MOVE_TAUNT: MonsterMoveTemplate = make_monster_move_template(
    "Taunt",
    &[
        EffectTemplate {
            effect_kind: EffectKind::ModifierDelta {
                modifier_kind: ModifierKind::Weak,
                stacks: 2,
            },
            target_rule: Some(TARGET_CHARACTER),
        },
        EffectTemplate {
            effect_kind: EffectKind::ModifierDelta {
                modifier_kind: ModifierKind::Vulnerable,
                stacks: 2,
            },
            target_rule: Some(TARGET_CHARACTER),
        },
    ],
    IntentKind::Debuff,
);

// Anger: shed every debuff and surge Strength
const fn move_anger(strength: i16) -> MonsterMoveTemplate {
    make_monster_move_template(
        "Anger",
        &[
            EffectTemplate {
                effect_kind: EffectKind::DebuffsClear,
                target_rule: Some(TARGET_SOURCE),
            },
            EffectTemplate {
                effect_kind: EffectKind::ModifierDelta {
                    modifier_kind: ModifierKind::Strength,
                    stacks: strength,
                },
                target_rule: Some(TARGET_SOURCE),
            },
        ],
        IntentKind::Buff,
    )
}

static MOVE_HEAVY_SLASH_16: MonsterMoveTemplate = move_attack("Heavy Slash", 16, 1);
static MOVE_HEAVY_SLASH_18: MonsterMoveTemplate = move_attack("Heavy Slash", 18, 1);
static MOVE_EXECUTE: MonsterMoveTemplate = move_attack("Execute", 10, 2);

static MOVES_ASC0: [MonsterMoveTemplate; 7] = [
    MOVE_HEAVY_SLASH_16,
    move_defensive_stance(15, 5),
    MOVE_EXECUTE,
    move_face_slap(12),
    move_buff("Gloat", ModifierKind::Strength, 2),
    MOVE_TAUNT,
    move_anger(6),
];
static MOVES_ASC4: [MonsterMoveTemplate; 7] = [
    MOVE_HEAVY_SLASH_18,
    move_defensive_stance(15, 5),
    MOVE_EXECUTE,
    move_face_slap(14),
    move_buff("Gloat", ModifierKind::Strength, 3),
    MOVE_TAUNT,
    move_anger(9),
];
static MOVES_ASC9: [MonsterMoveTemplate; 7] = [
    MOVE_HEAVY_SLASH_18,
    move_defensive_stance(18, 6),
    MOVE_EXECUTE,
    move_face_slap(14),
    move_buff("Gloat", ModifierKind::Strength, 3),
    MOVE_TAUNT,
    move_anger(9),
];
static MOVES_ASC19: [MonsterMoveTemplate; 7] = [
    MOVE_HEAVY_SLASH_18,
    move_defensive_stance(20, 7),
    MOVE_EXECUTE,
    move_face_slap(14),
    move_buff("Gloat", ModifierKind::Strength, 4),
    MOVE_TAUNT,
    move_anger(12),
];

const IDX_MOVE_HEAVY_SLASH: usize = 0;
const IDX_MOVE_DEFENSIVE_STANCE: usize = 1;
const IDX_MOVE_EXECUTE: usize = 2;
const IDX_MOVE_FACE_SLAP: usize = 3;
const IDX_MOVE_GLOAT: usize = 4;
const IDX_MOVE_TAUNT: usize = 5;
pub const IDX_MOVE_ANGER: usize = 6;

pub static CHAMP: MonsterTemplate = MonsterTemplate {
    name: MonsterName::Champ,
    kind: MonsterKind::Boss,
    health_tiers: &[(0, (420, 420)), (9, (440, 440))],
    block_tiers: &[],
    move_tiers: &[
        (0, &[&MOVES_ASC0]),
        (4, &[&MOVES_ASC4]),
        (9, &[&MOVES_ASC9]),
        (19, &[&MOVES_ASC19]),
    ],
    modifier_tiers: &[],
};

pub fn get_next_move_champ(
    move_history: &[u8],
    move_uses: &[u8; MAX_MONSTER_MOVES],
    health: u16,
    health_max: u16,
    ascension_level: u8,
    rng: &mut impl Rng,
) -> usize {
    let threshold_reached = move_uses[IDX_MOVE_ANGER] > 0;

    // Below half HP the Champ rages once, then Executes every chance it gets
    if health < health_max / 2 && !threshold_reached {
        return IDX_MOVE_ANGER;
    }
    if threshold_reached
        && !move_history
            .iter()
            .rev()
            .take(2)
            .any(|&idx_move| idx_move as usize == IDX_MOVE_EXECUTE)
    {
        return IDX_MOVE_EXECUTE;
    }

    // Pre-threshold, Taunt lands every fourth turn
    let turns_since_taunt = move_history
        .iter()
        .rposition(|&idx_move| idx_move as usize == IDX_MOVE_TAUNT)
        .map_or(move_history.len(), |pos| move_history.len() - pos - 1);
    if !threshold_reached && turns_since_taunt == 3 {
        return IDX_MOVE_TAUNT;
    }

    let move_last = move_history
        .last()
        .copied()
        .map(|idx_move| idx_move as usize);
    let roll = rng.random_range(0..=99);
    let forge_roll_max = if ascension_level >= 19 { 30 } else { 15 };
    let forge_times = move_uses[IDX_MOVE_DEFENSIVE_STANCE];

    if move_last != Some(IDX_MOVE_DEFENSIVE_STANCE) && forge_times < 2 && roll <= forge_roll_max {
        IDX_MOVE_DEFENSIVE_STANCE
    } else if move_last != Some(IDX_MOVE_GLOAT)
        && move_last != Some(IDX_MOVE_DEFENSIVE_STANCE)
        && roll <= 30
    {
        IDX_MOVE_GLOAT
    } else if move_last != Some(IDX_MOVE_FACE_SLAP) && roll <= 55 {
        IDX_MOVE_FACE_SLAP
    } else if move_last == Some(IDX_MOVE_HEAVY_SLASH) {
        IDX_MOVE_FACE_SLAP
    } else {
        IDX_MOVE_HEAVY_SLASH
    }
}
