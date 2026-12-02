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
    effects: &[EffectTemplate {
        kind: EffectKind::CardPlayFromCardPileDrawTop,
        target: None,
    }; 3],
};
// Doubled
pub static DISTILLED_CHAOS_DOUBLED: PotionTemplate = PotionTemplate {
    doubled: true,
    effects: &[EffectTemplate {
        kind: EffectKind::CardPlayFromCardPileDrawTop,
        target: None,
    }; 6],
    ..DISTILLED_CHAOS
};
