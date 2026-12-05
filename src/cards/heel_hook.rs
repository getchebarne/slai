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

pub static HEEL_HOOK: CardTemplate = make_card_template(
    CardName::HeelHook,
    CardKind::Attack,
    CardColor::Green,
    CardRarity::Uncommon,
    1,
    CardCostKind::Fixed,
    false,
    false,
    false,
    false,
    &[EffectTemplate {
        effect_kind: EffectKind::HeelHookProc { damage: 5 },
        target_rule: Some(TARGET_MONSTER_SELECTED),
    }],
    &[],
    &[],
    PlayRestriction::Always,
);
// Upgraded
pub static HEEL_HOOK_PLUS: CardTemplate = CardTemplate {
    upgraded: true,
    effect_templates_play: {
        let mut effect_templates = HEEL_HOOK.effect_templates_play;
        effect_templates[0].effect_kind = EffectKind::HeelHookProc { damage: 8 }; // +3 damage
        effect_templates
    },
    ..HEEL_HOOK
};
