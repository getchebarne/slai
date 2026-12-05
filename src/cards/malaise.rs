use crate::cards::CardTemplate;
use crate::cards::make_card_template;
use crate::effect::EffectKind;
use crate::effect::EffectTemplate;
use crate::effect::TARGET_MONSTER_SELECTED;
use crate::entity::CardCostKind;
use crate::entity::PlayRestriction;
use crate::modifier::ModifierKind;
use crate::types::CardColor;
use crate::types::CardKind;
use crate::types::CardName;
use crate::types::CardRarity;

pub static MALAISE: CardTemplate = make_card_template(
    CardName::Malaise,
    CardKind::Skill,
    CardColor::Green,
    CardRarity::Rare,
    0,
    CardCostKind::XCost { offset: 0 },
    false,
    true,
    false,
    false,
    &[
        EffectTemplate {
            effect_kind: EffectKind::ModifierDelta {
                modifier_kind: ModifierKind::Strength,
                stacks: -1,
            },
            target_rule: Some(TARGET_MONSTER_SELECTED),
        },
        EffectTemplate {
            effect_kind: EffectKind::ModifierDelta {
                modifier_kind: ModifierKind::Weak,
                stacks: 1,
            },
            target_rule: Some(TARGET_MONSTER_SELECTED),
        },
    ],
    &[],
    &[],
    PlayRestriction::Always,
);
// Upgraded
pub static MALAISE_PLUS: CardTemplate = CardTemplate {
    upgraded: true,
    cost_kind: CardCostKind::XCost { offset: 1 }, // +1 offset
    ..MALAISE
};
