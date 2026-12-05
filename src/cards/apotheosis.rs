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

const fn upgrade_all(pool: CandidatePool) -> EffectTemplate {
    EffectTemplate {
        effect_kind: EffectKind::CardUpgrade,
        target_rule: Some(TargetRule {
            candidate_pool: pool,
            filters: &[CandidateFilter::Upgradeable],
            selection_kind: SelectionKind::All,
        }),
    }
}

pub static APOTHEOSIS: CardTemplate = make_card_template(
    CardName::Apotheosis,
    CardKind::Skill,
    CardColor::Colorless,
    CardRarity::Rare,
    2,
    CardCostKind::Fixed,
    false,
    true,
    false,
    false,
    &[
        upgrade_all(CandidatePool::CardPileHand),
        upgrade_all(CandidatePool::CardPileDraw),
        upgrade_all(CandidatePool::CardPileDiscard),
        upgrade_all(CandidatePool::CardPileExhaust),
    ],
    &[],
    &[],
    PlayRestriction::Always,
);
// Upgraded
pub static APOTHEOSIS_PLUS: CardTemplate = CardTemplate {
    upgraded: true,
    cost: 1, // -1 cost
    ..APOTHEOSIS
};
