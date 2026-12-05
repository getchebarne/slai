use crate::effect::EffectKind;
use crate::effect::EffectTemplate;
use crate::effect::TARGET_MONSTER_SELECTED;
use crate::modifier::ModifierKind;
use crate::potions::PotionTemplate;
use crate::types::PotionName;
use crate::types::PotionRarity;

pub static WEAK: PotionTemplate = PotionTemplate {
    name: PotionName::Weak,
    rarity: PotionRarity::Common,
    combat_only: true,
    doubled: false,
    effect_templates: &[EffectTemplate {
        kind: EffectKind::ModifierDelta {
            kind: ModifierKind::Weak,
            stacks: 3,
        },
        target: Some(TARGET_MONSTER_SELECTED),
    }],
};
// Doubled
pub static WEAK_DOUBLED: PotionTemplate = PotionTemplate {
    doubled: true,
    effect_templates: &[EffectTemplate {
        kind: EffectKind::ModifierDelta {
            kind: ModifierKind::Weak,
            stacks: 6,
        },
        target: Some(TARGET_MONSTER_SELECTED),
    }],
    ..WEAK
};
