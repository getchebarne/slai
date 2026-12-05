use crate::consts::DISCOVER_ROLL_COUNT;
use crate::effect::EffectKind;
use crate::effect::EffectTemplate;
use crate::effect::effect_discover_select;
use crate::relics::RelicTemplate;
use crate::types::CardColor;
use crate::types::CardPile;
use crate::types::RelicName;
use crate::types::RelicTier;

// End of turn: discover a Card and shuffle it into the draw pile, or skip it
// See:
//    - `process_effect_turn_end_character.rs`
pub static NILRYS_CODEX: RelicTemplate = RelicTemplate {
    name: RelicName::NilrysCodex,
    tier: RelicTier::Special,
    counter_init: 0,
    counter_reset: 0,
    effect_templates_combat_start: &[],
    effect_templates_turn_start: &[],
    effect_templates_turn_end: &[
        EffectTemplate {
            effect_kind: EffectKind::CardDiscoverRoll {
                card_kind: None,
                color: CardColor::Green,
                exclude: &[],
                count: DISCOVER_ROLL_COUNT,
            },
            target_rule: None,
        },
        effect_discover_select(None, CardPile::Draw, 1, true),
    ],
    effect_templates_combat_end: &[],
    effect_templates_pickup: &[],
    effect_templates_rest: &[],
    effect_templates_counter: &[],
};
