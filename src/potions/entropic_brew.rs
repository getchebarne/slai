use crate::consts::POTION_SLOTS_MAX;
use crate::effect::EffectKind;
use crate::effect::EffectTemplate;
use crate::potions::PotionTemplate;
use crate::types::PotionName;
use crate::types::PotionRarity;

pub static ENTROPIC_BREW: PotionTemplate = PotionTemplate {
    name: PotionName::EntropicBrew,
    rarity: PotionRarity::Rare,
    combat_only: false,
    doubled: false,
    effect_templates: &[EffectTemplate {
        kind: EffectKind::PotionAddRandom {
            limited: true,
            uniform: false,
        },
        target: None,
    }; POTION_SLOTS_MAX],
};
