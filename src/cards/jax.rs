use crate::cards::CardTemplate;
use crate::cards::make_card_template;
use crate::effect::Amount;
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
use crate::types::DeltaSign;

pub static JAX: CardTemplate = make_card_template(
    CardName::Jax,
    CardKind::Skill,
    CardColor::Colorless,
    CardRarity::Special,
    0,
    CardCostKind::Fixed,
    false,
    false,
    false,
    false,
    &[
        EffectTemplate {
            effect_kind: EffectKind::HealthDelta {
                sign: DeltaSign::Loss,
                amount: Amount::Absolute(3),
            },
            target_rule: Some(TARGET_CHARACTER),
        },
        EffectTemplate {
            effect_kind: EffectKind::ModifierDelta {
                modifier_kind: ModifierKind::Strength,
                stacks: 2,
            },
            target_rule: Some(TARGET_CHARACTER),
        },
    ],
    &[],
    &[],
    PlayRestriction::Always,
);
// Upgraded
pub static JAX_PLUS: CardTemplate = CardTemplate {
    upgraded: true,
    effect_templates_play: {
        let mut effect_templates = JAX.effect_templates_play;
        effect_templates[1].effect_kind = EffectKind::ModifierDelta {
            modifier_kind: ModifierKind::Strength,
            stacks: 3,
        }; // +1 strength
        effect_templates
    },
    ..JAX
};
