use crate::effect::Amount;
use crate::effect::Effect;
use crate::effect::EffectKind;
use crate::effect::Target;
use crate::game::GameState;
use crate::modifier::ModifierKind;
use crate::modifier::has_modifier;
use crate::modifier::modifier_stacks;
use crate::monsters::snake_plant;
use crate::types::DeltaSign;

// A Monster unwinds its per-turn kit at its turn end
pub fn process_effect_turn_end_monster(id_target: Option<usize>, state: &mut GameState) {
    let id_monster = id_target.expect("TurnEndMonster requires id_target");

    // Corpses don't unwind Shackled or gain Metallicize block
    if state.entities[id_monster].dead {
        return;
    }
    let modifiers = &state.entities[id_monster].modifiers;

    if has_modifier(modifiers, ModifierKind::Shackled) {
        let stacks = modifier_stacks(modifiers, ModifierKind::Shackled);
        // Executes in reverse:
        //     1. ModifierDelta Strength
        //     2. ModifierRemove Shackled
        state.effect_queue.push_front((
            None,
            Effect {
                effect_kind: EffectKind::ModifierRemove {
                    modifier_kind: ModifierKind::Shackled,
                },
                target: Some(Target::Direct(id_monster)),
            },
        ));
        state.effect_queue.push_front((
            None,
            Effect {
                effect_kind: EffectKind::ModifierDelta {
                    modifier_kind: ModifierKind::Strength,
                    stacks,
                },
                target: Some(Target::Direct(id_monster)),
            },
        ));
    }

    for kind in [ModifierKind::Metallicize, ModifierKind::PlatedArmor] {
        if has_modifier(modifiers, kind) {
            let stacks = modifier_stacks(modifiers, kind);
            state.effect_queue.push_front((
                Some(id_monster),
                Effect {
                    effect_kind: EffectKind::BlockGain {
                        amount: stacks as u16,
                    },
                    target: Some(Target::Direct(id_monster)),
                },
            ));
        }
    }

    // Malleable: per-hit escalation resets to base at the owner's turn end
    if has_modifier(modifiers, ModifierKind::Malleable) {
        let stacks = modifier_stacks(modifiers, ModifierKind::Malleable);
        state.effect_queue.push_front((
            None,
            Effect {
                effect_kind: EffectKind::ModifierDelta {
                    modifier_kind: ModifierKind::Malleable,
                    stacks: snake_plant::MALLEABLE_BASE - stacks,
                },
                target: Some(Target::Direct(id_monster)),
            },
        ));
    }

    // Regeneration: a Monster heals its stacks at its turn end unless it's half-dead; on a Monster the stacks never wear off
    if has_modifier(modifiers, ModifierKind::Regeneration)
        && !state.entities[id_monster].monster_half_dead
    {
        let stacks = modifier_stacks(modifiers, ModifierKind::Regeneration);
        state.effect_queue.push_front((
            None,
            Effect {
                effect_kind: EffectKind::HealthDelta {
                    sign: DeltaSign::Gain,
                    amount: Amount::Absolute(stacks as u16),
                },
                target: Some(Target::Direct(id_monster)),
            },
        ));
    }
}
