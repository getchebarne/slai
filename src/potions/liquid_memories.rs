use crate::effect::CandidatePool;
use crate::effect::EffectKind;
use crate::effect::EffectTemplate;
use crate::effect::SelectionKind;
use crate::effect::TargetRule;
use crate::potions::PotionTemplate;
use crate::types::CardPile;
use crate::types::CostScope;
use crate::types::PotionName;
use crate::types::PotionRarity;

pub static LIQUID_MEMORIES: PotionTemplate = PotionTemplate {
    name: PotionName::LiquidMemories,
    rarity: PotionRarity::Uncommon,
    combat_only: true,
    doubled: false,
    effect_templates: &[EffectTemplate {
        effect_kind: EffectKind::CardMove {
            card_pile: CardPile::Hand,
            cost_zero: Some(CostScope::Turn),
        },
        target_rule: Some(TargetRule {
            candidate_pool: CandidatePool::CardPileDiscard,
            filters: &[],
            selection_kind: SelectionKind::Input { count: 1 },
        }),
    }],
};
// Doubled
pub static LIQUID_MEMORIES_DOUBLED: PotionTemplate = PotionTemplate {
    doubled: true,
    effect_templates: &[EffectTemplate {
        effect_kind: EffectKind::CardMove {
            card_pile: CardPile::Hand,
            cost_zero: Some(CostScope::Turn),
        },
        target_rule: Some(TargetRule {
            candidate_pool: CandidatePool::CardPileDiscard,
            filters: &[],
            selection_kind: SelectionKind::Input { count: 2 },
        }),
    }],
    ..LIQUID_MEMORIES
};
