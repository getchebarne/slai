use crate::effect::Amount;
use crate::effect::EffectKind;
use crate::effect::EffectTemplate;
use crate::effect::ReadAt;
use crate::effect::Rounding;
use crate::effect::TARGET_CHARACTER;
use crate::potions::PotionTemplate;
use crate::types::DeltaSign;
use crate::types::PotionName;
use crate::types::PotionRarity;

// Never drinkable; the death hook in `process_effect_death` revives with this heal
pub static FAIRY: PotionTemplate = PotionTemplate {
    name: PotionName::Fairy,
    rarity: PotionRarity::Rare,
    combat_only: true,
    doubled: false,
    effect_templates: &[EffectTemplate {
        effect_kind: EffectKind::HealthDelta {
            sign: DeltaSign::Gain,
            amount: Amount::Relative {
                numerator: 30,
                denominator: 100,
                rounding: Rounding::TruncateMinOne,
                read_at: ReadAt::Now,
            },
        },
        target_rule: Some(TARGET_CHARACTER),
    }],
};
// Doubled
pub static FAIRY_DOUBLED: PotionTemplate = PotionTemplate {
    doubled: true,
    effect_templates: &[EffectTemplate {
        effect_kind: EffectKind::HealthDelta {
            sign: DeltaSign::Gain,
            amount: Amount::Relative {
                numerator: 60,
                denominator: 100,
                rounding: Rounding::TruncateMinOne,
                read_at: ReadAt::Now,
            },
        },
        target_rule: Some(TARGET_CHARACTER),
    }],
    ..FAIRY
};
