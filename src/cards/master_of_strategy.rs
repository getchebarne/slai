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

pub static MASTER_OF_STRATEGY: CardTemplate = make_card_template(
    CardName::MasterOfStrategy,
    CardKind::Skill,
    CardColor::Colorless,
    CardRarity::Rare,
    0,
    CardCostKind::Fixed,
    false,
    true,
    false,
    false,
    &[EffectTemplate {
        effect_kind: EffectKind::CardDraw { count: 3 },
        target_rule: None,
    }],
    &[],
    &[],
    PlayRestriction::Always,
);
// Upgraded
pub static MASTER_OF_STRATEGY_PLUS: CardTemplate = CardTemplate {
    upgraded: true,
    effect_templates_play: {
        let mut effect_templates = MASTER_OF_STRATEGY.effect_templates_play;
        effect_templates[0].effect_kind = EffectKind::CardDraw { count: 4 }; // +1 draw
        effect_templates
    },
    ..MASTER_OF_STRATEGY
};
