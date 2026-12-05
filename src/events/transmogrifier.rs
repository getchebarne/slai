use crate::effect::EffectTemplate;
use crate::events::EFFECT_DECK_TRANSFORM_SELECT_1;
use crate::events::EFFECT_EVENT_CONSUME;
use crate::events::EOT_LEAVE;
use crate::events::EventOptionTemplate;
use crate::events::bake_options;
use crate::events::make_event_option_template;
use crate::game::GameState;

// Pray; consume first, so the selection lands over the spent event
const OPTION_PRAY: &[EffectTemplate] = &[EFFECT_EVENT_CONSUME, EFFECT_DECK_TRANSFORM_SELECT_1];

// Leave
pub static EOTS_BASE: &[EventOptionTemplate] =
    &[make_event_option_template(OPTION_PRAY), EOT_LEAVE];

// Pray stays open with nothing to transform; its empty selection resolves to nothing
pub fn option_available(_state: &GameState, idx: usize) -> bool {
    match idx {
        0 | 1 => true,
        _ => unreachable!("Transmogrifier option out of range: {idx}"),
    }
}

pub fn catalog(_ascension: u8) -> &'static [EventOptionTemplate] {
    EOTS_BASE
}

pub fn spawn(state: &mut GameState) -> Vec<usize> {
    bake_options(state, catalog(state.ascension))
}
