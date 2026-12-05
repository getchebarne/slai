use crate::effect::EffectKind;
use crate::effect::EffectTemplate;
use crate::effect::RewardRollTrigger;
use crate::events::EFFECT_EVENT_CLOSE;
use crate::events::EventOptionTemplate;
use crate::events::bake_options;
use crate::events::make_event_option_template;
use crate::game::GameState;

// Search: the rolled Potions land on the Reward context, where the belt is
// interactive (discard-to-swap)
const fn search(count: u8) -> [EffectTemplate; 2] {
    [
        // Close first: leaving the staged Reward leaves the Room
        EFFECT_EVENT_CLOSE,
        EffectTemplate {
            effect_kind: EffectKind::RewardRollPotions {
                count,
                trigger: RewardRollTrigger::Lab,
            },
            target_rule: None,
        },
    ]
}

// Search: 3 random Potions
const OPTION_SEARCH_BASE: [EffectTemplate; 2] = search(3);

// Search at A15+: only 2
const OPTION_SEARCH_A15: [EffectTemplate; 2] = search(2);

// Search is the only option: The Lab can't be declined
static EOTS_BASE: &[EventOptionTemplate] = &[make_event_option_template(&OPTION_SEARCH_BASE)];
static EOTS_A15: &[EventOptionTemplate] = &[make_event_option_template(&OPTION_SEARCH_A15)];

pub fn catalog(ascension: u8) -> &'static [EventOptionTemplate] {
    if ascension < 15 { EOTS_BASE } else { EOTS_A15 }
}

pub fn spawn(state: &mut GameState) -> Vec<usize> {
    bake_options(state, catalog(state.ascension))
}

pub fn option_available(_state: &GameState, _idx: usize) -> bool {
    true
}
