use crate::cards::CardTemplate;
use crate::cards::make_card_template;
use crate::effect::EffectKind;
use crate::effect::EffectTemplate;
use crate::effect::TARGET_CHARACTER;
use crate::entity::CardCostKind;
use crate::entity::PlayRestriction;
use crate::types::CardColor;
use crate::types::CardKind;
use crate::types::CardName;
use crate::types::CardRarity;

pub static ESCAPE_PLAN: CardTemplate = make_card_template(
    CardName::EscapePlan,
    CardKind::Skill,
    CardColor::Green,
    CardRarity::Uncommon,
    0,
    CardCostKind::Fixed,
    false,
    false,
    false,
    false,
    &[
        EffectTemplate {
            effect_kind: EffectKind::CardDraw { count: 1 },
            target_rule: None,
        },
        EffectTemplate {
            effect_kind: EffectKind::EscapePlanCheck { block: 3 },
            target_rule: Some(TARGET_CHARACTER),
        },
    ],
    &[],
    &[],
    PlayRestriction::Always,
);
// Upgraded
pub static ESCAPE_PLAN_PLUS: CardTemplate = CardTemplate {
    upgraded: true,
    effect_templates_play: {
        let mut effect_templates = ESCAPE_PLAN.effect_templates_play;
        effect_templates[1].effect_kind = EffectKind::EscapePlanCheck { block: 5 }; // +2 block
        effect_templates
    },
    ..ESCAPE_PLAN
};
