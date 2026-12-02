use crate::effect::EffectKind;
use crate::effect::EffectTemplate;
use crate::relics::RelicTemplate;
use crate::types::RelicName;
use crate::types::RelicTier;

// Every 10th Card played draws 1 Card; counter persists across turns and combats
// See:
//    - `process_card_play.rs`
pub static INK_BOTTLE: RelicTemplate = RelicTemplate {
    name: RelicName::InkBottle,
    tier: RelicTier::Uncommon,
    counter_init: 0,
    counter_reset: 10,
    effects_combat_start: &[],
    effects_turn_start: &[],
    effects_turn_end: &[],
    effects_combat_end: &[],
    effects_pickup: &[],
    effects_rest: &[],
    effects_counter: &[EffectTemplate {
        kind: EffectKind::CardDraw { count: 1 },
        target: None,
    }],
};
