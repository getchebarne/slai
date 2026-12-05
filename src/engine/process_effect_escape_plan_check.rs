use crate::effect::Effect;
use crate::effect::EffectKind;
use crate::effect::Target;
use crate::game::GameState;
use crate::types::CardKind;
use crate::types::Combat;

// If last-drawn is a Skill, gain `block`; consumes id_card_last_drawn
pub fn process_effect_escape_plan_check(
    id_source: Option<usize>,
    state: &mut GameState,
    block: u16,
) {
    assert!(
        state.combat.active,
        "process_effect_escape_plan_check outside the Combat frame"
    );
    let Combat {
        id_card_last_drawn, ..
    } = &mut state.combat;
    let id_card = match id_card_last_drawn.take() {
        Some(id) => id,
        None => return,
    };
    if state.entities[id_card].card_kind != CardKind::Skill {
        return;
    }
    state.effect_queue.push_front((
        id_source, // Dex and Frail apply
        Effect {
            effect_kind: EffectKind::BlockGain { amount: block },
            target: Some(Target::Direct(state.id_character)),
        },
    ));
}
