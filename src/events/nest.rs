use crate::effect::Amount;
use crate::effect::EffectKind;
use crate::effect::EffectTemplate;
use crate::effect::TARGET_CHARACTER;
use crate::events::EFFECT_EVENT_CONSUME;
use crate::events::EventOptionTemplate;
use crate::events::bake_options;
use crate::events::make_event_option_template;
use crate::game::GameState;
use crate::types::CardName;
use crate::types::CardPile;
use crate::types::DeltaSign;

const fn take_gold(gold: u16) -> [EffectTemplate; 2] {
    [
        EffectTemplate {
            effect_kind: EffectKind::GoldDelta {
                sign: DeltaSign::Gain,
                amount: Amount::Absolute(gold),
            },
            target_rule: None,
        },
        EFFECT_EVENT_CONSUME,
    ]
}

// Damage lands before the dagger
const OPTION_DAGGER: [EffectTemplate; 3] = [
    EffectTemplate {
        effect_kind: EffectKind::HealthDelta {
            sign: DeltaSign::Loss,
            amount: Amount::Absolute(6),
        },
        target_rule: Some(TARGET_CHARACTER),
    },
    EffectTemplate {
        effect_kind: EffectKind::CardAdd {
            card_name: CardName::RitualDagger,
            card_pile: CardPile::Deck,
            count: 1,
            upgraded: false,
        },
        target_rule: None,
    },
    EFFECT_EVENT_CONSUME,
];

// Take the gold: 99
const OPTION_GOLD_BASE: [EffectTemplate; 2] = take_gold(99);

// Take the gold at A15+: only 50
const OPTION_GOLD_A15: [EffectTemplate; 2] = take_gold(50);

static EOTS_BASE: &[EventOptionTemplate] = &[
    make_event_option_template(&OPTION_GOLD_BASE),
    make_event_option_template(&OPTION_DAGGER),
];
static EOTS_A15: &[EventOptionTemplate] = &[
    make_event_option_template(&OPTION_GOLD_A15),
    make_event_option_template(&OPTION_DAGGER),
];

pub fn catalog(ascension: u8) -> &'static [EventOptionTemplate] {
    if ascension < 15 { EOTS_BASE } else { EOTS_A15 }
}

pub fn spawn(state: &mut GameState) -> Vec<usize> {
    bake_options(state, catalog(state.ascension))
}

pub fn option_available(_state: &GameState, _idx: usize) -> bool {
    true
}
