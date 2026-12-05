use crate::effect::EffectKind;
use crate::effect::EffectTemplate;
use crate::potions::PotionTemplate;
use crate::types::PotionName;
use crate::types::PotionRarity;

pub static SMOKE_BOMB: PotionTemplate = PotionTemplate {
    name: PotionName::SmokeBomb,
    rarity: PotionRarity::Rare,
    combat_only: true,
    doubled: false,
    effect_templates: &[EffectTemplate {
        effect_kind: EffectKind::CombatEnd {
            escaped_character: true,
        },
        target_rule: None,
    }],
};
