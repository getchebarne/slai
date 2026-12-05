use crate::effect::EffectKind;
use crate::effect::EffectTemplate;
use crate::effect::TARGET_CHARACTER;
use crate::modifier::ModifierKind;
use crate::potions::PotionTemplate;
use crate::types::PotionName;
use crate::types::PotionRarity;

pub static LIQUID_BRONZE: PotionTemplate = PotionTemplate {
    name: PotionName::LiquidBronze,
    rarity: PotionRarity::Uncommon,
    combat_only: true,
    doubled: false,
    effect_templates: &[EffectTemplate {
        kind: EffectKind::ModifierDelta {
            kind: ModifierKind::Thorns,
            stacks: 3,
        },
        target: Some(TARGET_CHARACTER),
    }],
};
// Doubled
pub static LIQUID_BRONZE_DOUBLED: PotionTemplate = PotionTemplate {
    doubled: true,
    effect_templates: &[EffectTemplate {
        kind: EffectKind::ModifierDelta {
            kind: ModifierKind::Thorns,
            stacks: 6,
        },
        target: Some(TARGET_CHARACTER),
    }],
    ..LIQUID_BRONZE
};
