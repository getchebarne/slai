use crate::effect::Amount;
use crate::effect::Effect;
use crate::effect::EffectKind;
use crate::game::GameState;
use crate::modifier::ModifierKind;
use crate::modifier::has_modifier;
use crate::types::DeltaSign;

pub fn process_effect_hand_of_greed_proc(
    id_target: Option<usize>,
    state: &mut GameState,
    gold: u16,
) {
    let id_target = id_target.expect("HandOfGreedProc requires id_target");

    // Queued right after the Card's damage: the kill has fully resolved by the time this runs
    let target = &state.entities[id_target];
    if target.dead && !has_modifier(&target.modifiers, ModifierKind::Minion) {
        state.effect_queue.push_front((
            None,
            Effect {
                effect_kind: EffectKind::GoldDelta {
                    sign: DeltaSign::Gain,
                    amount: Amount::Absolute(gold),
                },
                target: None,
            },
        ));
    }
}
