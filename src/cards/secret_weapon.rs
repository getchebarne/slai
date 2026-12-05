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
use crate::types::CardPile;
use crate::types::CardRarity;

pub static SECRET_WEAPON: CardTemplate = make_card_template(
    CardName::SecretWeapon,
    CardKind::Skill,
    CardColor::Colorless,
    CardRarity::Rare,
    0,
    CardCostKind::Fixed,
    false,
    true,
    false,
    false,
    &[EffectTemplate {
        effect_kind: EffectKind::CardMove {
            card_pile: CardPile::Hand,
            cost_zero: None,
        },
        target_rule: Some(TargetRule {
            candidate_pool: CandidatePool::CardPileDraw,
            filters: &[CandidateFilter::CardKindAttack],
            selection_kind: SelectionKind::Input { count: 1 },
        }),
    }],
    &[],
    &[],
    PlayRestriction::CardPileDrawHasAttack,
);
// Upgraded
pub static SECRET_WEAPON_PLUS: CardTemplate = CardTemplate {
    upgraded: true,
    exhaust: false, // Doesn't exhaust
    ..SECRET_WEAPON
};
