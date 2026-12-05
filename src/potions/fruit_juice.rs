use crate::effect::Amount;
use crate::effect::EffectKind;
use crate::effect::EffectTemplate;
use crate::effect::TARGET_CHARACTER;
use crate::potions::PotionTemplate;
use crate::types::DeltaSign;
use crate::types::PotionName;
use crate::types::PotionRarity;

// The MaxHealthDelta handler heals by the same amount
pub static FRUIT_JUICE: PotionTemplate = PotionTemplate {
    name: PotionName::FruitJuice,
    rarity: PotionRarity::Rare,
    combat_only: false,
    doubled: false,
    effect_templates: &[EffectTemplate {
        effect_kind: EffectKind::MaxHealthDelta {
            sign: DeltaSign::Gain,
            amount: Amount::Absolute(5),
        },
        target_rule: Some(TARGET_CHARACTER),
    }],
};
// Doubled
pub static FRUIT_JUICE_DOUBLED: PotionTemplate = PotionTemplate {
    doubled: true,
    effect_templates: &[EffectTemplate {
        effect_kind: EffectKind::MaxHealthDelta {
            sign: DeltaSign::Gain,
            amount: Amount::Absolute(10),
        },
        target_rule: Some(TARGET_CHARACTER),
    }],
    ..FRUIT_JUICE
};
