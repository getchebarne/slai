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
use crate::types::CostScope;

pub static ENLIGHTENMENT: CardTemplate = make_card_template(
    CardName::Enlightenment,
    CardKind::Skill,
    CardColor::Colorless,
    CardRarity::Uncommon,
    0,
    CardCostKind::Fixed,
    false,
    false,
    false,
    false,
    &[EffectTemplate {
        effect_kind: EffectKind::SetCostOverride {
            amount: 1,
            only_reduce: true,
            random: false,
            scope: CostScope::Turn,
        },
        target_rule: Some(TargetRule {
            candidate_pool: CandidatePool::CardPileHand,
            filters: &[],
            selection_kind: SelectionKind::All,
        }),
    }],
    &[],
    &[],
    PlayRestriction::Always,
);
// Upgraded
pub static ENLIGHTENMENT_PLUS: CardTemplate = make_card_template(
    CardName::Enlightenment,
    CardKind::Skill,
    CardColor::Colorless,
    CardRarity::Uncommon,
    0,
    CardCostKind::Fixed,
    true,
    false,
    false,
    false,
    &[
        EffectTemplate {
            effect_kind: EffectKind::SetCostOverride {
                amount: 1,
                only_reduce: true,
                random: false,
                scope: CostScope::Turn,
            },
            target_rule: Some(TargetRule {
                candidate_pool: CandidatePool::CardPileHand,
                filters: &[],
                selection_kind: SelectionKind::All,
            }),
        },
        // Also discounts for the rest of combat
        EffectTemplate {
            effect_kind: EffectKind::SetCostOverride {
                amount: 1,
                only_reduce: true,
                random: false,
                scope: CostScope::Combat,
            },
            target_rule: Some(TargetRule {
                candidate_pool: CandidatePool::CardPileHand,
                filters: &[],
                selection_kind: SelectionKind::All,
            }),
        },
    ],
    &[],
    &[],
    PlayRestriction::Always,
);
