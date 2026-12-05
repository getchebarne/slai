use crate::cards::CardTemplate;
use crate::cards::make_card_template;
use crate::effect::CandidatePool;
use crate::effect::DiscardSource;
use crate::effect::EffectKind;
use crate::effect::EffectTemplate;
use crate::effect::ScaledAt;
use crate::effect::SelectionKind;
use crate::effect::TARGET_MONSTER_SELECTED;
use crate::effect::TargetRule;
use crate::entity::CardCostKind;
use crate::entity::PlayRestriction;
use crate::types::CardColor;
use crate::types::CardKind;
use crate::types::CardName;
use crate::types::CardRarity;

pub static DAGGER_THROW: CardTemplate = make_card_template(
    CardName::DaggerThrow,
    CardKind::Attack,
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
            effect_kind: EffectKind::DamagePhysical {
                amount: 9,
                instances: 1,
                lifesteal: false,
                if_poisoned: false,
                block_from_hit: false,
                scaled_at: ScaledAt::Now,
            },
            target_rule: Some(TARGET_MONSTER_SELECTED),
        },
        EffectTemplate {
            effect_kind: EffectKind::CardDraw { count: 1 },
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
pub static DAGGER_THROW_PLUS: CardTemplate = CardTemplate {
    upgraded: true,
    effect_templates_play: {
        let mut effect_templates = DAGGER_THROW.effect_templates_play;
        effect_templates[0].effect_kind = EffectKind::DamagePhysical {
            amount: 12,
            instances: 1,
            lifesteal: false,
            if_poisoned: false,
            block_from_hit: false,
            scaled_at: ScaledAt::Now,
        }; // +3 damage
        effect_templates
    },
    ..DAGGER_THROW
};
