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

pub static SADISTIC_NATURE: CardTemplate = make_card_template(
    CardName::SadisticNature,
    CardKind::Power,
    CardColor::Colorless,
    CardRarity::Rare,
    0,
    CardCostKind::Fixed,
    false,
    false,
    false,
    false,
    &[EffectTemplate {
        effect_kind: EffectKind::ModifierDelta {
            modifier_kind: ModifierKind::SadisticNature,
            stacks: 5,
        },
        target_rule: Some(TARGET_CHARACTER),
    }],
    &[],
    &[],
    PlayRestriction::Always,
);
// Upgraded
pub static SADISTIC_NATURE_PLUS: CardTemplate = CardTemplate {
    upgraded: true,
    effect_templates_play: {
        let mut effect_templates = SADISTIC_NATURE.effect_templates_play;
        effect_templates[0].effect_kind = EffectKind::ModifierDelta {
            modifier_kind: ModifierKind::SadisticNature,
            stacks: 7, // +2 stacks
        };
        effect_templates
    },
    ..SADISTIC_NATURE
};
