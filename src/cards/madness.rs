use crate::cards::CardTemplate;
use crate::cards::make_card_template;
use crate::effect::CandidateFilter;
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

pub static MADNESS: CardTemplate = make_card_template(
    CardName::Madness,
    CardKind::Skill,
    CardColor::Colorless,
    CardRarity::Uncommon,
    1,
    CardCostKind::Fixed,
    false,
    true,
    false,
    false,
    &[EffectTemplate {
        effect_kind: EffectKind::SetCostOverride {
            amount: 0,
            only_reduce: false,
            random: false,
            scope: CostScope::Combat, // Costs 0 for the rest of combat
        },
        target_rule: Some(TargetRule {
            candidate_pool: CandidatePool::CardPileHand,
            filters: &[CandidateFilter::Costed],
            selection_kind: SelectionKind::Random { count: 1 },
        }),
    }],
    &[],
    &[],
    PlayRestriction::Always,
);
// Upgraded
pub static MADNESS_PLUS: CardTemplate = CardTemplate {
    upgraded: true,
    cost: 0, // -1 cost
    ..MADNESS
};
