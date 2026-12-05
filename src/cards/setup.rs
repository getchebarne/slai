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

pub static SETUP: CardTemplate = make_card_template(
    CardName::Setup,
    CardKind::Skill,
    CardColor::Green,
    CardRarity::Uncommon,
    1,
    CardCostKind::Fixed,
    false,
    false,
    false,
    false,
    &[EffectTemplate {
        effect_kind: EffectKind::CardSetupSelect {
            free: true,
            bottom: false,
        },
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
pub static SETUP_PLUS: CardTemplate = CardTemplate {
    upgraded: true,
    cost: 0, // -1 cost
    ..SETUP
};
