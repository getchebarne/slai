use crate::effect::EffectKind;
use crate::effect::EffectTemplate;
use crate::effect::TARGET_MONSTERS_ALL;
use crate::relics::RelicTemplate;
use crate::types::RelicName;
use crate::types::RelicTier;

// Every turn start deals 3 damage to all enemies
// See:
//    - `process_effect_turn_start_character.rs`
pub static MERCURY_HOURGLASS: RelicTemplate = RelicTemplate {
    name: RelicName::MercuryHourglass,
    tier: RelicTier::Uncommon,
    counter_init: 0,
    counter_reset: 0,
    effect_templates_combat_start: &[],
    effect_templates_turn_start: &[EffectTemplate {
        effect_kind: EffectKind::DamageDeal {
            amount: 3,
            lifesteal: false,
        },
        target_rule: Some(TARGET_MONSTERS_ALL),
    }],
    effect_templates_turn_end: &[],
    effect_templates_combat_end: &[],
    effect_templates_pickup: &[],
    effect_templates_rest: &[],
    effect_templates_counter: &[],
};
