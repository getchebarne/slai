use crate::effect::CandidateFilter;
use crate::effect::CandidatePool;
use crate::effect::EffectKind;
use crate::effect::EffectTemplate;
use crate::effect::SelectionKind;
use crate::effect::TargetRule;
use crate::events::EFFECT_DECK_PURGE_SELECT_1;
use crate::events::EFFECT_EVENT_CONSUME;
use crate::events::EventOptionTemplate;
use crate::events::bake_options;
use crate::events::make_event_option_template;
use crate::game::GameState;

// Simplicity: every un-upgraded Strike and Defend upgrades
const OPTION_SIMPLICITY: &[EffectTemplate] = &[
    EffectTemplate {
        effect_kind: EffectKind::CardUpgrade,
        target_rule: Some(TargetRule {
            candidate_pool: CandidatePool::CardPileDeck,
            filters: &[CandidateFilter::Starter, CandidateFilter::Upgradeable],
            selection_kind: SelectionKind::All,
        }),
    },
    EFFECT_EVENT_CONSUME,
];

// Elegance: purge a Card; consume first, so the selection lands over the spent event
const OPTION_ELEGANCE: &[EffectTemplate] = &[EFFECT_EVENT_CONSUME, EFFECT_DECK_PURGE_SELECT_1];

pub static EOTS_BASE: &[EventOptionTemplate] = &[
    make_event_option_template(OPTION_ELEGANCE),
    make_event_option_template(OPTION_SIMPLICITY),
];

// Elegance stays open with nothing to purge; its empty selection resolves to nothing
pub fn option_available(_state: &GameState, _idx: usize) -> bool {
    true
}

pub fn catalog(_ascension: u8) -> &'static [EventOptionTemplate] {
    EOTS_BASE
}

pub fn spawn(state: &mut GameState) -> Vec<usize> {
    bake_options(state, catalog(state.ascension))
}
