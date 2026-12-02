use crate::cards::CardTemplate;
use crate::cards::make_card_template;
use crate::effect::EffectKind;
use crate::effect::EffectTemplate;
use crate::entity::CardCostKind;
use crate::entity::PlayRestriction;
use crate::types::CardColor;
use crate::types::CardKind;
use crate::types::CardName;
use crate::types::CardRarity;

pub static DEEP_BREATH: CardTemplate = make_card_template(
    CardName::DeepBreath,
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
            kind: EffectKind::ShuffleCardPileDiscardIntoCardPileDraw,
            target: None,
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
pub static DEEP_BREATH_PLUS: CardTemplate = CardTemplate {
    upgraded: true,
    effects_play: {
        let mut effects = DEEP_BREATH.effects_play;
        effects[1].kind = EffectKind::CardDraw { count: 2 }; // +1 draw
        effects
    },
    ..DEEP_BREATH
};
