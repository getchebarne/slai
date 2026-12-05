use crate::cards::CardTemplate;
use crate::cards::make_card_template;
use crate::effect::EffectKind;
use crate::effect::EffectTemplate;
use crate::effect::TARGET_CHARACTER;
use crate::entity::CardCostKind;
use crate::entity::PlayRestriction;
use crate::modifier::ModifierKind;
use crate::types::CardColor;
use crate::types::CardKind;
use crate::types::CardName;
use crate::types::CardRarity;

pub static WELL_LAID_PLANS: CardTemplate = make_card_template(
    CardName::WellLaidPlans,
    CardKind::Power,
    CardColor::Green,
    CardRarity::Uncommon,
    1,
    CardCostKind::Fixed,
    false,
    false,
    false,
    false,
    &[EffectTemplate {
        kind: EffectKind::ModifierDelta {
            kind: ModifierKind::Retain,
            stacks: 1,
        },
        target: Some(TARGET_CHARACTER),
    }],
    &[],
    &[],
    PlayRestriction::Always,
);
// Upgraded
pub static WELL_LAID_PLANS_PLUS: CardTemplate = CardTemplate {
    upgraded: true,
    effect_templates_play: {
        let mut effect_templates = WELL_LAID_PLANS.effect_templates_play;
        effect_templates[0].kind = EffectKind::ModifierDelta {
            kind: ModifierKind::Retain,
            stacks: 2, // +1 stack
        };
        effect_templates
    },
    ..WELL_LAID_PLANS
};
