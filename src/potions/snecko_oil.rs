use crate::effect::CandidatePool;
use crate::effect::EffectKind;
use crate::effect::EffectTemplate;
use crate::effect::SelectionKind;
use crate::effect::TargetRule;
use crate::potions::PotionTemplate;
use crate::types::CostScope;
use crate::types::PotionName;
use crate::types::PotionRarity;

pub static SNECKO_OIL: PotionTemplate = PotionTemplate {
    name: PotionName::SneckoOil,
    rarity: PotionRarity::Rare,
    combat_only: true,
    doubled: false,
    effect_templates: &[
        EffectTemplate {
            effect_kind: EffectKind::CardDraw { count: 5 },
            target_rule: None,
        },
        EffectTemplate {
            effect_kind: EffectKind::SetCostOverride {
                amount: 3,
                only_reduce: false,
                random: true,
                scope: CostScope::Combat,
            },
            target_rule: Some(TargetRule {
                candidate_pool: CandidatePool::CardPileHand,
                filters: &[],
                selection_kind: SelectionKind::All,
            }),
        },
    ],
};
// Doubled
pub static SNECKO_OIL_DOUBLED: PotionTemplate = PotionTemplate {
    doubled: true,
    effect_templates: &[
        EffectTemplate {
            effect_kind: EffectKind::CardDraw { count: 10 },
            target_rule: None,
        },
        EffectTemplate {
            effect_kind: EffectKind::SetCostOverride {
                amount: 3,
                only_reduce: false,
                random: true,
                scope: CostScope::Combat,
            },
            target_rule: Some(TargetRule {
                candidate_pool: CandidatePool::CardPileHand,
                filters: &[],
                selection_kind: SelectionKind::All,
            }),
        },
    ],
    ..SNECKO_OIL
};
