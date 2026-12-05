use crate::cards::CardTemplate;
use crate::cards::make_card_template;
use crate::effect::EffectKind;
use crate::effect::EffectTemplate;
use crate::effect::TARGET_MONSTER_SELECTED;
use crate::entity::CardCostKind;
use crate::entity::PlayRestriction;
use crate::modifier::ModifierKind;
use crate::types::CardColor;
use crate::types::CardKind;
use crate::types::CardName;
use crate::types::CardRarity;

pub static CORPSE_EXPLOSION: CardTemplate = make_card_template(
    CardName::CorpseExplosion,
    CardKind::Skill,
    CardColor::Green,
    CardRarity::Rare,
    2,
    CardCostKind::Fixed,
    false,
    false,
    false,
    false,
    &[
        EffectTemplate {
            kind: EffectKind::ModifierDelta {
                kind: ModifierKind::Poison,
                stacks: 6,
            },
            target: Some(TARGET_MONSTER_SELECTED),
        },
        EffectTemplate {
            kind: EffectKind::ModifierDelta {
                kind: ModifierKind::CorpseExplosion,
                stacks: 1,
            },
            target: Some(TARGET_MONSTER_SELECTED),
        },
    ],
    &[],
    &[],
    PlayRestriction::Always,
);
// Upgraded
pub static CORPSE_EXPLOSION_PLUS: CardTemplate = CardTemplate {
    upgraded: true,
    effect_templates_play: {
        let mut effect_templates = CORPSE_EXPLOSION.effect_templates_play;
        effect_templates[0].kind = EffectKind::ModifierDelta {
            kind: ModifierKind::Poison,
            stacks: 9, // +3 poison
        };
        effect_templates
    },
    ..CORPSE_EXPLOSION
};
