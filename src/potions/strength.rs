use crate::effect::EffectKind;
use crate::effect::EffectTemplate;
use crate::effect::TARGET_CHARACTER;
use crate::modifier::ModifierKind;
use crate::potions::PotionTemplate;
use crate::types::PotionName;
use crate::types::PotionRarity;

pub static STRENGTH: PotionTemplate = PotionTemplate {
    name: PotionName::Strength,
    rarity: PotionRarity::Common,
    combat_only: true,
    doubled: false,
    effect_templates: &[EffectTemplate {
        effect_kind: EffectKind::ModifierDelta {
            modifier_kind: ModifierKind::Strength,
            stacks: 2,
        },
        target_rule: Some(TARGET_CHARACTER),
    }],
};
// Doubled
pub static STRENGTH_DOUBLED: PotionTemplate = PotionTemplate {
    doubled: true,
    effect_templates: &[EffectTemplate {
        effect_kind: EffectKind::ModifierDelta {
            modifier_kind: ModifierKind::Strength,
            stacks: 4,
        },
        target_rule: Some(TARGET_CHARACTER),
    }],
    ..STRENGTH
};
