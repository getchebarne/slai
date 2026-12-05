use crate::effect::EffectKind;
use crate::effect::EffectTemplate;
use crate::effect::TARGET_CHARACTER;
use crate::effect::TARGET_SOURCE;
use crate::entity::IntentKind;
use crate::modifier::ModifierKind;
use crate::modifier::Modifiers;
use crate::modifier::has_modifier;
use crate::monsters::MonsterMoveTemplate;
use crate::monsters::MonsterTemplate;
use crate::monsters::make_monster_move_template;
use crate::monsters::modifier_fixed;
use crate::monsters::move_attack;
use crate::types::MonsterKind;
use crate::types::MonsterName;

// Siphon Soul: equal Strength and Dexterity drain
const fn move_siphon_soul(stacks: i16) -> MonsterMoveTemplate {
    make_monster_move_template(
        "Siphon Soul",
        &[
            EffectTemplate {
                effect_kind: EffectKind::ModifierDelta {
                    modifier_kind: ModifierKind::Dexterity,
                    stacks,
                },
                target_rule: Some(TARGET_CHARACTER),
            },
            EffectTemplate {
                effect_kind: EffectKind::ModifierDelta {
                    modifier_kind: ModifierKind::Strength,
                    stacks,
                },
                target_rule: Some(TARGET_CHARACTER),
            },
        ],
        IntentKind::DebuffPowerful,
    )
}

// The Metallicize its sleep kit opens with, and sheds on waking
pub const METALLICIZE_SLEEP: i16 = 8;

static MOVE_SLEEP: MonsterMoveTemplate =
    make_monster_move_template("Sleep", &[], IntentKind::Sleep);
static MOVE_WAKE_UP: MonsterMoveTemplate = make_monster_move_template(
    "Wake up",
    &[
        EffectTemplate {
            effect_kind: EffectKind::ModifierRemove {
                modifier_kind: ModifierKind::Asleep,
            },
            target_rule: Some(TARGET_SOURCE),
        },
        EffectTemplate {
            effect_kind: EffectKind::ModifierDelta {
                modifier_kind: ModifierKind::Metallicize,
                stacks: -METALLICIZE_SLEEP,
            },
            target_rule: Some(TARGET_SOURCE),
        },
    ],
    IntentKind::Sleep,
);
static MOVE_STUNNED: MonsterMoveTemplate =
    make_monster_move_template("Stunned", &[], IntentKind::Stunned);
static MOVE_ATTACK_18: MonsterMoveTemplate = move_attack("Attack", 18, 1);
static MOVE_ATTACK_20: MonsterMoveTemplate = move_attack("Attack", 20, 1);
static MOVE_SIPHON_SOUL_1: MonsterMoveTemplate = move_siphon_soul(-1);
static MOVE_SIPHON_SOUL_2: MonsterMoveTemplate = move_siphon_soul(-2);

static MOVES_ASC0: [MonsterMoveTemplate; 5] = [
    MOVE_SLEEP,
    MOVE_WAKE_UP,
    MOVE_STUNNED,
    MOVE_ATTACK_18,
    MOVE_SIPHON_SOUL_1,
];
static MOVES_ASC3: [MonsterMoveTemplate; 5] = [
    MOVE_SLEEP,
    MOVE_WAKE_UP,
    MOVE_STUNNED,
    MOVE_ATTACK_20,
    MOVE_SIPHON_SOUL_1,
];
static MOVES_ASC18: [MonsterMoveTemplate; 5] = [
    MOVE_SLEEP,
    MOVE_WAKE_UP,
    MOVE_STUNNED,
    MOVE_ATTACK_20,
    MOVE_SIPHON_SOUL_2,
];

pub const IDX_MOVE_SLEEP: usize = 0;
pub const IDX_MOVE_WAKE_UP: usize = 1;
pub const IDX_MOVE_STUNNED: usize = 2;
const IDX_MOVE_ATTACK: usize = 3;
const IDX_MOVE_SIPHON: usize = 4;

pub static LAGAVULIN: MonsterTemplate = MonsterTemplate {
    name: MonsterName::Lagavulin,
    kind: MonsterKind::Elite,
    health_tiers: &[(0, (109, 111)), (8, (112, 115))],
    block_tiers: &[(0, 8)],
    move_tiers: &[
        (0, &[&MOVES_ASC0]),
        (3, &[&MOVES_ASC3]),
        (18, &[&MOVES_ASC18]),
    ],
    modifier_tiers: &[(
        0,
        &[
            modifier_fixed(ModifierKind::Asleep, 1),
            modifier_fixed(ModifierKind::Metallicize, METALLICIZE_SLEEP),
        ],
    )],
};

pub fn get_next_move_lagavulin(
    move_current: Option<usize>,
    move_history: &[u8],
    modifiers: &Modifiers,
) -> usize {
    // Combat start: Sleep, or Siphon Soul for the event copy that starts awake
    if move_current.is_none() {
        return if has_modifier(modifiers, ModifierKind::Asleep) {
            IDX_MOVE_SLEEP
        } else {
            IDX_MOVE_SIPHON
        };
    }

    if has_modifier(modifiers, ModifierKind::Asleep) {
        // Count trailing Sleep moves in history
        let trailing_sleeps = move_history
            .iter()
            .rev()
            .take_while(|&&m| m == IDX_MOVE_SLEEP as u8)
            .count();
        if trailing_sleeps < 2 {
            IDX_MOVE_SLEEP
        } else {
            IDX_MOVE_WAKE_UP
        }
    } else {
        // Awake rotation: 2 Attacks then Siphon Soul
        let trailing_attacks = move_history
            .iter()
            .rev()
            .take_while(|&&m| m == IDX_MOVE_ATTACK as u8)
            .count();
        if trailing_attacks >= 2 {
            IDX_MOVE_SIPHON
        } else {
            IDX_MOVE_ATTACK
        }
    }
}
