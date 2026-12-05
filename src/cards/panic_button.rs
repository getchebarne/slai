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

pub static PANIC_BUTTON: CardTemplate = make_card_template(
    CardName::PanicButton,
    CardKind::Skill,
    CardColor::Colorless,
    CardRarity::Uncommon,
    0,
    CardCostKind::Fixed,
    false,
    true,
    false,
    false,
    &[
        EffectTemplate {
            kind: EffectKind::BlockGain { amount: 30 },
            target: Some(TARGET_CHARACTER),
        },
        EffectTemplate {
            kind: EffectKind::ModifierDelta {
                kind: ModifierKind::NoBlock,
                stacks: 2,
            },
            target: Some(TARGET_CHARACTER),
        },
    ],
    &[],
    &[],
    PlayRestriction::Always,
);
// Upgraded
pub static PANIC_BUTTON_PLUS: CardTemplate = CardTemplate {
    upgraded: true,
    effect_templates_play: {
        let mut effect_templates = PANIC_BUTTON.effect_templates_play;
        effect_templates[0].kind = EffectKind::BlockGain { amount: 40 }; // +10 block
        effect_templates
    },
    ..PANIC_BUTTON
};
