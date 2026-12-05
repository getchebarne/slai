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
use crate::monsters::modifier_fixed;
use crate::monsters::move_attack;
use crate::monsters::move_attack_debuff;
use crate::monsters::move_block;
use crate::types::MonsterKind;
use crate::types::MonsterName;

const START_BLOCK: u16 = 40;

// Harden: block first, then the hit
const fn move_harden(damage: u16) -> MonsterMoveTemplate {
    make_monster_move_template(
        "Harden",
        &[
            EffectTemplate {
                effect_kind: EffectKind::BlockGain { amount: 15 },
                target_rule: Some(TARGET_SOURCE),
            },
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
        ],
        IntentKind::AttackBlock,
    )
}

static MOVE_SLAM_10: MonsterMoveTemplate = move_attack("Slam", 10, 2);
static MOVE_SLAM_11: MonsterMoveTemplate = move_attack("Slam", 11, 2);
static MOVE_ACTIVATE_25: MonsterMoveTemplate = move_block("Activate", 25);
static MOVE_ACTIVATE_35: MonsterMoveTemplate = move_block("Activate", 35);
static MOVE_HARDEN_10: MonsterMoveTemplate = move_harden(10);
static MOVE_HARDEN_11: MonsterMoveTemplate = move_harden(11);
static MOVE_FRAIL_ATTACK_10: MonsterMoveTemplate =
    move_attack_debuff("Attack/Debuff", 10, ModifierKind::Frail, 5);
static MOVE_FRAIL_ATTACK_11: MonsterMoveTemplate =
    move_attack_debuff("Attack/Debuff", 11, ModifierKind::Frail, 5);

static MOVES_ASC0: [MonsterMoveTemplate; 4] = [
    MOVE_SLAM_10,
    MOVE_ACTIVATE_25,
    MOVE_HARDEN_10,
    MOVE_FRAIL_ATTACK_10,
];
static MOVES_ASC2: [MonsterMoveTemplate; 4] = [
    MOVE_SLAM_11,
    MOVE_ACTIVATE_25,
    MOVE_HARDEN_11,
    MOVE_FRAIL_ATTACK_11,
];
static MOVES_ASC17: [MonsterMoveTemplate; 4] = [
    MOVE_SLAM_11,
    MOVE_ACTIVATE_35,
    MOVE_HARDEN_11,
    MOVE_FRAIL_ATTACK_11,
];

const IDX_MOVE_SLAM: usize = 0;
const IDX_MOVE_ACTIVATE: usize = 1;
const IDX_MOVE_HARDEN: usize = 2;
const IDX_MOVE_FRAIL_ATTACK: usize = 3;

pub static SPHERIC_GUARDIAN: MonsterTemplate = MonsterTemplate {
    name: MonsterName::SphericGuardian,
    kind: MonsterKind::Normal,
    health_tiers: &[(0, (20, 20))],
    block_tiers: &[(0, START_BLOCK)],
    move_tiers: &[
        (0, &[&MOVES_ASC0]),
        (2, &[&MOVES_ASC2]),
        (17, &[&MOVES_ASC17]),
    ],
    modifier_tiers: &[(
        0,
        &[
            modifier_fixed(ModifierKind::Barricade, 1),
            modifier_fixed(ModifierKind::Artifact, 3),
        ],
    )],
};

// Fully deterministic: Activate, Frail Attack, then Slam/Harden alternating
pub fn get_next_move_spheric_guardian(move_history: &[u8]) -> usize {
    match move_history.len() {
        0 => IDX_MOVE_ACTIVATE,
        1 => IDX_MOVE_FRAIL_ATTACK,
        n if move_history[n - 1] as usize == IDX_MOVE_SLAM => IDX_MOVE_HARDEN,
        _ => IDX_MOVE_SLAM,
    }
}
