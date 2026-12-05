use crate::effect::EffectKind;
use crate::effect::EffectTemplate;
use crate::effect::TARGET_CHARACTER;
use crate::modifier::ModifierKind;
use crate::potions::PotionTemplate;
use crate::types::PotionName;
use crate::types::PotionRarity;

pub static DEXTERITY: PotionTemplate = PotionTemplate {
    name: PotionName::Dexterity,
    rarity: PotionRarity::Common,
    combat_only: true,
    doubled: false,
    effect_templates: &[EffectTemplate {
        effect_kind: EffectKind::ModifierDelta {
            modifier_kind: ModifierKind::Dexterity,
            stacks: 2,
        },
        target_rule: Some(TARGET_CHARACTER),
    }],
};
// Doubled
pub static DEXTERITY_DOUBLED: PotionTemplate = PotionTemplate {
    doubled: true,
    effect_templates: &[EffectTemplate {
        effect_kind: EffectKind::ModifierDelta {
            modifier_kind: ModifierKind::Dexterity,
            stacks: 4,
        },
        target_rule: Some(TARGET_CHARACTER),
    }],
    ..DEXTERITY
};
