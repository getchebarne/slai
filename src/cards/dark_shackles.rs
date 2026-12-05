use crate::cards::CardTemplate;
use crate::cards::make_card_template;
use crate::effect::EffectKind;
use crate::effect::EffectTemplate;
use crate::effect::TARGET_MONSTER_SELECTED;
use crate::entity::CardCostKind;
use crate::entity::PlayRestriction;
use crate::types::CardColor;
use crate::types::CardKind;
use crate::types::CardName;
use crate::types::CardRarity;

pub static DARK_SHACKLES: CardTemplate = make_card_template(
    CardName::DarkShackles,
    CardKind::Skill,
    CardColor::Colorless,
    CardRarity::Uncommon,
    0,
    CardCostKind::Fixed,
    false,
    true,
    false,
    false,
    &[EffectTemplate {
        effect_kind: EffectKind::StrengthLoseTemp { stacks: 9 },
        target_rule: Some(TARGET_MONSTER_SELECTED),
    }],
    &[],
    &[],
    PlayRestriction::Always,
);
// Upgraded
pub static DARK_SHACKLES_PLUS: CardTemplate = CardTemplate {
    upgraded: true,
    effect_templates_play: {
        let mut effect_templates = DARK_SHACKLES.effect_templates_play;
        effect_templates[0].effect_kind = EffectKind::StrengthLoseTemp { stacks: 15 };
        effect_templates
    },
    ..DARK_SHACKLES
};
