use crate::cards::CardTemplate;
use crate::cards::make_card_template;
use crate::effect::CandidatePool;
use crate::effect::EffectKind;
use crate::effect::EffectTemplate;
use crate::effect::SelectionKind;
use crate::effect::TargetRule;
use crate::entity::CardCostKind;
use crate::entity::PlayRestriction;
use crate::types::CardColor;
use crate::types::CardKind;
use crate::types::CardName;
use crate::types::CardRarity;

pub static THINKING_AHEAD: CardTemplate = make_card_template(
    CardName::ThinkingAhead,
    CardKind::Skill,
    CardColor::Colorless,
    CardRarity::Rare,
    0,
    CardCostKind::Fixed,
    false,
    true,
    false,
    false,
    &[
        EffectTemplate {
            effect_kind: EffectKind::CardDraw { count: 2 },
            target_rule: None,
        },
        EffectTemplate {
            effect_kind: EffectKind::CardSetupSelect {
                free: false,
                bottom: false,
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
pub static THINKING_AHEAD_PLUS: CardTemplate = CardTemplate {
    upgraded: true,
    exhaust: false, // Doesn't exhaust
    ..THINKING_AHEAD
};
