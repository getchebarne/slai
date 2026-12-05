use rand::Rng;

use crate::effect::Effect;
use crate::effect::EffectKind;
use crate::effect::RelicExclusion;
use crate::game::GameState;
use crate::utils::flush_effects_from_buf_to_queue_front;

pub fn process_effect_scrap_ooze_reach(state: &mut GameState, chance: u8, advance_on_miss: bool) {
    state.effect_buf.clear();

    // Success is (chance+1)-in-100; the 105 rung cannot fail
    let roll = state.rng.random_range(0..100) as u8;
    if roll as u16 + chance as u16 >= 99 {
        state.effect_buf.push((
            None,
            Effect {
                effect_kind: EffectKind::RelicGrantRandom {
                    tier: None,
                    exclusion: RelicExclusion::Screenless,
                },
                target: None,
            },
        ));
        state.effect_buf.push((
            None,
            Effect {
                effect_kind: EffectKind::EventConsume,
                target: None,
            },
        ));
    } else if advance_on_miss {
        state.effect_buf.push((
            None,
            Effect {
                effect_kind: EffectKind::EventAdvanceStage { delta: 1 },
                target: None,
            },
        ));
    }
    flush_effects_from_buf_to_queue_front(state);
}
