use crate::effect::EffectKind;
use crate::effect::EffectTemplate;
use crate::potions::PotionTemplate;
use crate::types::PotionName;
use crate::types::PotionRarity;

pub static DISTILLED_CHAOS: PotionTemplate = PotionTemplate {
    name: PotionName::DistilledChaos,
    rarity: PotionRarity::Uncommon,
    combat_only: true,
    doubled: false,
    effect_templates: &[EffectTemplate {
        effect_kind: EffectKind::CardPlayFromCardPileDrawTop,
        target_rule: None,
    }; 3],
};
// Doubled
pub static DISTILLED_CHAOS_DOUBLED: PotionTemplate = PotionTemplate {
    doubled: true,
    effect_templates: &[EffectTemplate {
        effect_kind: EffectKind::CardPlayFromCardPileDrawTop,
        target_rule: None,
    }; 6],
    ..DISTILLED_CHAOS
};
