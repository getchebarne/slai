use crate::consts::NEOW_LAMENT_COMBATS;
use crate::relics::RelicTemplate;
use crate::types::RelicName;
use crate::types::RelicTier;

// 3 charges: Monsters in the next 3 combats spawn with 1 HP
// See: `process_effect_combat_start.rs`
pub static NEOWS_LAMENT: RelicTemplate = RelicTemplate {
    name: RelicName::NeowsLament,
    tier: RelicTier::Special,
    counter_init: NEOW_LAMENT_COMBATS,
    counter_reset: 0,
    effect_templates_combat_start: &[],
    effect_templates_turn_start: &[],
    effect_templates_turn_end: &[],
    effect_templates_combat_end: &[],
    effect_templates_pickup: &[],
    effect_templates_rest: &[],
    effect_templates_counter: &[],
};
