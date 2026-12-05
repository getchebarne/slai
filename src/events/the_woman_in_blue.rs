use crate::effect::Amount;
use crate::effect::EffectKind;
use crate::effect::EffectTemplate;
use crate::effect::ReadAt;
use crate::effect::RewardRollTrigger;
use crate::effect::Rounding;
use crate::effect::TARGET_CHARACTER;
use crate::events::EFFECT_EVENT_CONSUME;
use crate::events::EventOptionTemplate;
use crate::events::bake_options;
use crate::events::make_event_option_template;
use crate::game::GameState;
use crate::types::DeltaSign;

const fn buy(cost: u16, count: u8) -> [EffectTemplate; 3] {
    [
        EffectTemplate {
            effect_kind: EffectKind::GoldDelta {
                sign: DeltaSign::Loss,
                amount: Amount::Absolute(cost),
            },
            target_rule: None,
        },
        // Consume first: the staged Reward overlays this frame until RoomExit
        EFFECT_EVENT_CONSUME,
        EffectTemplate {
            effect_kind: EffectKind::RewardRollPotions {
                count,
                trigger: RewardRollTrigger::WomanInBlue,
            },
            target_rule: None,
        },
    ]
}

// Buy one Potion: 20 gold
const OPTION_BUY_1: [EffectTemplate; 3] = buy(20, 1);

// Buy two Potions: 30 gold
const OPTION_BUY_2: [EffectTemplate; 3] = buy(30, 2);

// Buy three Potions: 40 gold
const OPTION_BUY_3: [EffectTemplate; 3] = buy(40, 3);

// Leave: free below A15; costs ceil(5% max HP) at A15+
const OPTION_LEAVE_BASE: &[EffectTemplate] = &[EFFECT_EVENT_CONSUME];

// Leave at A15+: costs 5% of the max HP when chosen, not at the open
const OPTION_LEAVE_A15: &[EffectTemplate] = &[
    EffectTemplate {
        effect_kind: EffectKind::HealthDelta {
            sign: DeltaSign::Loss,
            amount: Amount::Relative {
                numerator: 1,
                denominator: 20,
                rounding: Rounding::Ceil,
                read_at: ReadAt::Now,
            },
        },
        target_rule: Some(TARGET_CHARACTER),
    },
    EFFECT_EVENT_CONSUME,
];

// The event only spawns with >= 50 gold, which covers every price
static EOTS_BASE: &[EventOptionTemplate] = &[
    make_event_option_template(&OPTION_BUY_1),
    make_event_option_template(&OPTION_BUY_2),
    make_event_option_template(&OPTION_BUY_3),
    make_event_option_template(OPTION_LEAVE_BASE),
];
static EOTS_A15: &[EventOptionTemplate] = &[
    make_event_option_template(&OPTION_BUY_1),
    make_event_option_template(&OPTION_BUY_2),
    make_event_option_template(&OPTION_BUY_3),
    make_event_option_template(OPTION_LEAVE_A15),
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
