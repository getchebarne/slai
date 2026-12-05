use crate::effect::EffectKind;
use crate::effect::EffectTemplate;
use crate::effect::TARGET_CHARACTER;
use crate::modifier::ModifierKind;
use crate::potions::PotionTemplate;
use crate::types::PotionName;
use crate::types::PotionRarity;

pub static ANCIENT: PotionTemplate = PotionTemplate {
    name: PotionName::Ancient,
    rarity: PotionRarity::Uncommon,
    combat_only: true,
    doubled: false,
    effect_templates: &[EffectTemplate {
        kind: EffectKind::ModifierDelta {
            kind: ModifierKind::Artifact,
            stacks: 1,
        },
        target: Some(TARGET_CHARACTER),
    }],
};
// Doubled
pub static ANCIENT_DOUBLED: PotionTemplate = PotionTemplate {
    doubled: true,
    effect_templates: &[EffectTemplate {
        kind: EffectKind::ModifierDelta {
            kind: ModifierKind::Artifact,
            stacks: 2,
        },
        target: Some(TARGET_CHARACTER),
    }],
    ..ANCIENT
};
