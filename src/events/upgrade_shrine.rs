use crate::effect::EffectTemplate;
use crate::events::EFFECT_DECK_UPGRADE_SELECT_1;
use crate::events::EFFECT_EVENT_CONSUME;
use crate::events::EOT_LEAVE;
use crate::events::EventOptionTemplate;
use crate::events::bake_options;
use crate::events::deck_has_upgradable;
use crate::events::make_event_option_template;
use crate::game::GameState;

// Pray; consume first, so the selection lands over the spent event
const OPTION_PRAY: &[EffectTemplate] = &[EFFECT_EVENT_CONSUME, EFFECT_DECK_UPGRADE_SELECT_1];

// Leave
pub static EOTS_BASE: &[EventOptionTemplate] =
    &[make_event_option_template(OPTION_PRAY), EOT_LEAVE];

pub fn option_available(state: &GameState, idx: usize) -> bool {
    match idx {
        0 => deck_has_upgradable(state),
        1 => true,
        _ => unreachable!("Upgrade shrine option out of range: {idx}"),
    }
}

pub fn catalog(_ascension: u8) -> &'static [EventOptionTemplate] {
    EOTS_BASE
}

pub fn spawn(state: &mut GameState) -> Vec<usize> {
    bake_options(state, catalog(state.ascension))
}
