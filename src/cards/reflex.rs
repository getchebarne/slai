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

pub static REFLEX: CardTemplate = make_card_template(
    CardName::Reflex,
    CardKind::Skill,
    CardColor::Green,
    CardRarity::Uncommon,
    0,
    CardCostKind::Fixed,
    false,
    false,
    false,
    false,
    &[],
    &[EffectTemplate {
        effect_kind: EffectKind::CardDraw { count: 2 },
        target_rule: None,
    }],
    &[],
    PlayRestriction::Never,
);
// Upgraded
pub static REFLEX_PLUS: CardTemplate = CardTemplate {
    upgraded: true,
    effect_templates_discard: &[EffectTemplate {
        effect_kind: EffectKind::CardDraw { count: 3 }, // +1 draw
        target_rule: None,
    }],
    ..REFLEX
};
