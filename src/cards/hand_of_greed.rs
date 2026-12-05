use crate::cards::CardTemplate;
use crate::cards::make_card_template;
use crate::effect::EffectKind;
use crate::effect::EffectTemplate;
use crate::effect::ScaledAt;
use crate::effect::TARGET_MONSTER_SELECTED;
use crate::entity::CardCostKind;
use crate::entity::PlayRestriction;
use crate::types::CardColor;
use crate::types::CardKind;
use crate::types::CardName;
use crate::types::CardRarity;

pub static HAND_OF_GREED: CardTemplate = make_card_template(
    CardName::HandOfGreed,
    CardKind::Attack,
    CardColor::Colorless,
    CardRarity::Rare,
    2,
    CardCostKind::Fixed,
    false,
    false,
    false,
    false,
    &[
        EffectTemplate {
            effect_kind: EffectKind::DamagePhysical {
                amount: 20,
                instances: 1,
                lifesteal: false,
                if_poisoned: false,
                block_from_hit: false,
                scaled_at: ScaledAt::Now,
            },
            target_rule: Some(TARGET_MONSTER_SELECTED),
        },
        EffectTemplate {
            effect_kind: EffectKind::HandOfGreedProc { gold: 20 },
            target_rule: Some(TARGET_MONSTER_SELECTED),
        },
    ],
    &[],
    &[],
    PlayRestriction::Always,
);
// Upgraded
pub static HAND_OF_GREED_PLUS: CardTemplate = CardTemplate {
    upgraded: true,
    effect_templates_play: {
        let mut effect_templates = HAND_OF_GREED.effect_templates_play;
        effect_templates[0].effect_kind = EffectKind::DamagePhysical {
            amount: 25,
            instances: 1,
            lifesteal: false,
            if_poisoned: false,
            block_from_hit: false,
            scaled_at: ScaledAt::Now,
        }; // +5 damage
        effect_templates[1].effect_kind = EffectKind::HandOfGreedProc { gold: 25 }; // +5 gold
        effect_templates
    },
    ..HAND_OF_GREED
};
