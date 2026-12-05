use crate::effect::EffectKind;
use crate::effect::EffectTemplate;
use crate::effect::TARGET_MONSTER_SELECTED;
use crate::potions::PotionTemplate;
use crate::types::PotionName;
use crate::types::PotionRarity;

pub static FIRE: PotionTemplate = PotionTemplate {
    name: PotionName::Fire,
    rarity: PotionRarity::Common,
    combat_only: true,
    doubled: false,
    effect_templates: &[EffectTemplate {
        effect_kind: EffectKind::DamageDeal {
            amount: 20,
            lifesteal: false,
        },
        target_rule: Some(TARGET_MONSTER_SELECTED),
    }],
};
// Doubled
pub static FIRE_DOUBLED: PotionTemplate = PotionTemplate {
    doubled: true,
    effect_templates: &[EffectTemplate {
        effect_kind: EffectKind::DamageDeal {
            amount: 40,
            lifesteal: false,
        },
        target_rule: Some(TARGET_MONSTER_SELECTED),
    }],
    ..FIRE
};
