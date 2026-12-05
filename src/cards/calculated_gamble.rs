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

pub static CALCULATED_GAMBLE: CardTemplate = make_card_template(
    CardName::CalculatedGamble,
    CardKind::Skill,
    CardColor::Green,
    CardRarity::Uncommon,
    0,
    CardCostKind::Fixed,
    false,
    true,
    false,
    false,
    &[EffectTemplate {
        effect_kind: EffectKind::Gamble {
            choose_discards: false,
        },
        target_rule: None,
    }],
    &[],
    &[],
    PlayRestriction::Always,
);
// Upgraded
pub static CALCULATED_GAMBLE_PLUS: CardTemplate = CardTemplate {
    upgraded: true,
    exhaust: false, // doesn't exhaust
    ..CALCULATED_GAMBLE
};
