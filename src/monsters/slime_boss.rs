use crate::effect::EffectKind;
use crate::effect::EffectTemplate;
use crate::entity::IntentKind;
use crate::modifier::ModifierKind;
use crate::monsters::MonsterMoveTemplate;
use crate::monsters::MonsterTemplate;
use crate::monsters::make_monster_move_template;
use crate::monsters::modifier_fixed;
use crate::monsters::move_attack;
use crate::monsters::move_split;
use crate::types::CardName;
use crate::types::CardPile;
use crate::types::MonsterKind;
use crate::types::MonsterName;

static MOVE_GOOP_SPRAY_3: MonsterMoveTemplate = make_monster_move_template(
    "Goop Spray",
    &[EffectTemplate {
        effect_kind: EffectKind::CardAdd {
            card_name: CardName::Slimed,
            card_pile: CardPile::Discard,
            count: 3,
            upgraded: false,
        },
        target_rule: None,
    }],
    IntentKind::DebuffPowerful,
);
static MOVE_GOOP_SPRAY_5: MonsterMoveTemplate = make_monster_move_template(
    "Goop Spray",
    &[EffectTemplate {
        effect_kind: EffectKind::CardAdd {
            card_name: CardName::Slimed,
            card_pile: CardPile::Discard,
            count: 5,
            upgraded: false,
        },
        target_rule: None,
    }],
    IntentKind::DebuffPowerful,
);
static MOVE_PREPARING: MonsterMoveTemplate =
    make_monster_move_template("Preparing", &[], IntentKind::Unknown);
static MOVE_SLAM_35: MonsterMoveTemplate = move_attack("Slam", 35, 1);
static MOVE_SLAM_38: MonsterMoveTemplate = move_attack("Slam", 38, 1);
// The Larges flank the boss's slot 2, leaving each a free slot to its left for its own split
static MOVE_SPLIT: MonsterMoveTemplate = move_split(
    "Split",
    MonsterName::SlimeSpikeLarge,
    -1,
    MonsterName::SlimeAcidLarge,
    1,
);

static MOVES_ASC0: [MonsterMoveTemplate; 4] =
    [MOVE_GOOP_SPRAY_3, MOVE_PREPARING, MOVE_SLAM_35, MOVE_SPLIT];
static MOVES_ASC4: [MonsterMoveTemplate; 4] =
    [MOVE_GOOP_SPRAY_3, MOVE_PREPARING, MOVE_SLAM_38, MOVE_SPLIT];
static MOVES_ASC19: [MonsterMoveTemplate; 4] =
    [MOVE_GOOP_SPRAY_5, MOVE_PREPARING, MOVE_SLAM_38, MOVE_SPLIT];

const IDX_MOVE_GOOP_SPRAY: usize = 0;
const IDX_MOVE_PREPARING: usize = 1;
const IDX_MOVE_SLAM: usize = 2;
pub const IDX_MOVE_SPLIT: usize = 3;

pub static SLIME_BOSS: MonsterTemplate = MonsterTemplate {
    name: MonsterName::SlimeBoss,
    kind: MonsterKind::Boss,
    health_tiers: &[(0, (140, 140)), (9, (150, 150))],
    block_tiers: &[],
    move_tiers: &[
        (0, &[&MOVES_ASC0]),
        (4, &[&MOVES_ASC4]),
        (19, &[&MOVES_ASC19]),
    ],
    modifier_tiers: &[(0, &[modifier_fixed(ModifierKind::Splittable, 1)])],
};

pub fn get_next_move_slime_boss(move_current: Option<usize>, move_history: &[u8]) -> usize {
    if move_current.is_none() {
        return IDX_MOVE_GOOP_SPRAY;
    }
    let move_last = *move_history
        .last()
        .expect("`move_history` cannot be empty here") as usize;
    match move_last {
        IDX_MOVE_GOOP_SPRAY => IDX_MOVE_PREPARING,
        IDX_MOVE_PREPARING => IDX_MOVE_SLAM,
        IDX_MOVE_SLAM => IDX_MOVE_GOOP_SPRAY,
        IDX_MOVE_SPLIT => IDX_MOVE_SPLIT,
        _ => unreachable!("SlimeBoss unexpected move idx: {move_last}"),
    }
}
