use crate::effect::Effect;
use crate::effect::EffectKind;
use crate::effect::Target;
use crate::game::GameState;
use crate::modifier::ModifierKind;
use crate::monsters::the_guardian;

// The Guardian switches to Defensive Mode: Defensive Frame is its next move at once; Mode Shift goes and the 20 block lands behind everything queued
pub fn process_effect_defensive_mode(id_target: Option<usize>, state: &mut GameState) {
    let id_target = id_target.expect("DefensiveMode requires id_target");
    state.effect_queue.push_front((
        None,
        Effect {
            effect_kind: EffectKind::MoveUpdate {
                move_override: Some(the_guardian::IDX_MOVE_DEFENSIVE_MODE),
            },
            target: Some(Target::Direct(id_target)),
        },
    ));
    state.effect_queue.push_back((
        None,
        Effect {
            effect_kind: EffectKind::ModifierRemove {
                modifier_kind: ModifierKind::ModeShift,
            },
            target: Some(Target::Direct(id_target)),
        },
    ));
    state.effect_queue.push_back((
        Some(id_target),
        Effect {
            effect_kind: EffectKind::BlockGain {
                amount: the_guardian::DEFENSIVE_MODE_BLOCK,
            },
            target: Some(Target::Direct(id_target)),
        },
    ));
}
