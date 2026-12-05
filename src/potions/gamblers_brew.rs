use crate::effect::EffectKind;
use crate::effect::EffectTemplate;
use crate::potions::PotionTemplate;
use crate::types::PotionName;
use crate::types::PotionRarity;

pub static GAMBLERS_BREW: PotionTemplate = PotionTemplate {
    name: PotionName::GamblersBrew,
    rarity: PotionRarity::Uncommon,
    combat_only: true,
    doubled: false,
    effect_templates: &[EffectTemplate {
        effect_kind: EffectKind::Gamble {
            choose_discards: true,
        },
        target_rule: None,
    }],
};
