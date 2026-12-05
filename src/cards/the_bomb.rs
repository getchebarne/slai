use crate::cards::CardTemplate;
use crate::cards::make_card_template;
use crate::consts::BOMB_FUSE_TURNS;
use crate::effect::EffectKind;
use crate::effect::EffectTemplate;
use crate::entity::CardCostKind;
use crate::entity::PlayRestriction;
use crate::types::CardColor;
use crate::types::CardKind;
use crate::types::CardName;
use crate::types::CardRarity;

pub static THE_BOMB: CardTemplate = make_card_template(
    CardName::TheBomb,
    CardKind::Skill,
    CardColor::Colorless,
    CardRarity::Rare,
    2,
    CardCostKind::Fixed,
    false,
    false,
    false,
    false,
    &[EffectTemplate {
        effect_kind: EffectKind::BombArm {
            turns: BOMB_FUSE_TURNS,
            damage: 40,
        },
        target_rule: None,
    }],
    &[],
    &[],
    PlayRestriction::Always,
);
// Upgraded
pub static THE_BOMB_PLUS: CardTemplate = CardTemplate {
    upgraded: true,
    effect_templates_play: {
        let mut effect_templates = THE_BOMB.effect_templates_play;
        effect_templates[0].effect_kind = EffectKind::BombArm {
            turns: BOMB_FUSE_TURNS,
            damage: 50, // +10 damage
        };
        effect_templates
    },
    ..THE_BOMB
};
