use crate::effect::CardPlay;
use crate::effect::Effect;
use crate::effect::EffectKind;
use crate::effect::PlaySource;
use crate::effect::Target;
use crate::game::GameState;
use crate::types::Combat;
use crate::utils::get_card_effective_cost;

pub fn process_effect_card_play_from_card_pile_draw_top(
    id_target: Option<usize>,
    state: &mut GameState,
) {
    assert!(
        state.combat.active,
        "process_effect_card_play_from_card_pile_draw_top outside the Combat frame"
    );
    let Combat {
        id_card_pile_draw,
        id_card_pile_discard,
        energy,
        ..
    } = &mut state.combat;

    // Check if the draw pile is empty
    if id_card_pile_draw.is_empty() {
        if id_card_pile_discard.is_empty() {
            return;
        }

        // Executes in reverse:
        //     1. ShuffleRelicHooks
        //     2. ShuffleCardPileDiscardIntoCardPileDraw
        //     3. CardPlayFromCardPileDrawTop (re-queued)
        state.effect_queue.push_front((
            None,
            Effect {
                effect_kind: EffectKind::CardPlayFromCardPileDrawTop,
                target: id_target.map(Target::Direct),
            },
        ));
        state.effect_queue.push_front((
            None,
            Effect {
                effect_kind: EffectKind::ShuffleCardPileDiscardIntoCardPileDraw,
                target: None,
            },
        ));
        state.effect_queue.push_front((
            None,
            Effect {
                effect_kind: EffectKind::ShuffleRelicHooks,
                target: None,
            },
        ));
        return;
    }

    // The top Card leaves the draw pile now with X, its cost and the draw pile's size fixed; it waits behind the plays already queued and is gated when it starts
    let id_card = id_card_pile_draw.pop().unwrap();
    state.card_play_queue.push_back(CardPlay {
        id_card,
        id_target,
        play_source: PlaySource::DrawTop,
        energy: energy.energy_current,
        cost_effective: get_card_effective_cost(&state.entities[id_card], energy.energy_current),
        draw_pile_size: id_card_pile_draw.len() as u16,
    });
}
