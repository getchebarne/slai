use crate::effect::Amount;
use crate::effect::EffectKind;
use crate::game::GameState;
use crate::types::Focus;
use crate::utils::context_focus;

// Escalate the selected wish's baked HP cost by one
pub fn process_effect_knowing_skull_cost_bump(id_source: Option<usize>, state: &mut GameState) {
    assert!(
        context_focus(state) == Focus::Event,
        "KnowingSkullCostBump outside the Event context"
    );
    let id_option = id_source.expect("KnowingSkullCostBump is baked with its option as source");
    match &mut state.entities[id_option].event_option_effect_templates[0].effect_kind {
        EffectKind::HealthDelta {
            amount: Amount::Absolute(cost),
            ..
        } => *cost += 1,
        _ => unreachable!("Knowing Skull wish options lead with the baked HP cost"),
    }
}
