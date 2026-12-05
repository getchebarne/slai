use crate::effect::EffectKind;
use crate::effect::EffectTemplate;
use crate::effect::TARGET_CHARACTER;
use crate::modifier::ModifierKind;
use crate::potions::PotionTemplate;
use crate::types::PotionName;
use crate::types::PotionRarity;

pub static SPEED: PotionTemplate = PotionTemplate {
    name: PotionName::Speed,
    rarity: PotionRarity::Common,
    combat_only: true,
    doubled: false,
    effect_templates: &[
        EffectTemplate {
            effect_kind: EffectKind::ModifierDelta {
                modifier_kind: ModifierKind::Dexterity,
                stacks: 5,
            },
            target_rule: Some(TARGET_CHARACTER),
        },
        EffectTemplate {
            effect_kind: EffectKind::ModifierDelta {
                modifier_kind: ModifierKind::LoseDexterity,
                stacks: 5,
            },
            target_rule: Some(TARGET_CHARACTER),
        },
    ],
};
// Doubled
pub static SPEED_DOUBLED: PotionTemplate = PotionTemplate {
    doubled: true,
    effect_templates: &[
        EffectTemplate {
            effect_kind: EffectKind::ModifierDelta {
                modifier_kind: ModifierKind::Dexterity,
                stacks: 10,
            },
            target_rule: Some(TARGET_CHARACTER),
        },
        EffectTemplate {
            effect_kind: EffectKind::ModifierDelta {
                modifier_kind: ModifierKind::LoseDexterity,
                stacks: 10,
            },
            target_rule: Some(TARGET_CHARACTER),
        },
    ],
    ..SPEED
};
