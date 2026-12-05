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

pub static MASTERFUL_STAB: CardTemplate = make_card_template(
    CardName::MasterfulStab,
    CardKind::Attack,
    CardColor::Green,
    CardRarity::Uncommon,
    0,
    CardCostKind::GrowsOnDamageInstanceTaken,
    false,
    false,
    false,
    false,
    &[EffectTemplate {
        effect_kind: EffectKind::DamagePhysical {
            amount: 12,
            instances: 1,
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
pub static MASTERFUL_STAB_PLUS: CardTemplate = CardTemplate {
    upgraded: true,
    effect_templates_play: {
        let mut effect_templates = MASTERFUL_STAB.effect_templates_play;
        effect_templates[0].effect_kind = EffectKind::DamagePhysical {
            amount: 16,
            instances: 1,
            lifesteal: false,
            if_poisoned: false,
            block_from_hit: false,
            scaled_at: ScaledAt::Now,
        }; // +4 damage
        effect_templates
    },
    ..MASTERFUL_STAB
};
