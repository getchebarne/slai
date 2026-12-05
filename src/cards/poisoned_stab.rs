use crate::cards::CardTemplate;
use crate::cards::make_card_template;
use crate::effect::EffectKind;
use crate::effect::EffectTemplate;
use crate::effect::ScaledAt;
use crate::effect::TARGET_MONSTER_SELECTED;
use crate::entity::CardCostKind;
use crate::entity::PlayRestriction;
use crate::modifier::ModifierKind;
use crate::types::CardColor;
use crate::types::CardKind;
use crate::types::CardName;
use crate::types::CardRarity;

pub static POISONED_STAB: CardTemplate = make_card_template(
    CardName::PoisonedStab,
    CardKind::Attack,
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
            kind: EffectKind::DamagePhysical {
                amount: 6,
                instances: 1,
                lifesteal: false,
                if_poisoned: false,
                block_from_hit: false,
                scaled_at: ScaledAt::Now,
            },
            target: Some(TARGET_MONSTER_SELECTED),
        },
        EffectTemplate {
            kind: EffectKind::ModifierDelta {
                kind: ModifierKind::Poison,
                stacks: 3,
            },
            target: Some(TARGET_MONSTER_SELECTED),
        },
    ],
    &[],
    &[],
    PlayRestriction::Always,
);
// Upgraded: +2 damage, +1 poison
pub static POISONED_STAB_PLUS: CardTemplate = CardTemplate {
    upgraded: true,
    effect_templates_play: {
        let mut effect_templates = POISONED_STAB.effect_templates_play;
        effect_templates[0].kind = EffectKind::DamagePhysical {
            amount: 8,
            instances: 1,
            lifesteal: false,
            if_poisoned: false,
            block_from_hit: false,
            scaled_at: ScaledAt::Now,
        }; // +2 damage
        effect_templates[1].kind = EffectKind::ModifierDelta {
            kind: ModifierKind::Poison,
            stacks: 4, // +1 poison
        };
        effect_templates
    },
    ..POISONED_STAB
};
