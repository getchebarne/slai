use crate::effect::CandidateFilter;
use crate::effect::CandidatePool;
use crate::effect::EffectKind;
use crate::effect::EffectTemplate;
use crate::effect::SelectionKind;
use crate::effect::TargetRule;
use crate::potions::PotionTemplate;
use crate::types::PotionName;
use crate::types::PotionRarity;

pub static BLESSING_OF_THE_FORGE: PotionTemplate = PotionTemplate {
    name: PotionName::BlessingOfTheForge,
    rarity: PotionRarity::Common,
    combat_only: true,
    doubled: false,
    effect_templates: &[EffectTemplate {
        effect_kind: EffectKind::CardUpgrade,
        target_rule: Some(TargetRule {
            candidate_pool: CandidatePool::CardPileHand,
            filters: &[CandidateFilter::Upgradeable],
            selection_kind: SelectionKind::All,
        }),
    }],
};
