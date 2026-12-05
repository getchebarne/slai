use crate::effect::EffectKind;
use crate::effect::EffectTemplate;
use crate::effect::TARGET_CHARACTER;
use crate::potions::PotionTemplate;
use crate::types::PotionName;
use crate::types::PotionRarity;

pub static BLOCK: PotionTemplate = PotionTemplate {
    name: PotionName::Block,
    rarity: PotionRarity::Common,
    combat_only: true,
    doubled: false,
    effect_templates: &[EffectTemplate {
        effect_kind: EffectKind::BlockGain { amount: 12 },
        target_rule: Some(TARGET_CHARACTER),
    }],
};
// Doubled
pub static BLOCK_DOUBLED: PotionTemplate = PotionTemplate {
    doubled: true,
    effect_templates: &[EffectTemplate {
        effect_kind: EffectKind::BlockGain { amount: 24 },
        target_rule: Some(TARGET_CHARACTER),
    }],
    ..BLOCK
};
