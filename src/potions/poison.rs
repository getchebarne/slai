use crate::effect::EffectKind;
use crate::effect::EffectTemplate;
use crate::effect::TARGET_MONSTER_SELECTED;
use crate::modifier::ModifierKind;
use crate::potions::PotionTemplate;
use crate::types::PotionName;
use crate::types::PotionRarity;

pub static POISON: PotionTemplate = PotionTemplate {
    name: PotionName::Poison,
    rarity: PotionRarity::Common,
    combat_only: true,
    doubled: false,
    effect_templates: &[EffectTemplate {
        effect_kind: EffectKind::ModifierDelta {
            modifier_kind: ModifierKind::Poison,
            stacks: 6,
        },
        target_rule: Some(TARGET_MONSTER_SELECTED),
    }],
};
// Doubled
pub static POISON_DOUBLED: PotionTemplate = PotionTemplate {
    doubled: true,
    effect_templates: &[EffectTemplate {
        effect_kind: EffectKind::ModifierDelta {
            modifier_kind: ModifierKind::Poison,
            stacks: 12,
        },
        target_rule: Some(TARGET_MONSTER_SELECTED),
    }],
    ..POISON
};
