use rand::Rng;

use crate::effect::Amount;
use crate::effect::Effect;
use crate::effect::EffectKind;
use crate::effect::RelicExclusion;
use crate::game::GameState;
use crate::monsters::encounters::spawn_encounter_monsters;
use crate::types::DeltaSign;
use crate::types::EventName;
use crate::types::Focus;
use crate::utils::context_focus;

// Dead Adventurer search: escalating chance an elite returns
pub fn process_effect_adventurer_search(state: &mut GameState) {
    assert!(
        context_focus(state) == Focus::Event,
        "AdventurerSearch outside the Event context"
    );
    assert!(
        matches!(state.event.name, EventName::DeadAdventurer),
        "AdventurerSearch outside a Dead Adventurer event"
    );

    // Calculate chance
    let base: u16 = if state.ascension < 15 { 25 } else { 35 };
    let chance = base + 25 * state.event.stage as u16;

    // The elite returns, and its fight counts as an elite fight
    if (state.rng.random_range(0..100) as u16) < chance {
        spawn_encounter_monsters(state, state.event.adventurer_elite, true);
        return;
    }

    // Draw uniformly among the not-yet-found rewards; the countdown walks them
    // in fixed Gold, Nothing, Relic order and lands on the drawn one
    let num_unfound = !state.event.found_gold as usize
        + !state.event.found_nothing as usize
        + !state.event.found_relic as usize;
    let mut idx = state.rng.random_range(0..num_unfound) as i8;
    if !state.event.found_gold {
        if idx == 0 {
            state.event.found_gold = true;
            state.effect_queue.push_front((
                None,
                Effect {
                    effect_kind: EffectKind::GoldDelta {
                        sign: DeltaSign::Gain,
                        amount: Amount::Absolute(30),
                    },
                    target: None,
                },
            ));
        }
        idx -= 1;
    }
    if !state.event.found_nothing {
        if idx == 0 {
            state.event.found_nothing = true;
        }
        idx -= 1;
    }
    if !state.event.found_relic && idx == 0 {
        state.event.found_relic = true;
        state.effect_queue.push_front((
            None,
            Effect {
                effect_kind: EffectKind::RelicGrantRandom {
                    tier: None,
                    exclusion: RelicExclusion::Screenless,
                },
                target: None,
            },
        ));
    }

    // Advance the search count (drives the chance)
    state.event.stage += 1;

    // All rewards found: the event is over
    if state.event.found_gold && state.event.found_nothing && state.event.found_relic {
        state.effect_queue.push_back((
            None,
            Effect {
                effect_kind: EffectKind::EventConsume,
                target: None,
            },
        ));
    }
}
