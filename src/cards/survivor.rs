use crate::cards::CardTemplate;
use crate::cards::make_card_template;
use crate::effect::CandidatePool;
use crate::effect::DiscardSource;
use crate::effect::EffectKind;
use crate::effect::EffectTemplate;
use crate::effect::SelectionKind;
use crate::effect::TARGET_CHARACTER;
use crate::effect::TargetRule;
use crate::entity::CardCostKind;
use crate::entity::PlayRestriction;
use crate::types::CardColor;
use crate::types::CardKind;
use crate::types::CardName;
use crate::types::CardRarity;

pub static SURVIVOR: CardTemplate = make_card_template(
    CardName::Survivor,
    CardKind::Skill,
    CardColor::Green,
    CardRarity::Basic,
    1,
    CardCostKind::Fixed,
    false,
    false,
    false,
    false,
    &[
        EffectTemplate {
            effect_kind: EffectKind::BlockGain { amount: 8 },
            target_rule: Some(TARGET_CHARACTER),
        },
        EffectTemplate {
            effect_kind: EffectKind::CardDiscard {
                source: DiscardSource::Explicit, // Triggers on-discard synergies
            },
            target_rule: Some(TargetRule {
                candidate_pool: CandidatePool::CardPileHand,
                filters: &[],
                selection_kind: SelectionKind::Input { count: 1 },
            }),
        },
    ],
    &[],
    &[],
    PlayRestriction::Always,
);
// Upgraded
pub static SURVIVOR_PLUS: CardTemplate = CardTemplate {
    upgraded: true,
    effect_templates_play: {
        let mut effect_templates = SURVIVOR.effect_templates_play;
        effect_templates[0].effect_kind = EffectKind::BlockGain { amount: 11 }; // +3 block
        effect_templates
    },
    ..SURVIVOR
};
