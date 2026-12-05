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

const HIT: EffectTemplate = EffectTemplate {
    effect_kind: EffectKind::DamagePhysical {
        amount: 4,
        instances: 1,
        lifesteal: false,
        if_poisoned: false,
        block_from_hit: false,
        scaled_at: ScaledAt::Now,
    },
    target_rule: Some(TARGET_MONSTERS_ALL),
};
const HIT_PLUS: EffectTemplate = EffectTemplate {
    effect_kind: EffectKind::DamagePhysical {
        amount: 6,
        instances: 1,
        lifesteal: false,
        if_poisoned: false,
        block_from_hit: false,
        scaled_at: ScaledAt::Now,
    }, // +2 damage
    target_rule: Some(TARGET_MONSTERS_ALL),
};

pub static DAGGER_SPRAY: CardTemplate = make_card_template(
    CardName::DaggerSpray,
    CardKind::Attack,
    CardColor::Green,
    CardRarity::Common,
    1,
    CardCostKind::Fixed,
    false,
    false,
    false,
    false,
    // Two sweeps: every Monster takes the first hit before any takes the second
    &[HIT, HIT],
    &[],
    &[],
    PlayRestriction::Always,
);
// Upgraded
pub static DAGGER_SPRAY_PLUS: CardTemplate = CardTemplate {
    upgraded: true,
    effect_templates_play: {
        let mut effect_templates = DAGGER_SPRAY.effect_templates_play;
        effect_templates[0] = HIT_PLUS;
        effect_templates[1] = HIT_PLUS;
        effect_templates
    },
    ..DAGGER_SPRAY
};
