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
            effect_kind: EffectKind::ShuffleCardPileDiscardIntoCardPileDraw,
            target_rule: None,
        },
        EffectTemplate {
            effect_kind: EffectKind::CardDraw { count: 1 },
            target_rule: None,
        },
    ],
    &[],
    &[],
    PlayRestriction::Always,
);
// Upgraded
pub static DEEP_BREATH_PLUS: CardTemplate = CardTemplate {
    upgraded: true,
    effect_templates_play: {
        let mut effect_templates = DEEP_BREATH.effect_templates_play;
        effect_templates[1].effect_kind = EffectKind::CardDraw { count: 2 }; // +1 draw
        effect_templates
    },
    ..DEEP_BREATH
};
