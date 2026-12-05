use crate::consts::DISCOVER_ROLL_COUNT;
use crate::effect::EffectKind;
use crate::effect::EffectTemplate;
use crate::effect::effect_discover_select;
use crate::relics::RelicTemplate;
use crate::types::CardColor;
use crate::types::CardPile;
use crate::types::RelicName;
use crate::types::RelicTier;

// At combat start, choose 1 of 3 colorless Cards to add to the hand
// See:
//    - `process_effect_turn_start_character.rs`
pub static TOOLBOX: RelicTemplate = RelicTemplate {
    name: RelicName::Toolbox,
    tier: RelicTier::Shop,
    counter_init: 0,
    counter_reset: 0,
    effect_templates_combat_start: &[
        EffectTemplate {
            effect_kind: EffectKind::CardDiscoverRoll {
                card_kind: None,
                color: CardColor::Colorless,
                exclude: &[],
                count: DISCOVER_ROLL_COUNT,
            },
            target_rule: None,
        },
        effect_discover_select(None, CardPile::Hand, 1, false),
    ],
    effect_templates_turn_start: &[],
    effect_templates_turn_end: &[],
    effect_templates_combat_end: &[],
    effect_templates_pickup: &[],
    effect_templates_rest: &[],
    effect_templates_counter: &[],
};
