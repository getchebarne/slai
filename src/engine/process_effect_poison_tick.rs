use crate::effect::Amount;
use crate::effect::Effect;
use crate::effect::EffectKind;
use crate::effect::Target;
use crate::game::GameState;
use crate::modifier::ModifierKind;
use crate::types::DeltaSign;

// HP loss = the stacks held when the tick was queued; then Poison -= 1 (removed at 0)
pub fn process_effect_poison_tick(id_target: Option<usize>, state: &mut GameState, amount: u16) {
    let id_target = id_target.expect("PoisonTick requires id_target");

    // Executes in reverse:
    //     1. HealthDelta (a kill still holds every stack for The Specimen)
    //     2. ModifierDelta Poison -1
    state.effect_queue.push_front((
        None,
        Effect {
            effect_kind: EffectKind::ModifierDelta {
                modifier_kind: ModifierKind::Poison,
                stacks: -1,
            },
            target: Some(Target::Direct(id_target)),
        },
    ));
    state.effect_queue.push_front((
        None,
        Effect {
            effect_kind: EffectKind::HealthDelta {
                sign: DeltaSign::Loss,
                amount: Amount::Absolute(amount),
            },
            target: Some(Target::Direct(id_target)),
        },
    ));
}
