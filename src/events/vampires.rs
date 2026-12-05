use crate::effect::Amount;
use crate::effect::CandidateFilter;
use crate::effect::CandidatePool;
use crate::effect::EffectKind;
use crate::effect::EffectTemplate;
use crate::effect::ReadAt;
use crate::effect::Rounding;
use crate::effect::SelectionKind;
use crate::effect::TARGET_CHARACTER;
use crate::effect::TargetRule;
use crate::events::EFFECT_EVENT_CONSUME;
use crate::events::EOT_LEAVE;
use crate::events::EventOptionTemplate;
use crate::events::bake_options;
use crate::events::make_event_option_template;
use crate::game::GameState;
use crate::types::CardName;
use crate::types::CardPile;
use crate::types::DeltaSign;
use crate::types::RelicName;
use crate::utils::has_relic;

// Every Strike leaves the deck, five Bites enter it
const EFFECT_PURGE_STRIKES: EffectTemplate = EffectTemplate {
    effect_kind: EffectKind::CardPurge,
    target_rule: Some(TargetRule {
        candidate_pool: CandidatePool::CardPileDeck,
        filters: &[CandidateFilter::Starter, CandidateFilter::CardKindAttack],
        selection_kind: SelectionKind::All,
    }),
};

const EFFECT_GAIN_BITES: EffectTemplate = EffectTemplate {
    effect_kind: EffectKind::CardAdd {
        card_name: CardName::Bite,
        card_pile: CardPile::Deck,
        count: 5,
        upgraded: false,
    },
    target_rule: None,
};

// Accept: 30% max HP for five Bites
const OPTION_ACCEPT: &[EffectTemplate] = &[
    EffectTemplate {
        effect_kind: EffectKind::MaxHealthDelta {
            sign: DeltaSign::Loss,
            amount: Amount::Relative {
                numerator: 3,
                denominator: 10,
                rounding: Rounding::Ceil,
                read_at: ReadAt::EventOpen,
            },
        },
        target_rule: Some(TARGET_CHARACTER),
    },
    EFFECT_PURGE_STRIKES,
    EFFECT_GAIN_BITES,
    EFFECT_EVENT_CONSUME,
];

// Accept with Blood Vial: it is consumed instead
const OPTION_VIAL: [EffectTemplate; 4] = [
    EffectTemplate {
        effect_kind: EffectKind::RelicLose,
        target_rule: Some(TargetRule {
            candidate_pool: CandidatePool::RelicEventRoll,
            filters: &[],
            selection_kind: SelectionKind::Single,
        }),
    },
    EFFECT_PURGE_STRIKES,
    EFFECT_GAIN_BITES,
    EFFECT_EVENT_CONSUME,
];

pub static EOTS_BASE: &[EventOptionTemplate] = &[
    make_event_option_template(OPTION_ACCEPT),
    make_event_option_template(&OPTION_VIAL),
    EOT_LEAVE,
];

pub fn option_available(state: &GameState, idx: usize) -> bool {
    match idx {
        1 => has_relic(&state.id_relics, RelicName::BloodVial),
        _ => true,
    }
}

// The Vial option consumes the staked Relic; availability gates it on ownership
pub fn spawn(state: &mut GameState) -> Vec<usize> {
    if let Some(id) = state.id_relics[RelicName::BloodVial as usize] {
        state.event.id_relic_event_roll.push(id);
    }
    bake_options(state, catalog(state.ascension))
}

pub fn catalog(_ascension: u8) -> &'static [EventOptionTemplate] {
    EOTS_BASE
}
