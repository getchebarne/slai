use crate::effect::Effect;
use crate::effect::EffectKind;
use crate::effect::Target;
use crate::game::GameState;
use crate::utils::flush_effects_from_buf_to_queue_front;

// Smith lands on the selected Card: it is upgraded, then the site is spent
pub fn process_effect_rest_smith(id_target: Option<usize>, state: &mut GameState) {
    let id_card = id_target.expect("RestSmith requires id_target");
    state.effect_buf.clear();
    state.effect_buf.push((
        None,
        Effect {
            effect_kind: EffectKind::CardUpgrade,
            target: Some(Target::Direct(id_card)),
        },
    ));
    state.effect_buf.push((
        None,
        Effect {
            effect_kind: EffectKind::RestSiteConsume,
            target: None,
        },
    ));
    flush_effects_from_buf_to_queue_front(state);
}
