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

pub static NIGHTMARE: CardTemplate = make_card_template(
    CardName::Nightmare,
    CardKind::Skill,
    CardColor::Green,
    CardRarity::Rare,
    3,
    CardCostKind::Fixed,
    false,
    true,
    false,
    false,
    &[EffectTemplate {
        effect_kind: EffectKind::CardNightmareSelect,
        target_rule: Some(TargetRule {
            candidate_pool: CandidatePool::CardPileHand,
            filters: &[],
            selection_kind: SelectionKind::Input { count: 1 },
        }),
    }],
    &[],
    &[],
    PlayRestriction::Always,
);
// Upgraded
pub static NIGHTMARE_PLUS: CardTemplate = CardTemplate {
    upgraded: true,
    cost: 2, // -1 cost
    ..NIGHTMARE
};
