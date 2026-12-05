use crate::effect::Amount;
use crate::effect::EffectKind;
use crate::effect::EffectTemplate;
use crate::effect::TARGET_CHARACTER;
use crate::events::EFFECT_DECK_PURGE_SELECT_1;
use crate::events::EFFECT_EVENT_CONSUME;
use crate::events::EOT_LEAVE;
use crate::events::EventOptionTemplate;
use crate::events::bake_options;
use crate::events::deck_has_damage_card;
use crate::events::make_event_option_template;
use crate::game::GameState;
use crate::types::DeltaSign;

// Pray; consume after the HP cost, so the selection lands over the spent event
const OPTION_PRAY: &[EffectTemplate] = &[
    EffectTemplate {
        effect_kind: EffectKind::HealthDelta {
            sign: DeltaSign::Loss,
            amount: Amount::Absolute(7),
        },
        target_rule: Some(TARGET_CHARACTER),
    },
    EFFECT_EVENT_CONSUME,
    EFFECT_DECK_PURGE_SELECT_1,
];

// Attack
const OPTION_ATTACK: &[EffectTemplate] = &[
    EffectTemplate {
        effect_kind: EffectKind::GoldDelta {
            sign: DeltaSign::Gain,
            amount: Amount::Range { min: 50, max: 80 },
        },
        target_rule: None,
    },
    EFFECT_EVENT_CONSUME,
];

// Leave
pub static EOTS_BASE: &[EventOptionTemplate] = &[
    make_event_option_template(OPTION_PRAY),
    make_event_option_template(OPTION_ATTACK),
    EOT_LEAVE,
];

pub fn option_available(state: &GameState, idx: usize) -> bool {
    match idx {
        0 => true,
        1 => deck_has_damage_card(state, 10),
        2 => true,
        _ => unreachable!("Wing statue option out of range: {idx}"),
    }
}

pub fn catalog(_ascension: u8) -> &'static [EventOptionTemplate] {
    EOTS_BASE
}

pub fn spawn(state: &mut GameState) -> Vec<usize> {
    bake_options(state, catalog(state.ascension))
}
