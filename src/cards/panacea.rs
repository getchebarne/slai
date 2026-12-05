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

pub static PANACEA: CardTemplate = make_card_template(
    CardName::Panacea,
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
        kind: EffectKind::ModifierDelta {
            kind: ModifierKind::Artifact,
            stacks: 1,
        },
        target: Some(TARGET_CHARACTER),
    }],
    &[],
    &[],
    PlayRestriction::Always,
);
// Upgraded
pub static PANACEA_PLUS: CardTemplate = CardTemplate {
    upgraded: true,
    effect_templates_play: {
        let mut effect_templates = PANACEA.effect_templates_play;
        effect_templates[0].kind = EffectKind::ModifierDelta {
            kind: ModifierKind::Artifact,
            stacks: 2,
        }; // +1 artifact
        effect_templates
    },
    ..PANACEA
};
