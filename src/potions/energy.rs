use crate::effect::EffectKind;
use crate::effect::EffectTemplate;
use crate::potions::PotionTemplate;
use crate::types::DeltaSign;
use crate::types::PotionName;
use crate::types::PotionRarity;

pub static ENERGY: PotionTemplate = PotionTemplate {
    name: PotionName::Energy,
    rarity: PotionRarity::Common,
    combat_only: true,
    doubled: false,
    effects: &[EffectTemplate {
        kind: EffectKind::EnergyDelta {
            sign: DeltaSign::Gain,
            amount: 2,
        },
        target: None,
    }],
};
// Doubled
pub static ENERGY_DOUBLED: PotionTemplate = PotionTemplate {
    doubled: true,
    effects: &[EffectTemplate {
        kind: EffectKind::EnergyDelta {
            sign: DeltaSign::Gain,
            amount: 4,
        },
        target: None,
    }],
    ..ENERGY
};
