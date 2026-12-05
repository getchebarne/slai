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
use crate::types::DeltaSign;

pub static TACTICIAN: CardTemplate = make_card_template(
    CardName::Tactician,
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
        effect_kind: EffectKind::EnergyDelta {
            sign: DeltaSign::Gain,
            amount: 1,
        },
        target_rule: None,
    }],
    &[],
    PlayRestriction::Never,
);
pub static TACTICIAN_PLUS: CardTemplate = CardTemplate {
    upgraded: true,
    effect_templates_discard: &[EffectTemplate {
        effect_kind: EffectKind::EnergyDelta {
            sign: DeltaSign::Gain,
            amount: 2,
        }, // +1 energy
        target_rule: None,
    }],
    ..TACTICIAN
};
