use crate::cards::CardTemplate;
use crate::cards::make_card_template;
use crate::effect::Amount;
use crate::effect::EffectKind;
use crate::effect::EffectTemplate;
use crate::effect::ScaledAt;
use crate::effect::TARGET_CHARACTER;
use crate::effect::TARGET_MONSTER_SELECTED;
use crate::entity::CardCostKind;
use crate::entity::PlayRestriction;
use crate::types::CardColor;
use crate::types::CardKind;
use crate::types::CardName;
use crate::types::CardRarity;
use crate::types::DeltaSign;

pub static BITE: CardTemplate = make_card_template(
    CardName::Bite,
    CardKind::Attack,
    CardColor::Colorless,
    CardRarity::Special,
    1,
    CardCostKind::Fixed,
    false,
    false,
    false,
    false,
    &[
        EffectTemplate {
            effect_kind: EffectKind::DamagePhysical {
                amount: 7,
                instances: 1,
                lifesteal: false,
                if_poisoned: false,
                block_from_hit: false,
                scaled_at: ScaledAt::Now,
            },
            target_rule: Some(TARGET_MONSTER_SELECTED),
        },
        EffectTemplate {
            effect_kind: EffectKind::HealthDelta {
                sign: DeltaSign::Gain,
                amount: Amount::Absolute(2),
            },
            target_rule: Some(TARGET_CHARACTER),
        },
    ],
    &[],
    &[],
    PlayRestriction::Always,
);
// Upgraded
pub static BITE_PLUS: CardTemplate = CardTemplate {
    upgraded: true,
    effect_templates_play: {
        let mut effect_templates = BITE.effect_templates_play;
        effect_templates[0].effect_kind = EffectKind::DamagePhysical {
            amount: 8,
            instances: 1,
            lifesteal: false,
            if_poisoned: false,
            block_from_hit: false,
            scaled_at: ScaledAt::Now,
        }; // +1 damage
        effect_templates[1].effect_kind = EffectKind::HealthDelta {
            sign: DeltaSign::Gain,
            amount: Amount::Absolute(3),
        }; // +1 heal
        effect_templates
    },
    ..BITE
};
