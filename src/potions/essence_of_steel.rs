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
        kind: EffectKind::ModifierDelta {
            kind: ModifierKind::PlatedArmor,
            stacks: 4,
        },
        target: Some(TARGET_CHARACTER),
    }],
};
// Doubled
pub static ESSENCE_OF_STEEL_DOUBLED: PotionTemplate = PotionTemplate {
    doubled: true,
    effect_templates: &[EffectTemplate {
        kind: EffectKind::ModifierDelta {
            kind: ModifierKind::PlatedArmor,
            stacks: 8,
        },
        target: Some(TARGET_CHARACTER),
    }],
    ..ESSENCE_OF_STEEL
};
