use crate::cards::CardTemplate;
use crate::cards::make_card_template;
use crate::effect::EffectKind;
use crate::effect::EffectTemplate;
use crate::effect::ScaledAt;
use crate::effect::TARGET_MONSTER_SELECTED;
use crate::effect::TARGET_SOURCE;
use crate::entity::CardCostKind;
use crate::entity::PlayRestriction;
use crate::types::CardColor;
use crate::types::CardKind;
use crate::types::CardName;
use crate::types::CardPile;
use crate::types::CardRarity;

pub static ENDLESS_AGONY: CardTemplate = make_card_template(
    CardName::EndlessAgony,
    CardKind::Attack,
    CardColor::Green,
    CardRarity::Uncommon,
    0,
    CardCostKind::Fixed,
    false,
    true,
    false,
    false,
    &[EffectTemplate {
        effect_kind: EffectKind::DamagePhysical {
            amount: 4,
            instances: 1,
            lifesteal: false,
            if_poisoned: false,
            block_from_hit: false,
            scaled_at: ScaledAt::Now,
        },
        target_rule: Some(TARGET_MONSTER_SELECTED),
    }],
    &[],
    // Drawing it adds a copy of it, as drawn, to the hand
    &[EffectTemplate {
        effect_kind: EffectKind::CardDuplicate {
            card_pile: CardPile::Hand,
        },
        target_rule: Some(TARGET_SOURCE),
    }],
    PlayRestriction::Always,
);
// Upgraded
pub static ENDLESS_AGONY_PLUS: CardTemplate = CardTemplate {
    upgraded: true,
    effect_templates_play: {
        let mut effect_templates = ENDLESS_AGONY.effect_templates_play;
        effect_templates[0].effect_kind = EffectKind::DamagePhysical {
            amount: 6,
            instances: 1,
            lifesteal: false,
            if_poisoned: false,
            block_from_hit: false,
            scaled_at: ScaledAt::Now,
        }; // +2 damage
        effect_templates
    },
    ..ENDLESS_AGONY
};
