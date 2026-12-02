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
            kind: EffectKind::BlockGain { amount: 6 },
            target: Some(TARGET_CHARACTER),
        },
        EffectTemplate {
            kind: EffectKind::CardAdd {
                card_name: CardName::Shiv,
                card_pile: CardPile::Hand,
                count: 1,
                upgraded: false,
            },
            target: None,
        },
    ],
    &[],
    &[],
    PlayRestriction::Always,
);
// Upgraded
pub static CLOAK_AND_DAGGER_PLUS: CardTemplate = CardTemplate {
    upgraded: true,
    effects_play: {
        let mut effects = CLOAK_AND_DAGGER.effects_play;
        effects[1].kind = EffectKind::CardAdd {
            card_name: CardName::Shiv,
            card_pile: CardPile::Hand,
            count: 2, // +1 shiv
            upgraded: false,
        };
        effects
    },
    ..CLOAK_AND_DAGGER
};
