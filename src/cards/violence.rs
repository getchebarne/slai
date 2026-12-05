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

pub static VIOLENCE: CardTemplate = make_card_template(
    CardName::Violence,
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
            selection_kind: SelectionKind::Random { count: 3 },
        }),
    }],
    &[],
    &[],
    PlayRestriction::Always,
);
// Upgraded
pub static VIOLENCE_PLUS: CardTemplate = CardTemplate {
    upgraded: true,
    effect_templates_play: {
        let mut effect_templates = VIOLENCE.effect_templates_play;
        effect_templates[0].target_rule = Some(TargetRule {
            candidate_pool: CandidatePool::CardPileDraw,
            filters: &[CandidateFilter::CardKindAttack],
            selection_kind: SelectionKind::Random { count: 4 }, // +1 Card
        });
        effect_templates
    },
    ..VIOLENCE
};
