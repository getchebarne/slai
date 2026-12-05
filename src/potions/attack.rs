use crate::consts::DISCOVER_ROLL_COUNT;
use crate::effect::EffectKind;
use crate::effect::EffectTemplate;
use crate::effect::effect_discover_select;
use crate::potions::PotionTemplate;
use crate::types::CardColor;
use crate::types::CardKind;
use crate::types::CardPile;
use crate::types::CostScope;
use crate::types::PotionName;
use crate::types::PotionRarity;

pub static ATTACK: PotionTemplate = PotionTemplate {
    name: PotionName::Attack,
    rarity: PotionRarity::Common,
    combat_only: true,
    doubled: false,
    effect_templates: &[
        EffectTemplate {
            effect_kind: EffectKind::CardDiscoverRoll {
                card_kind: Some(CardKind::Attack),
                color: CardColor::Green,
                exclude: &[],
                count: DISCOVER_ROLL_COUNT,
            },
            target_rule: None,
        },
        effect_discover_select(Some(CostScope::Turn), CardPile::Hand, 1, true),
    ],
};
// Doubled
pub static ATTACK_DOUBLED: PotionTemplate = PotionTemplate {
    doubled: true,
    effect_templates: &[
        EffectTemplate {
            effect_kind: EffectKind::CardDiscoverRoll {
                card_kind: Some(CardKind::Attack),
                color: CardColor::Green,
                exclude: &[],
                count: DISCOVER_ROLL_COUNT,
            },
            target_rule: None,
        },
        effect_discover_select(Some(CostScope::Turn), CardPile::Hand, 2, true),
    ],
    ..ATTACK
};
