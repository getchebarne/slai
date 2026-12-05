use crate::cards::CardTemplate;
use crate::cards::make_card_template;
use crate::effect::EffectKind;
use crate::effect::EffectTemplate;
use crate::effect::TARGET_CHARACTER;
use crate::entity::CardCostKind;
use crate::entity::PlayRestriction;
use crate::types::CardColor;
use crate::types::CardKind;
use crate::types::CardName;
use crate::types::CardPile;
use crate::types::CardRarity;

pub static CLOAK_AND_DAGGER: CardTemplate = make_card_template(
    CardName::CloakAndDagger,
    CardKind::Skill,
    CardColor::Green,
    CardRarity::Common,
    1,
    CardCostKind::Fixed,
    false,
    false,
    false,
    false,
    &[
        EffectTemplate {
            effect_kind: EffectKind::BlockGain { amount: 6 },
            target_rule: Some(TARGET_CHARACTER),
        },
        EffectTemplate {
            effect_kind: EffectKind::CardAdd {
                card_name: CardName::Shiv,
                card_pile: CardPile::Hand,
                count: 1,
                upgraded: false,
            },
            target_rule: None,
        },
    ],
    &[],
    &[],
    PlayRestriction::Always,
);
// Upgraded
pub static CLOAK_AND_DAGGER_PLUS: CardTemplate = CardTemplate {
    upgraded: true,
    effect_templates_play: {
        let mut effect_templates = CLOAK_AND_DAGGER.effect_templates_play;
        effect_templates[1].effect_kind = EffectKind::CardAdd {
            card_name: CardName::Shiv,
            card_pile: CardPile::Hand,
            count: 2, // +1 shiv
            upgraded: false,
        };
        effect_templates
    },
    ..CLOAK_AND_DAGGER
};
