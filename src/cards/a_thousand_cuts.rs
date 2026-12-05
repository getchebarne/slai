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

pub static A_THOUSAND_CUTS: CardTemplate = make_card_template(
    CardName::AThousandCuts,
    CardKind::Power,
    CardColor::Green,
    CardRarity::Rare,
    2,
    CardCostKind::Fixed,
    false,
    false,
    false,
    false,
    &[EffectTemplate {
        kind: EffectKind::ModifierDelta {
            kind: ModifierKind::ThousandCuts,
            stacks: 1,
        },
        target: Some(TARGET_CHARACTER),
    }],
    &[],
    &[],
    PlayRestriction::Always,
);
// Upgraded
pub static A_THOUSAND_CUTS_PLUS: CardTemplate = CardTemplate {
    upgraded: true,
    effect_templates_play: {
        let mut effect_templates = A_THOUSAND_CUTS.effect_templates_play;
        effect_templates[0].kind = EffectKind::ModifierDelta {
            kind: ModifierKind::ThousandCuts,
            stacks: 2, // +1 stack
        };
        effect_templates
    },
    ..A_THOUSAND_CUTS
};
