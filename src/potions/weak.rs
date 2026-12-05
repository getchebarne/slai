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
        effect_kind: EffectKind::ModifierDelta {
            modifier_kind: ModifierKind::Weak,
            stacks: 3,
        },
        target_rule: Some(TARGET_MONSTER_SELECTED),
    }],
};
// Doubled
pub static WEAK_DOUBLED: PotionTemplate = PotionTemplate {
    doubled: true,
    effect_templates: &[EffectTemplate {
        effect_kind: EffectKind::ModifierDelta {
            modifier_kind: ModifierKind::Weak,
            stacks: 6,
        },
        target_rule: Some(TARGET_MONSTER_SELECTED),
    }],
    ..WEAK
};
