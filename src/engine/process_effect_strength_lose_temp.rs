use crate::effect::Effect;
use crate::effect::EffectKind;
use crate::effect::Target;
use crate::game::GameState;
use crate::modifier::ModifierKind;
use crate::modifier::has_modifier;

pub fn process_effect_strength_lose_temp(
    id_source: Option<usize>,
    id_target: Option<usize>,
    state: &mut GameState,
    stacks: i16,
) {
    let id_target = id_target.expect("StrengthLoseTemp requires id_target");

    // A corpse or a half-dead Monster takes no debuff
    let target = &state.entities[id_target];
    if target.dead || target.monster_half_dead {
        return;
    }
    let modifiers = &target.modifiers;

    // Executes in reverse, both applied by the effect's source:
    //     1. ModifierDelta Strength
    //     2. ModifierDelta Shackled (if no Artifact)
    if !has_modifier(modifiers, ModifierKind::Artifact) {
        state.effect_queue.push_front((
            id_source,
            Effect {
                effect_kind: EffectKind::ModifierDelta {
                    modifier_kind: ModifierKind::Shackled,
                    stacks,
                },
                target: Some(Target::Direct(id_target)),
            },
        ));
    }
    state.effect_queue.push_front((
        id_source,
        Effect {
            effect_kind: EffectKind::ModifierDelta {
                modifier_kind: ModifierKind::Strength,
                stacks: -stacks,
            },
            target: Some(Target::Direct(id_target)),
        },
    ));
}
