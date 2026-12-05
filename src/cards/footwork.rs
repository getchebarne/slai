use crate::cards::CardTemplate;
use crate::cards::make_card_template;
use crate::effect::EffectKind;
use crate::effect::EffectTemplate;
use crate::effect::TARGET_CHARACTER;
use crate::entity::CardCostKind;
use crate::entity::PlayRestriction;
use crate::modifier::ModifierKind;
use crate::types::CardColor;
use crate::types::CardKind;
use crate::types::CardName;
use crate::types::CardRarity;

pub static FOOTWORK: CardTemplate = make_card_template(
    CardName::Footwork,
    CardKind::Power,
    CardColor::Green,
    CardRarity::Uncommon,
    1,
    CardCostKind::Fixed,
    false,
    false,
    false,
    false,
    &[EffectTemplate {
        effect_kind: EffectKind::ModifierDelta {
            modifier_kind: ModifierKind::Dexterity,
            stacks: 2,
        },
        target_rule: Some(TARGET_CHARACTER),
    }],
    &[],
    &[],
    PlayRestriction::Always,
);
// Upgraded
pub static FOOTWORK_PLUS: CardTemplate = CardTemplate {
    upgraded: true,
    effect_templates_play: {
        let mut effect_templates = FOOTWORK.effect_templates_play;
        effect_templates[0].effect_kind = EffectKind::ModifierDelta {
            modifier_kind: ModifierKind::Dexterity,
            stacks: 3, // +1 dexterity
        };
        effect_templates
    },
    ..FOOTWORK
};
