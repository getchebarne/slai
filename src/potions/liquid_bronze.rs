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
        effect_kind: EffectKind::ModifierDelta {
            modifier_kind: ModifierKind::Thorns,
            stacks: 3,
        },
        target_rule: Some(TARGET_CHARACTER),
    }],
};
// Doubled
pub static LIQUID_BRONZE_DOUBLED: PotionTemplate = PotionTemplate {
    doubled: true,
    effect_templates: &[EffectTemplate {
        effect_kind: EffectKind::ModifierDelta {
            modifier_kind: ModifierKind::Thorns,
            stacks: 6,
        },
        target_rule: Some(TARGET_CHARACTER),
    }],
    ..LIQUID_BRONZE
};
