use crate::cards::CardTemplate;
use crate::cards::make_card_template;
use crate::effect::EffectKind;
use crate::effect::EffectTemplate;
use crate::effect::TARGET_CHARACTER;
use crate::effect::TARGET_MONSTER_SELECTED;
use crate::entity::CardCostKind;
use crate::entity::PlayRestriction;
use crate::modifier::ModifierKind;
use crate::types::CardColor;
use crate::types::CardKind;
use crate::types::CardName;
use crate::types::CardRarity;

pub static LEG_SWEEP: CardTemplate = make_card_template(
    CardName::LegSweep,
    CardKind::Skill,
    CardColor::Green,
    CardRarity::Uncommon,
    2,
    CardCostKind::Fixed,
    false,
    false,
    false,
    false,
    &[
        EffectTemplate {
            kind: EffectKind::ModifierDelta {
                kind: ModifierKind::Weak,
                stacks: 2,
            },
            target: Some(TARGET_MONSTER_SELECTED),
        },
        EffectTemplate {
            kind: EffectKind::BlockGain { amount: 11 },
            target: Some(TARGET_CHARACTER),
        },
    ],
    &[],
    &[],
    PlayRestriction::Always,
);
// Upgraded
pub static LEG_SWEEP_PLUS: CardTemplate = CardTemplate {
    upgraded: true,
    effects_play: {
        let mut effects = LEG_SWEEP.effects_play;
        effects[0].kind = EffectKind::ModifierDelta {
            kind: ModifierKind::Weak,
            stacks: 3, // +1 stack
        };
        effects[1].kind = EffectKind::BlockGain { amount: 14 }; // +3 block
        effects
    },
    ..LEG_SWEEP
};
