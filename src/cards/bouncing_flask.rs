use crate::cards::CardTemplate;
use crate::cards::make_card_template;
use crate::effect::CandidatePool;
use crate::effect::EffectKind;
use crate::effect::EffectTemplate;
use crate::effect::SelectionKind;
use crate::effect::TargetRule;
use crate::entity::CardCostKind;
use crate::entity::PlayRestriction;
use crate::modifier::ModifierKind;
use crate::types::CardColor;
use crate::types::CardKind;
use crate::types::CardName;
use crate::types::CardRarity;

const BOUNCE: EffectTemplate = EffectTemplate {
    effect_kind: EffectKind::ModifierDelta {
        modifier_kind: ModifierKind::Poison,
        stacks: 3,
    },
    target_rule: Some(TargetRule {
        candidate_pool: CandidatePool::Monsters,
        filters: &[],
        selection_kind: SelectionKind::Random { count: 1 },
    }),
};

pub static BOUNCING_FLASK: CardTemplate = make_card_template(
    CardName::BouncingFlask,
    CardKind::Skill,
    CardColor::Green,
    CardRarity::Uncommon,
    2,
    CardCostKind::Fixed,
    false,
    false,
    false,
    false,
    &[BOUNCE, BOUNCE, BOUNCE],
    &[],
    &[],
    PlayRestriction::Always,
);
// Upgraded: one more bounce
pub static BOUNCING_FLASK_PLUS: CardTemplate = CardTemplate {
    upgraded: true,
    effect_templates_play: {
        let mut effect_templates = BOUNCING_FLASK.effect_templates_play;
        effect_templates[3] = BOUNCE; // +1 bounce
        effect_templates
    },
    effect_templates_play_len: 4,
    ..BOUNCING_FLASK
};
