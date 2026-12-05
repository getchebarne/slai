use crate::cards::CardTemplate;
use crate::cards::make_card_template;
use crate::effect::EffectKind;
use crate::effect::EffectTemplate;
use crate::effect::ScaledAt;
use crate::effect::TARGET_MONSTERS_ALL;
use crate::entity::CardCostKind;
use crate::entity::PlayRestriction;
use crate::types::CardColor;
use crate::types::CardKind;
use crate::types::CardName;
use crate::types::CardRarity;

pub static DRAMATIC_ENTRANCE: CardTemplate = make_card_template(
    CardName::DramaticEntrance,
    CardKind::Attack,
    CardColor::Colorless,
    CardRarity::Uncommon,
    0,
    CardCostKind::Fixed,
    false,
    true,
    false,
    true,
    &[EffectTemplate {
        effect_kind: EffectKind::DamagePhysical {
            amount: 8,
            instances: 1,
            lifesteal: false,
            if_poisoned: false,
            block_from_hit: false,
            scaled_at: ScaledAt::Now,
        },
        target_rule: Some(TARGET_MONSTERS_ALL),
    }],
    &[],
    &[],
    PlayRestriction::Always,
);
// Upgraded
pub static DRAMATIC_ENTRANCE_PLUS: CardTemplate = CardTemplate {
    upgraded: true,
    effect_templates_play: {
        let mut effect_templates = DRAMATIC_ENTRANCE.effect_templates_play;
        effect_templates[0].effect_kind = EffectKind::DamagePhysical {
            amount: 12,
            instances: 1,
            lifesteal: false,
            if_poisoned: false,
            block_from_hit: false,
            scaled_at: ScaledAt::Now,
        }; // +4 damage
        effect_templates
    },
    ..DRAMATIC_ENTRANCE
};
