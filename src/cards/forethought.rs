use crate::cards::CardTemplate;
use crate::cards::make_card_template;
use crate::consts::MAX_SIZE_CARD_PILE_HAND;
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

pub static FORETHOUGHT: CardTemplate = make_card_template(
    CardName::Forethought,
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
        effect_kind: EffectKind::CardSetupSelect {
            free: true,
            bottom: true,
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
pub static FORETHOUGHT_PLUS: CardTemplate = CardTemplate {
    upgraded: true,
    effect_templates_play: {
        let mut effect_templates = FORETHOUGHT.effect_templates_play;
        effect_templates[0].target_rule = Some(TargetRule {
            candidate_pool: CandidatePool::CardPileHand,
            filters: &[],
            selection_kind: SelectionKind::InputUpTo {
                count: MAX_SIZE_CARD_PILE_HAND as u16,
            },
        }); // Any number of Cards
        effect_templates
    },
    ..FORETHOUGHT
};
