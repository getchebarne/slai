use crate::effect::EffectKind;
use crate::effect::EffectTemplate;
use crate::effect::TARGET_MONSTERS_ALL;
use crate::potions::PotionTemplate;
use crate::types::PotionName;
use crate::types::PotionRarity;

pub static EXPLOSIVE: PotionTemplate = PotionTemplate {
    name: PotionName::Explosive,
    rarity: PotionRarity::Common,
    combat_only: true,
    doubled: false,
    effect_templates: &[EffectTemplate {
        effect_kind: EffectKind::DamageDeal {
            amount: 10,
            lifesteal: false,
        },
        target_rule: Some(TARGET_MONSTERS_ALL),
    }],
};
// Doubled
pub static EXPLOSIVE_DOUBLED: PotionTemplate = PotionTemplate {
    doubled: true,
    effect_templates: &[EffectTemplate {
        effect_kind: EffectKind::DamageDeal {
            amount: 20,
            lifesteal: false,
        },
        target_rule: Some(TARGET_MONSTERS_ALL),
    }],
    ..EXPLOSIVE
};
