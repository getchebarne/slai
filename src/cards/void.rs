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

pub static VOID: CardTemplate = make_card_template(
    CardName::Void,
    CardKind::Status,
    CardColor::Colorless,
    CardRarity::Common,
    0,
    CardCostKind::Fixed,
    false,
    false,
    true, // Ethereal — auto-exhaust at end of turn
    false,
    &[],
    &[],
    // Drawing it loses 1 energy, behind everything queued
    &[EffectTemplate {
        effect_kind: EffectKind::EnergyDelta {
            sign: DeltaSign::Loss,
            amount: 1,
        },
        target_rule: None,
    }],
    PlayRestriction::Never,
);
