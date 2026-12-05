use crate::effect::EffectKind;
use crate::effect::EffectTemplate;
use crate::effect::TARGET_SOURCE;
use crate::entity::IntentKind;
use crate::modifier::ModifierKind;
use crate::monsters::MonsterMoveTemplate;
use crate::monsters::MonsterTemplate;
use crate::monsters::make_monster_move_template;
use crate::monsters::modifier_fixed;
use crate::monsters::move_attack;
use crate::types::MonsterKind;
use crate::types::MonsterName;
use rand::Rng;

static MOVE_MUG_10: MonsterMoveTemplate = move_attack("Mug", 10, 1);
static MOVE_MUG_11: MonsterMoveTemplate = move_attack("Mug", 11, 1);
static MOVE_LUNGE_12: MonsterMoveTemplate = move_attack("Lunge", 12, 1);
static MOVE_LUNGE_14: MonsterMoveTemplate = move_attack("Lunge", 14, 1);
static MOVE_SMOKE_BOMB: MonsterMoveTemplate = make_monster_move_template(
    "Smoke Bomb",
    &[EffectTemplate {
        effect_kind: EffectKind::BlockGain { amount: 6 },
        target_rule: Some(TARGET_SOURCE),
    }],
    IntentKind::Block,
);
static MOVE_ESCAPE: MonsterMoveTemplate = make_monster_move_template(
    "Escape",
    &[EffectTemplate {
        effect_kind: EffectKind::MonsterEscape,
        target_rule: Some(TARGET_SOURCE),
    }],
    IntentKind::Escape,
);

static MOVES_ASC0: [MonsterMoveTemplate; 4] =
    [MOVE_MUG_10, MOVE_LUNGE_12, MOVE_SMOKE_BOMB, MOVE_ESCAPE];
static MOVES_ASC2: [MonsterMoveTemplate; 4] =
    [MOVE_MUG_11, MOVE_LUNGE_14, MOVE_SMOKE_BOMB, MOVE_ESCAPE];

const IDX_MOVE_MUG: usize = 0;
const IDX_MOVE_LUNGE: usize = 1;
const IDX_MOVE_SMOKE_BOMB: usize = 2;
const IDX_MOVE_ESCAPE: usize = 3;

pub static LOOTER: MonsterTemplate = MonsterTemplate {
    name: MonsterName::Looter,
    kind: MonsterKind::Normal,
    health_tiers: &[(0, (44, 48)), (7, (46, 50))],
    block_tiers: &[],
    move_tiers: &[(0, &[&MOVES_ASC0]), (2, &[&MOVES_ASC2])],
    modifier_tiers: &[
        (0, &[modifier_fixed(ModifierKind::Thievery, 15)]),
        (17, &[modifier_fixed(ModifierKind::Thievery, 20)]),
    ],
};

pub fn get_next_move_looter(
    move_current: Option<usize>,
    move_history: &[u8],
    rng: &mut impl Rng,
) -> usize {
    if move_current.is_none() {
        return IDX_MOVE_MUG;
    }
    let move_last = *move_history
        .last()
        .expect("`move_history` cannot be empty here") as usize;

    match move_last {
        IDX_MOVE_MUG => {
            // Count of Mug + Lunge in history (the "slash_count")
            let slash_count = move_history
                .iter()
                .filter(|&&m| m == IDX_MOVE_MUG as u8 || m == IDX_MOVE_LUNGE as u8)
                .count();
            if slash_count < 2 {
                IDX_MOVE_MUG
            } else if rng.random_bool(0.5) {
                IDX_MOVE_SMOKE_BOMB
            } else {
                IDX_MOVE_LUNGE
            }
        }
        IDX_MOVE_LUNGE => IDX_MOVE_SMOKE_BOMB,
        IDX_MOVE_SMOKE_BOMB => IDX_MOVE_ESCAPE,
        IDX_MOVE_ESCAPE => IDX_MOVE_ESCAPE,
        _ => unreachable!("Looter unexpected move idx: {move_last}"),
    }
}
