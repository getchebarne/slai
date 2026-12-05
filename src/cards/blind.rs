use crate::cards::CardTemplate;
use crate::cards::make_card_template;
use crate::effect::EffectKind;
use crate::effect::EffectTemplate;
use crate::effect::TARGET_MONSTER_SELECTED;
use crate::effect::TARGET_MONSTERS_ALL;
use crate::entity::CardCostKind;
use crate::entity::PlayRestriction;
use crate::modifier::ModifierKind;
use crate::types::CardColor;
use crate::types::CardKind;
use crate::types::CardName;
use crate::types::CardRarity;

pub static BLIND: CardTemplate = make_card_template(
    CardName::Blind,
    CardKind::Skill,
    CardColor::Colorless,
    CardRarity::Uncommon,
    0,
    CardCostKind::Fixed,
    false,
    false,
    false,
    false,
    &[EffectTemplate {
        kind: EffectKind::ModifierDelta {
            kind: ModifierKind::Weak,
            stacks: 2,
        },
        target: Some(TARGET_MONSTER_SELECTED),
    }],
    &[],
    &[],
    PlayRestriction::Always,
);
// Upgraded
pub static BLIND_PLUS: CardTemplate = CardTemplate {
    upgraded: true,
    effect_templates_play: {
        let mut effect_templates = BLIND.effect_templates_play;
        effect_templates[0].target = Some(TARGET_MONSTERS_ALL); // Targets all Monsters
        effect_templates
    },
    ..BLIND
};
