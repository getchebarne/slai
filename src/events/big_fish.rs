use crate::effect::Amount;
use crate::effect::EffectKind;
use crate::effect::EffectTemplate;
use crate::effect::ReadAt;
use crate::effect::RelicExclusion;
use crate::effect::Rounding;
use crate::effect::TARGET_CHARACTER;
use crate::events::EFFECT_EVENT_CONSUME;
use crate::events::EventOptionTemplate;
use crate::events::bake_options;
use crate::events::make_event_option_template;
use crate::game::GameState;
use crate::types::CardName;
use crate::types::CardPile;
use crate::types::DeltaSign;

// Banana
const OPTION_BANANA: &[EffectTemplate] = &[
    EffectTemplate {
        effect_kind: EffectKind::HealthDelta {
            sign: DeltaSign::Gain,
            amount: Amount::Relative {
                numerator: 1,
                denominator: 3,
                rounding: Rounding::Truncate,
                read_at: ReadAt::EventOpen,
            },
        },
        target_rule: Some(TARGET_CHARACTER),
    },
    EFFECT_EVENT_CONSUME,
];

// Donut
const OPTION_DONUT: &[EffectTemplate] = &[
    EffectTemplate {
        effect_kind: EffectKind::MaxHealthDelta {
            sign: DeltaSign::Gain,
            amount: Amount::Absolute(5),
        },
        target_rule: Some(TARGET_CHARACTER),
    },
    EFFECT_EVENT_CONSUME,
];

// Box
const OPTION_BOX: &[EffectTemplate] = &[
    EffectTemplate {
        effect_kind: EffectKind::CardAdd {
            card_name: CardName::Regret,
            card_pile: CardPile::Deck,
            count: 1,
            upgraded: false,
        },
        target_rule: None,
    },
    EffectTemplate {
        effect_kind: EffectKind::RelicGrantRandom {
            tier: None,
            exclusion: RelicExclusion::Screenless,
        },
        target_rule: None,
    },
    EFFECT_EVENT_CONSUME,
];

pub static EOTS_BASE: &[EventOptionTemplate] = &[
    make_event_option_template(OPTION_BANANA),
    make_event_option_template(OPTION_DONUT),
    make_event_option_template(OPTION_BOX),
];

pub fn catalog(_ascension: u8) -> &'static [EventOptionTemplate] {
    EOTS_BASE
}

pub fn spawn(state: &mut GameState) -> Vec<usize> {
    bake_options(state, catalog(state.ascension))
}

pub fn option_available(_state: &GameState, _idx: usize) -> bool {
    true
}
