use crate::effect::EffectKind;
use crate::effect::EffectTemplate;
use crate::effect::TARGET_CHARACTER;
use crate::modifier::ModifierKind;
use crate::potions::PotionTemplate;
use crate::types::PotionName;
use crate::types::PotionRarity;

pub static ESSENCE_OF_STEEL: PotionTemplate = PotionTemplate {
    name: PotionName::EssenceOfSteel,
    rarity: PotionRarity::Uncommon,
    combat_only: true,
    doubled: false,
    effect_templates: &[EffectTemplate {
        effect_kind: EffectKind::ModifierDelta {
            modifier_kind: ModifierKind::PlatedArmor,
            stacks: 4,
        },
        target_rule: Some(TARGET_CHARACTER),
    }],
};
// Doubled
pub static ESSENCE_OF_STEEL_DOUBLED: PotionTemplate = PotionTemplate {
    doubled: true,
    effect_templates: &[EffectTemplate {
        effect_kind: EffectKind::ModifierDelta {
            modifier_kind: ModifierKind::PlatedArmor,
            stacks: 8,
        },
        target_rule: Some(TARGET_CHARACTER),
    }],
    ..ESSENCE_OF_STEEL
};
