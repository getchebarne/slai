use crate::effect::EffectKind;
use crate::effect::EffectTemplate;
use crate::effect::TARGET_CHARACTER;
use crate::modifier::ModifierKind;
use crate::potions::PotionTemplate;
use crate::types::PotionName;
use crate::types::PotionRarity;

pub static STEROID: PotionTemplate = PotionTemplate {
    name: PotionName::Steroid,
    rarity: PotionRarity::Common,
    combat_only: true,
    doubled: false,
    effect_templates: &[
        EffectTemplate {
            kind: EffectKind::ModifierDelta {
                kind: ModifierKind::Strength,
                stacks: 5,
            },
            target: Some(TARGET_CHARACTER),
        },
        EffectTemplate {
            kind: EffectKind::ModifierDelta {
                kind: ModifierKind::LoseStrength,
                stacks: 5,
            },
            target: Some(TARGET_CHARACTER),
        },
    ],
};
// Doubled
pub static STEROID_DOUBLED: PotionTemplate = PotionTemplate {
    doubled: true,
    effect_templates: &[
        EffectTemplate {
            kind: EffectKind::ModifierDelta {
                kind: ModifierKind::Strength,
                stacks: 10,
            },
            target: Some(TARGET_CHARACTER),
        },
        EffectTemplate {
            kind: EffectKind::ModifierDelta {
                kind: ModifierKind::LoseStrength,
                stacks: 10,
            },
            target: Some(TARGET_CHARACTER),
        },
    ],
    ..STEROID
};
