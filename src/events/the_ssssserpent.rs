use crate::effect::Amount;
use crate::effect::EffectKind;
use crate::effect::EffectTemplate;
use crate::events::EFFECT_EVENT_CONSUME;
use crate::events::EventOptionTemplate;
use crate::events::bake_options;
use crate::events::make_event_option_template;
use crate::game::GameState;
use crate::types::CardName;
use crate::types::CardPile;
use crate::types::DeltaSign;

// Agree: -25 gold gain at A15
const fn agree(gold: u16) -> [EffectTemplate; 3] {
    [
        EffectTemplate {
            effect_kind: EffectKind::GoldDelta {
                sign: DeltaSign::Gain,
                amount: Amount::Absolute(gold),
            },
            target_rule: None,
        },
        EffectTemplate {
            effect_kind: EffectKind::CardAdd {
                card_name: CardName::Doubt,
                card_pile: CardPile::Deck,
                count: 1,
                upgraded: false,
            },
            target_rule: None,
        },
        EFFECT_EVENT_CONSUME,
    ]
}

// Agree: 175 gold for a Curse of the Bell
const OPTION_AGREE_BASE: [EffectTemplate; 3] = agree(175);

// Agree at A15+: only 150 gold
const OPTION_AGREE_A15: [EffectTemplate; 3] = agree(150);

// Disagree
const OPTION_DISAGREE: &[EffectTemplate] = &[EFFECT_EVENT_CONSUME];

static EOTS_BASE: &[EventOptionTemplate] = &[
    make_event_option_template(&OPTION_AGREE_BASE),
    make_event_option_template(OPTION_DISAGREE),
];
static EOTS_A15: &[EventOptionTemplate] = &[
    make_event_option_template(&OPTION_AGREE_A15),
    make_event_option_template(OPTION_DISAGREE),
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
