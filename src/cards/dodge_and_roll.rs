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

pub static DODGE_AND_ROLL: CardTemplate = make_card_template(
    CardName::DodgeAndRoll,
    CardKind::Skill,
    CardColor::Green,
    CardRarity::Common,
    1,
    CardCostKind::Fixed,
    false,
    false,
    false,
    false,
    &[
        EffectTemplate {
            kind: EffectKind::BlockGain { amount: 4 },
            target: Some(TARGET_CHARACTER),
        },
        EffectTemplate {
            kind: EffectKind::ModifierDelta {
                kind: ModifierKind::NextTurnBlock,
                stacks: 4,
            },
            target: Some(TARGET_CHARACTER),
        },
    ],
    &[],
    &[],
    PlayRestriction::Always,
);
// Upgraded
pub static DODGE_AND_ROLL_PLUS: CardTemplate = CardTemplate {
    upgraded: true,
    effect_templates_play: {
        let mut effect_templates = DODGE_AND_ROLL.effect_templates_play;
        effect_templates[0].kind = EffectKind::BlockGain { amount: 6 }; // +2 block
        effect_templates[1].kind = EffectKind::ModifierDelta {
            kind: ModifierKind::NextTurnBlock,
            stacks: 6, // +2 next-turn block
        };
        effect_templates
    },
    ..DODGE_AND_ROLL
};
