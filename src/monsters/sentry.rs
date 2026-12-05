use crate::consts::MAX_MONSTERS;
use crate::effect::EffectKind;
use crate::effect::EffectTemplate;
use crate::entity::IntentKind;
use crate::modifier::ModifierKind;
use crate::monsters::MonsterMoveTemplate;
use crate::monsters::MonsterTemplate;
use crate::monsters::make_monster_move_template;
use crate::monsters::modifier_fixed;
use crate::monsters::move_attack;
use crate::types::CardName;
use crate::types::CardPile;
use crate::types::MonsterKind;
use crate::types::MonsterName;

static MOVE_BEAM_9: MonsterMoveTemplate = move_attack("Beam", 9, 1);
static MOVE_BEAM_10: MonsterMoveTemplate = move_attack("Beam", 10, 1);
static MOVE_BOLT_2: MonsterMoveTemplate = make_monster_move_template(
    "Bolt",
    &[EffectTemplate {
        effect_kind: EffectKind::CardAdd {
            card_name: CardName::Dazed,
            card_pile: CardPile::Discard,
            count: 2,
            upgraded: false,
        },
        target_rule: None,
    }],
    IntentKind::Debuff,
);
static MOVE_BOLT_3: MonsterMoveTemplate = make_monster_move_template(
    "Bolt",
    &[EffectTemplate {
        effect_kind: EffectKind::CardAdd {
            card_name: CardName::Dazed,
            card_pile: CardPile::Discard,
            count: 3,
            upgraded: false,
        },
        target_rule: None,
    }],
    IntentKind::Debuff,
);

static MOVES_ASC0: [MonsterMoveTemplate; 2] = [MOVE_BEAM_9, MOVE_BOLT_2];
static MOVES_ASC3: [MonsterMoveTemplate; 2] = [MOVE_BEAM_10, MOVE_BOLT_2];
static MOVES_ASC18: [MonsterMoveTemplate; 2] = [MOVE_BEAM_10, MOVE_BOLT_3];

const IDX_MOVE_BEAM: usize = 0;
const IDX_MOVE_BOLT: usize = 1;

pub static SENTRY: MonsterTemplate = MonsterTemplate {
    name: MonsterName::Sentry,
    kind: MonsterKind::Elite,
    health_tiers: &[(0, (38, 42)), (8, (39, 45))],
    block_tiers: &[],
    move_tiers: &[
        (0, &[&MOVES_ASC0]),
        (3, &[&MOVES_ASC3]),
        (18, &[&MOVES_ASC18]),
    ],
    modifier_tiers: &[(0, &[modifier_fixed(ModifierKind::Artifact, 1)])],
};

// Strict Bolt↔Beam alternation; first is Bolt at even roster index, Beam at odd
pub fn get_next_move_sentry(
    move_current: Option<usize>,
    move_history: &[u8],
    entity_id: usize,
    id_monsters: &[Option<usize>; MAX_MONSTERS],
) -> usize {
    if move_current.is_none() {
        let position = id_monsters
            .iter()
            .flatten()
            .position(|&id| id == entity_id)
            .unwrap_or(0);
        return if position % 2 == 0 {
            IDX_MOVE_BOLT
        } else {
            IDX_MOVE_BEAM
        };
    }
    // Subsequent moves: strict alternation
    let move_last = *move_history
        .last()
        .expect("`move_history` cannot be empty here") as usize;
    if move_last == IDX_MOVE_BEAM {
        IDX_MOVE_BOLT
    } else {
        IDX_MOVE_BEAM
    }
}
