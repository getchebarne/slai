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

pub static ADRENALINE: CardTemplate = make_card_template(
    CardName::Adrenaline,
    CardKind::Skill,
    CardColor::Green,
    CardRarity::Rare,
    0,
    CardCostKind::Fixed,
    false,
    true,
    false,
    false,
    &[
        EffectTemplate {
            effect_kind: EffectKind::EnergyDelta {
                sign: DeltaSign::Gain,
                amount: 1,
            },
            target_rule: None,
        },
        EffectTemplate {
            effect_kind: EffectKind::CardDraw { count: 2 },
            target_rule: None,
        },
    ],
    &[],
    &[],
    PlayRestriction::Always,
);
// Upgraded
pub static ADRENALINE_PLUS: CardTemplate = CardTemplate {
    upgraded: true,
    effect_templates_play: {
        let mut effect_templates = ADRENALINE.effect_templates_play;
        effect_templates[0].effect_kind = EffectKind::EnergyDelta {
            sign: DeltaSign::Gain,
            amount: 2,
        }; // +1 energy gain
        effect_templates
    },
    ..ADRENALINE
};
