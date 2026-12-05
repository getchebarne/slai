use crate::effect::EffectKind;
use crate::effect::EffectTemplate;
use crate::effect::TARGET_CHARACTER;
use crate::modifier::ModifierKind;
use crate::potions::PotionTemplate;
use crate::types::PotionName;
use crate::types::PotionRarity;

pub static REGENERATION: PotionTemplate = PotionTemplate {
    name: PotionName::Regeneration,
    rarity: PotionRarity::Uncommon,
    combat_only: true,
    doubled: false,
    effect_templates: &[EffectTemplate {
        kind: EffectKind::ModifierDelta {
            kind: ModifierKind::Regeneration,
            stacks: 5,
        },
        target: Some(TARGET_CHARACTER),
    }],
};
// Doubled
pub static REGENERATION_DOUBLED: PotionTemplate = PotionTemplate {
    doubled: true,
    effect_templates: &[EffectTemplate {
        kind: EffectKind::ModifierDelta {
            kind: ModifierKind::Regeneration,
            stacks: 10,
        },
        target: Some(TARGET_CHARACTER),
    }],
    ..REGENERATION
};
