use crate::cards::CardTemplate;
use crate::cards::make_card_template;
use crate::effect::CandidatePool;
use crate::effect::DiscardSource;
use crate::effect::EffectKind;
use crate::effect::EffectTemplate;
use crate::effect::Resolve;
use crate::effect::ScaledAt;
use crate::effect::SelectionKind;
use crate::effect::TARGET_MONSTERS_ALL;
use crate::entity::CardCostKind;
use crate::entity::PlayRestriction;
use crate::types::CardColor;
use crate::types::CardKind;
use crate::types::CardName;
use crate::types::CardRarity;

pub static ALL_OUT_ATTACK: CardTemplate = make_card_template(
    CardName::AllOutAttack,
    CardKind::Attack,
    CardColor::Green,
    CardRarity::Uncommon,
    1,
    CardCostKind::Fixed,
    false,
    false,
    false,
    false,
    &[
        EffectTemplate {
            kind: EffectKind::DamagePhysical {
                amount: 10,
                instances: 1,
                lifesteal: false,
                if_poisoned: false,
                block_from_hit: false,
                scaled_at: ScaledAt::Now,
            },
            target: Some(TARGET_MONSTERS_ALL),
        },
        EffectTemplate {
            kind: EffectKind::CardDiscard {
                source: DiscardSource::Explicit, // Triggers on-discard synergies
            },
            target: Some(Resolve {
                candidate_pool: CandidatePool::CardPileHand,
                filters: &[],
                selection_kind: SelectionKind::Random { count: 1 },
            }),
        },
    ],
    &[],
    &[],
    PlayRestriction::Always,
);
// Upgraded
pub static ALL_OUT_ATTACK_PLUS: CardTemplate = CardTemplate {
    upgraded: true,
    effect_templates_play: {
        let mut effect_templates = ALL_OUT_ATTACK.effect_templates_play;
        effect_templates[0].kind = EffectKind::DamagePhysical {
            amount: 14,
            instances: 1,
            lifesteal: false,
            if_poisoned: false,
            block_from_hit: false,
            scaled_at: ScaledAt::Now,
        }; // +4 damage
        effect_templates
    },
    ..ALL_OUT_ATTACK
};
