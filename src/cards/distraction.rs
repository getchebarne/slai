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

pub static DISTRACTION: CardTemplate = make_card_template(
    CardName::Distraction,
    CardKind::Skill,
    CardColor::Green,
    CardRarity::Uncommon,
    1,
    CardCostKind::Fixed,
    false,
    true,
    false,
    false,
    &[EffectTemplate {
        effect_kind: EffectKind::DistractionAdd,
        target_rule: None,
    }],
    &[],
    &[],
    PlayRestriction::Always,
);
// Upgraded
pub static DISTRACTION_PLUS: CardTemplate = CardTemplate {
    upgraded: true,
    cost: 0, // -1 cost
    ..DISTRACTION
};
