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

pub static WRAITH_FORM: CardTemplate = make_card_template(
    CardName::WraithForm,
    CardKind::Power,
    CardColor::Green,
    CardRarity::Rare,
    3,
    CardCostKind::Fixed,
    false,
    false,
    false,
    false,
    &[
        EffectTemplate {
            kind: EffectKind::ModifierDelta {
                kind: ModifierKind::Intangible,
                stacks: 2,
            },
            target: Some(TARGET_CHARACTER),
        },
        EffectTemplate {
            kind: EffectKind::ModifierDelta {
                kind: ModifierKind::WraithForm,
                stacks: 1,
            },
            target: Some(TARGET_CHARACTER),
        },
    ],
    &[],
    &[],
    PlayRestriction::Always,
);
// Upgraded
pub static WRAITH_FORM_PLUS: CardTemplate = CardTemplate {
    upgraded: true,
    effect_templates_play: {
        let mut effect_templates = WRAITH_FORM.effect_templates_play;
        effect_templates[0].kind = EffectKind::ModifierDelta {
            kind: ModifierKind::Intangible,
            stacks: 3, // +1 stack
        };
        effect_templates
    },
    ..WRAITH_FORM
};
