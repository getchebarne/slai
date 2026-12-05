use crate::effect::EffectKind;
use crate::effect::EffectTemplate;
use crate::effect::ScaledAt;
use crate::effect::TARGET_CHARACTER;
use crate::effect::TARGET_MONSTERS_ALL;
use crate::effect::TARGET_SOURCE;
use crate::entity::IntentKind;
use crate::modifier::ModifierKind;
use crate::monsters::MonsterMoveTemplate;
use crate::monsters::MonsterTemplate;
use crate::monsters::make_monster_move_template;
use crate::monsters::modifier_fixed;
use crate::monsters::move_attack_debuff;
use crate::types::MonsterKind;
use crate::types::MonsterName;
use rand::Rng;

// Smash: one hit, then the Shield gains block equal to the hit as computed
const fn move_smash(damage: u16) -> MonsterMoveTemplate {
    make_monster_move_template(
        "Smash",
        &[EffectTemplate {
            effect_kind: EffectKind::DamagePhysical {
                amount: damage,
                instances: 1,
                lifesteal: false,
                if_poisoned: false,
                block_from_hit: true,
                scaled_at: ScaledAt::Now,
            },
            target_rule: Some(TARGET_CHARACTER),
        }],
        IntentKind::AttackBlock,
    )
}

// The A18 Smash: one hit, then a flat 99 block on the Shield
static MOVE_SMASH_38_BLOCK_99: MonsterMoveTemplate = make_monster_move_template(
    "Smash",
    &[
        EffectTemplate {
            effect_kind: EffectKind::DamagePhysical {
                amount: 38,
                instances: 1,
                lifesteal: false,
                if_poisoned: false,
                block_from_hit: false,
                scaled_at: ScaledAt::Now,
            },
            target_rule: Some(TARGET_CHARACTER),
        },
        EffectTemplate {
            effect_kind: EffectKind::BlockGain { amount: 99 },
            target_rule: Some(TARGET_SOURCE),
        },
    ],
    IntentKind::AttackBlock,
);

// Fortify: 30 block to every living Monster, the Shield included
static MOVE_FORTIFY: MonsterMoveTemplate = make_monster_move_template(
    "Fortify",
    &[EffectTemplate {
        effect_kind: EffectKind::BlockGain { amount: 30 },
        target_rule: Some(TARGET_MONSTERS_ALL),
    }],
    IntentKind::Block,
);

static MOVE_BASH_12: MonsterMoveTemplate =
    move_attack_debuff("Bash", 12, ModifierKind::Strength, -1);
static MOVE_BASH_14: MonsterMoveTemplate =
    move_attack_debuff("Bash", 14, ModifierKind::Strength, -1);
static MOVE_SMASH_34: MonsterMoveTemplate = move_smash(34);
static MOVE_SMASH_38: MonsterMoveTemplate = move_smash(38);

static MOVES_ASC0: [MonsterMoveTemplate; 3] = [MOVE_BASH_12, MOVE_FORTIFY, MOVE_SMASH_34];
static MOVES_ASC3: [MonsterMoveTemplate; 3] = [MOVE_BASH_14, MOVE_FORTIFY, MOVE_SMASH_38];
static MOVES_ASC18: [MonsterMoveTemplate; 3] = [MOVE_BASH_14, MOVE_FORTIFY, MOVE_SMASH_38_BLOCK_99];

const IDX_MOVE_BASH: usize = 0;
const IDX_MOVE_FORTIFY: usize = 1;
const IDX_MOVE_SMASH: usize = 2;

pub static SPIRE_SHIELD: MonsterTemplate = MonsterTemplate {
    name: MonsterName::SpireShield,
    kind: MonsterKind::Elite,
    health_tiers: &[(0, (110, 110)), (8, (125, 125))],
    block_tiers: &[],
    move_tiers: &[
        (0, &[&MOVES_ASC0]),
        (3, &[&MOVES_ASC3]),
        (18, &[&MOVES_ASC18]),
    ],
    // The fight opens with the Character facing the Spear, so the Shield stands behind it
    modifier_tiers: &[
        (
            0,
            &[
                modifier_fixed(ModifierKind::Artifact, 1),
                modifier_fixed(ModifierKind::BackAttack, 1),
            ],
        ),
        (
            18,
            &[
                modifier_fixed(ModifierKind::Artifact, 2),
                modifier_fixed(ModifierKind::BackAttack, 1),
            ],
        ),
    ],
};

// A three-move cycle: a coin picks Fortify or Bash, the next move is the other one, then Smash
pub fn get_next_move_spire_shield(move_history: &[u8], rng: &mut impl Rng) -> usize {
    // The moves since the last Smash place the pick in its cycle
    let moves_in_cycle = move_history
        .iter()
        .rev()
        .take_while(|&&idx_move| idx_move as usize != IDX_MOVE_SMASH)
        .count();
    let move_last = move_history
        .last()
        .copied()
        .map(|idx_move| idx_move as usize);
    match moves_in_cycle {
        0 => {
            if rng.random_bool(0.5) {
                IDX_MOVE_FORTIFY
            } else {
                IDX_MOVE_BASH
            }
        }
        1 => {
            if move_last == Some(IDX_MOVE_BASH) {
                IDX_MOVE_FORTIFY
            } else {
                IDX_MOVE_BASH
            }
        }
        _ => IDX_MOVE_SMASH,
    }
}
