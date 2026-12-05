use crate::effect::EffectKind;
use crate::effect::EffectTemplate;
use crate::potions::PotionTemplate;
use crate::types::PotionName;
use crate::types::PotionRarity;

pub static SWIFT: PotionTemplate = PotionTemplate {
    name: PotionName::Swift,
    rarity: PotionRarity::Common,
    combat_only: true,
    doubled: false,
    effect_templates: &[EffectTemplate {
        effect_kind: EffectKind::CardDraw { count: 3 },
        target_rule: None,
    }],
};
// Doubled
pub static SWIFT_DOUBLED: PotionTemplate = PotionTemplate {
    doubled: true,
    effect_templates: &[EffectTemplate {
        effect_kind: EffectKind::CardDraw { count: 6 },
        target_rule: None,
    }],
    ..SWIFT
};
