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

pub static ACCURACY: CardTemplate = make_card_template(
    CardName::Accuracy,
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
            modifier_kind: ModifierKind::Accuracy,
            stacks: 4,
        },
        target_rule: Some(TARGET_CHARACTER),
    }],
    &[],
    &[],
    PlayRestriction::Always,
);
// Upgraded
pub static ACCURACY_PLUS: CardTemplate = CardTemplate {
    upgraded: true,
    effect_templates_play: {
        let mut effect_templates = ACCURACY.effect_templates_play;
        effect_templates[0].effect_kind = EffectKind::ModifierDelta {
            modifier_kind: ModifierKind::Accuracy,
            stacks: 6, // +2 stacks
        };
        effect_templates
    },
    ..ACCURACY
};
