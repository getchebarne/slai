use crate::relics::RelicTemplate;
use crate::types::RelicName;
use crate::types::RelicTier;

// See:
//    - `process_effect_room_enter.rs` (gain 50 gold on entering a "?" Room)
pub static SSSERPENT_HEAD: RelicTemplate = RelicTemplate {
    name: RelicName::SsserpentHead,
    tier: RelicTier::Special,
    counter_init: 0,
    counter_reset: 0,
    effect_templates_combat_start: &[],
    effect_templates_turn_start: &[],
    effect_templates_turn_end: &[],
    effect_templates_combat_end: &[],
    effect_templates_pickup: &[],
    effect_templates_rest: &[],
    effect_templates_counter: &[],
};
