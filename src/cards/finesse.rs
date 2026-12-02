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
use crate::types::CardRarity;

pub static FINESSE: CardTemplate = make_card_template(
    CardName::Finesse,
    CardKind::Skill,
    CardColor::Colorless,
    CardRarity::Uncommon,
    0,
    CardCostKind::Fixed,
    false,
    false,
    false,
    false,
    &[
        EffectTemplate {
            kind: EffectKind::BlockGain { amount: 2 },
            target: Some(TARGET_CHARACTER),
        },
        EffectTemplate {
            kind: EffectKind::CardDraw { count: 1 },
            target: None,
        },
    ],
    &[],
    &[],
    PlayRestriction::Always,
);
// Upgraded
pub static FINESSE_PLUS: CardTemplate = CardTemplate {
    upgraded: true,
    effects_play: {
        let mut effects = FINESSE.effects_play;
        effects[0].kind = EffectKind::BlockGain { amount: 4 }; // +2 block
        effects
    },
    ..FINESSE
};
