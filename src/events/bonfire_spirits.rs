use crate::effect::CandidateFilter;
use crate::effect::CandidatePool;
use crate::effect::EffectKind;
use crate::effect::EffectTemplate;
use crate::effect::SelectionKind;
use crate::effect::TargetRule;
use crate::events::EFFECT_EVENT_CONSUME;
use crate::events::EventOptionTemplate;
use crate::events::bake_options;
use crate::events::make_event_option_template;
use crate::game::GameState;

// Offer: select a Card to purge. An empty purgeable pool auto-resolves to nothing
const OPTION_OFFER: &[EffectTemplate] = &[
    EffectTemplate {
        effect_kind: EffectKind::BonfireOffer,
        target_rule: Some(TargetRule {
            candidate_pool: CandidatePool::CardPileDeck,
            filters: &[CandidateFilter::NotBottled, CandidateFilter::NotBoundCurse],
            selection_kind: SelectionKind::Input { count: 1 },
        }),
    },
    EFFECT_EVENT_CONSUME,
];

pub static EOTS_BASE: &[EventOptionTemplate] = &[make_event_option_template(OPTION_OFFER)];

pub fn catalog(_ascension: u8) -> &'static [EventOptionTemplate] {
    EOTS_BASE
}

pub fn spawn(state: &mut GameState) -> Vec<usize> {
    bake_options(state, catalog(state.ascension))
}

pub fn option_available(_state: &GameState, _idx: usize) -> bool {
    true
}
