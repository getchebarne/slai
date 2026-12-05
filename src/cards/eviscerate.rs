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

pub static EVISCERATE: CardTemplate = make_card_template(
    CardName::Eviscerate,
    CardKind::Attack,
    CardColor::Green,
    CardRarity::Uncommon,
    3,
    CardCostKind::MinusDiscardsThisTurn,
    false,
    false,
    false,
    false,
    &[EffectTemplate {
        effect_kind: EffectKind::DamagePhysical {
            amount: 7,
            instances: 3,
            lifesteal: false,
            if_poisoned: false,
            block_from_hit: false,
            scaled_at: ScaledAt::Now,
        },
        target_rule: Some(TARGET_MONSTER_SELECTED),
    }],
    &[],
    &[],
    PlayRestriction::Always,
);
// Upgraded
pub static EVISCERATE_PLUS: CardTemplate = CardTemplate {
    upgraded: true,
    effect_templates_play: {
        let mut effect_templates = EVISCERATE.effect_templates_play;
        effect_templates[0].effect_kind = EffectKind::DamagePhysical {
            amount: 9,
            instances: 3,
            lifesteal: false,
            if_poisoned: false,
            block_from_hit: false,
            scaled_at: ScaledAt::Now,
        }; // +2 damage
        effect_templates
    },
    ..EVISCERATE
};
