use crate::effect::Effect;
use crate::effect::EffectKind;
use crate::effect::ScaledAt;
use crate::effect::Target;
use crate::game::GameState;
use crate::types::Combat;

// Subtract 1 because card_play increments the counter before this effect fires
pub fn process_effect_damage_finisher(
    id_source: Option<usize>,
    id_target: Option<usize>,
    state: &mut GameState,
    damage: u16,
) {
    assert!(
        state.combat.active,
        "process_effect_damage_finisher outside the Combat frame"
    );
    let Combat {
        this_turn_attacks, ..
    } = &mut state.combat;
    let id_target = id_target.expect("DamageFinisher requires id_target");
    let num_attacks = this_turn_attacks.saturating_sub(1);
    if num_attacks > 0 {
        state.effect_queue.push_front((
            id_source,
            Effect {
                effect_kind: EffectKind::DamagePhysical {
                    amount: damage,
                    instances: num_attacks,
                    lifesteal: false,
                    if_poisoned: false,
                    block_from_hit: false,
                    scaled_at: ScaledAt::Now,
                },
                target: Some(Target::Direct(id_target)),
            },
        ));
    }
}
