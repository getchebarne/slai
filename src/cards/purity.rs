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

pub static PURITY: CardTemplate = make_card_template(
    CardName::Purity,
    CardKind::Skill,
    CardColor::Colorless,
    CardRarity::Uncommon,
    0,
    CardCostKind::Fixed,
    false,
    true,
    false,
    false,
    &[EffectTemplate {
        effect_kind: EffectKind::CardExhaust,
        target_rule: Some(TargetRule {
            candidate_pool: CandidatePool::CardPileHand,
            filters: &[],
            selection_kind: SelectionKind::InputUpTo { count: 3 },
        }),
    }],
    &[],
    &[],
    PlayRestriction::Always,
);
// Upgraded
pub static PURITY_PLUS: CardTemplate = CardTemplate {
    upgraded: true,
    effect_templates_play: {
        let mut effect_templates = PURITY.effect_templates_play;
        effect_templates[0].target_rule = Some(TargetRule {
            candidate_pool: CandidatePool::CardPileHand,
            filters: &[],
            selection_kind: SelectionKind::InputUpTo { count: 5 }, // +2 Cards
        });
        effect_templates
    },
    ..PURITY
};
