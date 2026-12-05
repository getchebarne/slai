use crate::effect::Effect;
use crate::effect::EffectKind;
use crate::effect::Target;
use crate::game::GameState;
use crate::modifier::ModifierKind;
use crate::modifier::has_modifier;
use crate::modifier::modifier_set_not_new;
use crate::modifier::modifier_stacks;
use crate::modifier::modifier_tick;

pub fn process_effect_modifier_tick(id_target: Option<usize>, state: &mut GameState) {
    let id_target = id_target.expect("ModifierTick requires id_target");
    let modifiers = &mut state.entities[id_target].modifiers;

    if id_target != state.id_character {
        // Ritual: a Monster gains `stacks` Strength each round end, skipping the round it gained Ritual
        if has_modifier(modifiers, ModifierKind::Ritual)
            && !modifiers.is_new[ModifierKind::Ritual as usize]
        {
            state.effect_queue.push_front((
                None,
                Effect {
                    effect_kind: EffectKind::ModifierDelta {
                        modifier_kind: ModifierKind::Strength,
                        stacks: modifier_stacks(modifiers, ModifierKind::Ritual),
                    },
                    target: Some(Target::Direct(id_target)),
                },
            ));
        }

        // Strength Up: a Monster gains `stacks` Strength each round end, the round it gained Strength Up included
        if has_modifier(modifiers, ModifierKind::StrengthUp) {
            state.effect_queue.push_front((
                None,
                Effect {
                    effect_kind: EffectKind::ModifierDelta {
                        modifier_kind: ModifierKind::Strength,
                        stacks: modifier_stacks(modifiers, ModifierKind::StrengthUp),
                    },
                    target: Some(Target::Direct(id_target)),
                },
            ));
        }

        // Slow: the play count starts over at 0 each round end, and Slow stays listed
        if has_modifier(modifiers, ModifierKind::Slow) {
            modifiers.stacks[ModifierKind::Slow as usize] = 0;
        }

        // A Monster's Intangible skips the round end it landed in; its other Modifiers stop being new here
        let intangible_new = modifiers.is_new[ModifierKind::Intangible as usize];
        modifier_set_not_new(modifiers);
        modifiers.is_new[ModifierKind::Intangible as usize] = intangible_new;
        modifier_tick(modifiers);
        modifiers.is_new[ModifierKind::Intangible as usize] = false;
    } else {
        // The Character's Intangible ticks at every round end, however late it landed
        modifiers.is_new[ModifierKind::Intangible as usize] = false;
        modifier_tick(modifiers);
    }
}
