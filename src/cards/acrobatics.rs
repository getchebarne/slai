use crate::cards::CardTemplate;
use crate::cards::make_card_template;
use crate::effect::CandidatePool;
use crate::effect::DiscardSource;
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

pub static ACROBATICS: CardTemplate = make_card_template(
    CardName::Acrobatics,
    CardKind::Skill,
    CardColor::Green,
    CardRarity::Common,
    1,
    CardCostKind::Fixed,
    false,
    false,
    false,
    false,
    &[
        EffectTemplate {
            effect_kind: EffectKind::CardDraw { count: 3 },
            target_rule: None,
        },
        EffectTemplate {
            effect_kind: EffectKind::CardDiscard {
                source: DiscardSource::Explicit, // Triggers on-discard synergies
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
pub static ACROBATICS_PLUS: CardTemplate = CardTemplate {
    upgraded: true,
    effect_templates_play: {
        let mut effect_templates = ACROBATICS.effect_templates_play;
        effect_templates[0].effect_kind = EffectKind::CardDraw { count: 4 }; // +1 draw
        effect_templates
    },
    ..ACROBATICS
};
