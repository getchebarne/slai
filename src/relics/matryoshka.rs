use crate::relics::RelicTemplate;
use crate::types::RelicName;
use crate::types::RelicTier;

// The next 2 chests contain an extra Relic
// See:
//    - `process_effect_reward_roll_chest.rs`
pub static MATRYOSHKA: RelicTemplate = RelicTemplate {
    name: RelicName::Matryoshka,
    tier: RelicTier::Uncommon,
    counter_init: 2,
    counter_reset: 0,
    effect_templates_combat_start: &[],
    effect_templates_turn_start: &[],
    effect_templates_turn_end: &[],
    effect_templates_combat_end: &[],
    effect_templates_pickup: &[],
    effect_templates_rest: &[],
    effect_templates_counter: &[],
};
