use crate::effect::EffectTemplate;
use crate::events::EFFECT_DECK_PURGE_SELECT_1;
use crate::events::EFFECT_DECK_TRANSFORM_SELECT_1;
use crate::events::EFFECT_DECK_UPGRADE_SELECT_1;
use crate::events::EFFECT_EVENT_CONSUME;
use crate::events::EOT_LEAVE;
use crate::events::EventOptionTemplate;
use crate::events::bake_options;
use crate::events::deck_has_purgeable;
use crate::events::deck_has_upgradable;
use crate::events::make_event_option_template;
use crate::game::GameState;

// Forget; each option consumes first, so its selection lands over the spent event
const OPTION_FORGET: &[EffectTemplate] = &[EFFECT_EVENT_CONSUME, EFFECT_DECK_PURGE_SELECT_1];

// Change
const OPTION_CHANGE: &[EffectTemplate] = &[EFFECT_EVENT_CONSUME, EFFECT_DECK_TRANSFORM_SELECT_1];

// Grow
const OPTION_GROW: &[EffectTemplate] = &[EFFECT_EVENT_CONSUME, EFFECT_DECK_UPGRADE_SELECT_1];

// The last row is Grow's stand-in when nothing is purgeable
pub static EOTS_BASE: &[EventOptionTemplate] = &[
    make_event_option_template(OPTION_FORGET),
    make_event_option_template(OPTION_CHANGE),
    make_event_option_template(OPTION_GROW),
    EOT_LEAVE,
];

// Forget and Change stay open with nothing to purge; their empty selections resolve to nothing
pub fn option_available(state: &GameState, idx: usize) -> bool {
    match idx {
        0 | 1 => true,
        2 => deck_has_upgradable(state),
        _ => unreachable!("Living wall option out of range: {idx}"),
    }
}

pub fn catalog(_ascension: u8) -> &'static [EventOptionTemplate] {
    EOTS_BASE
}

// With nothing purgeable, Grow upgrades nothing and just ends the event
pub fn spawn(state: &mut GameState) -> Vec<usize> {
    let eots = catalog(state.ascension);
    let grow = if deck_has_purgeable(state) {
        eots[2]
    } else {
        EOT_LEAVE
    };
    let options = [eots[0], eots[1], grow];
    bake_options(state, &options)
}
