use crate::effect::Amount;
use crate::effect::CandidateFilter;
use crate::effect::CandidatePool;
use crate::effect::EffectKind;
use crate::effect::EffectTemplate;
use crate::effect::Resolve;
use crate::effect::RewardRollTrigger;
use crate::effect::SelectionKind;
use crate::effect::TARGET_CHARACTER;
use crate::relics::RelicTemplate;
use crate::types::DeltaSign;
use crate::types::RelicName;
use crate::types::RelicTier;

// On pickup: upgrade 1 random Card, +5 max HP (healed), 50 gold, 1 random Potion, 1 Card
// See:
//    - `process_effect_relic_adopt.rs`
pub static TINY_HOUSE: RelicTemplate = RelicTemplate {
    name: RelicName::TinyHouse,
    tier: RelicTier::Boss,
    counter_init: 0,
    counter_reset: 0,
    effect_templates_combat_start: &[],
    effect_templates_turn_start: &[],
    effect_templates_turn_end: &[],
    effect_templates_combat_end: &[],
    effect_templates_pickup: &[
        EffectTemplate {
            kind: EffectKind::CardUpgrade,
            target: Some(Resolve {
                candidate_pool: CandidatePool::CardPileDeck,
                filters: &[CandidateFilter::Upgradeable],
                selection_kind: SelectionKind::Random { count: 1 },
            }),
        },
        EffectTemplate {
            kind: EffectKind::MaxHealthDelta {
                sign: DeltaSign::Gain,
                amount: Amount::Absolute(5),
            },
            target: Some(TARGET_CHARACTER),
        },
        EffectTemplate {
            kind: EffectKind::RewardRollGold {
                amount: Amount::Absolute(50),
            },
            target: None,
        },
        EffectTemplate {
            kind: EffectKind::RewardRollPotions {
                count: 1,
                trigger: RewardRollTrigger::TinyHouse,
            },
            target: None,
        },
        EffectTemplate {
            kind: EffectKind::RewardRollCards {
                bundles: 1,
                trigger: RewardRollTrigger::CombatMonster,
            },
            target: None,
        },
    ],
    effect_templates_rest: &[],
    effect_templates_counter: &[],
};
