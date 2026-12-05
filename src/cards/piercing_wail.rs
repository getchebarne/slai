use crate::cards::CardTemplate;
use crate::cards::make_card_template;
use crate::effect::EffectKind;
use crate::effect::EffectTemplate;
use crate::effect::TARGET_MONSTERS_ALL;
use crate::entity::CardCostKind;
use crate::entity::PlayRestriction;
use crate::types::CardColor;
use crate::types::CardKind;
use crate::types::CardName;
use crate::types::CardRarity;

pub static PIERCING_WAIL: CardTemplate = make_card_template(
    CardName::PiercingWail,
    CardKind::Skill,
    CardColor::Green,
    CardRarity::Common,
    1,
    CardCostKind::Fixed,
    false,
    true,
    false,
    false,
    &[EffectTemplate {
        effect_kind: EffectKind::StrengthLoseTemp { stacks: 6 },
        target_rule: Some(TARGET_MONSTERS_ALL),
    }],
    &[],
    &[],
    PlayRestriction::Always,
);
// Upgraded
pub static PIERCING_WAIL_PLUS: CardTemplate = CardTemplate {
    upgraded: true,
    effect_templates_play: {
        let mut effect_templates = PIERCING_WAIL.effect_templates_play;
        effect_templates[0].effect_kind = EffectKind::StrengthLoseTemp { stacks: 8 };
        effect_templates
    },
    ..PIERCING_WAIL
};
