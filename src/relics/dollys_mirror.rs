use crate::effect::CandidatePool;
use crate::effect::EffectKind;
use crate::effect::EffectTemplate;
use crate::effect::SelectionKind;
use crate::effect::TargetRule;
use crate::relics::RelicTemplate;
use crate::types::CardPile;
use crate::types::RelicName;
use crate::types::RelicTier;

// On pickup, choose a deck Card and obtain a copy of it
// See:
//    - `process_effect_relic_adopt.rs`
pub static DOLLYS_MIRROR: RelicTemplate = RelicTemplate {
    name: RelicName::DollysMirror,
    tier: RelicTier::Shop,
    counter_init: 0,
    counter_reset: 0,
    effect_templates_combat_start: &[],
    effect_templates_turn_start: &[],
    effect_templates_turn_end: &[],
    effect_templates_combat_end: &[],
    effect_templates_pickup: &[EffectTemplate {
        effect_kind: EffectKind::CardDuplicate {
            card_pile: CardPile::Deck,
        },
        target_rule: Some(TargetRule {
            candidate_pool: CandidatePool::CardPileDeck,
            filters: &[],
            selection_kind: SelectionKind::Input { count: 1 },
        }),
    }],
    effect_templates_rest: &[],
    effect_templates_counter: &[],
};
