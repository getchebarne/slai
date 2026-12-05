use crate::effect::EffectKind;
use crate::effect::EffectTemplate;
use crate::effect::TARGET_MONSTERS_ALL;
use crate::relics::RelicTemplate;
use crate::types::RelicName;
use crate::types::RelicTier;

// Every 3rd Skill played each turn deals 5 damage to all enemies
// See:
//    - `process_card_play.rs`
pub static LETTER_OPENER: RelicTemplate = RelicTemplate {
    name: RelicName::LetterOpener,
    tier: RelicTier::Uncommon,
    counter_init: 0,
    counter_reset: 3,
    effect_templates_combat_start: &[],
    effect_templates_turn_start: &[],
    effect_templates_turn_end: &[],
    effect_templates_combat_end: &[],
    effect_templates_pickup: &[],
    effect_templates_rest: &[],
    effect_templates_counter: &[EffectTemplate {
        effect_kind: EffectKind::DamageDeal {
            amount: 5,
            lifesteal: false,
        },
        target_rule: Some(TARGET_MONSTERS_ALL),
    }],
};
