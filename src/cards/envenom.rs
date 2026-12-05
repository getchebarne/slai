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

pub static ENVENOM: CardTemplate = make_card_template(
    CardName::Envenom,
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
        effect_kind: EffectKind::ModifierDelta {
            modifier_kind: ModifierKind::Envenom,
            stacks: 1,
        },
        target_rule: Some(TARGET_CHARACTER),
    }],
    &[],
    &[],
    PlayRestriction::Always,
);
// Upgraded
pub static ENVENOM_PLUS: CardTemplate = CardTemplate {
    upgraded: true,
    cost: 1, // -1 cost
    ..ENVENOM
};
