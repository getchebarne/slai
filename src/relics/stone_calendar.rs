use crate::effect::EffectKind;
use crate::effect::EffectTemplate;
use crate::effect::TARGET_MONSTERS_ALL;
use crate::relics::RelicTemplate;
use crate::types::RelicName;
use crate::types::RelicTier;

// At the end of turn 7 each combat, deal 52 damage to all enemies; the counter holds the turn number
// See:
//    - `process_effect_turn_start_character.rs`
//    - `process_effect_turn_end_character.rs`
pub static STONE_CALENDAR: RelicTemplate = RelicTemplate {
    name: RelicName::StoneCalendar,
    tier: RelicTier::Rare,
    counter_init: 0,
    counter_reset: 7,
    effect_templates_combat_start: &[],
    effect_templates_turn_start: &[],
    effect_templates_turn_end: &[],
    effect_templates_combat_end: &[],
    effect_templates_pickup: &[],
    effect_templates_rest: &[],
    effect_templates_counter: &[EffectTemplate {
        effect_kind: EffectKind::DamageDeal {
            amount: 52,
            lifesteal: false,
        },
        target_rule: Some(TARGET_MONSTERS_ALL),
    }],
};
