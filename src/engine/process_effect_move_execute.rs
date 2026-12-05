use crate::consts::EXPLOSIVE_DAMAGE;
use crate::effect::Effect;
use crate::effect::EffectKind;
use crate::effect::Target;
use crate::effect::effect_from_template;
use crate::game::GameState;
use crate::modifier::ModifierKind;
use crate::modifier::has_modifier;
use crate::modifier::modifier_stacks;
use crate::utils::flush_effects_from_buf_to_queue_front;

// Reads the current move's effects at dispatch (late binding); mid-turn overrides (split, wake) take effect
pub fn process_effect_move_execute(id_target: Option<usize>, state: &mut GameState) {
    let id_monster = id_target.expect("MoveExecute requires id_target");
    let monster = &state.entities[id_monster];

    // Corpses don't act: a mid-phase death leaves this queued effect dangling
    if monster.dead {
        return;
    }

    // A live Monster with no rolled move is a broken spawn/roll invariant
    assert!(
        monster.monster_move_current.is_some(),
        "MoveExecute on a monster with no rolled move"
    );

    // Gold steal (Looters)
    let stacks_thievery = if has_modifier(&monster.modifiers, ModifierKind::Thievery) {
        Some(modifier_stacks(&monster.modifiers, ModifierKind::Thievery) as u8)
    } else {
        None
    };

    // The current move is the history's last entry, and it executes now
    let entity = &mut state.entities[id_monster];
    entity.monster_move_history_exec[entity.monster_move_history_len as usize - 1] = true;

    // Use counts tally executed moves only, so a re-rolled pick never counts
    let idx_move = entity.monster_move_current.unwrap();
    entity.monster_move_uses[idx_move] = entity.monster_move_uses[idx_move].saturating_add(1);

    // Copy the Monster's move effects out so effect_buf/queue mutations below don't hold `entities` borrowed
    let effect_templates = state.entities[id_monster].monster_move_effect_templates;
    let effect_templates_len =
        state.entities[id_monster].monster_move_effect_templates_len as usize;
    state.effect_buf.clear();
    for &effect_template in effect_templates[..effect_templates_len].iter() {
        let effect = effect_from_template(effect_template);

        // The gold goes ahead of the hit, so a Thorns kill banks it with the rest of the purse
        if let Some(amount) = stacks_thievery
            && let EffectKind::DamagePhysical { instances, .. } = effect.effect_kind
        {
            assert_eq!(instances, 1, "a thief's attack is a single hit");
            state.effect_buf.push((
                Some(id_monster),
                Effect {
                    effect_kind: EffectKind::GoldSteal { amount },
                    target: Some(Target::Direct(state.id_character)),
                },
            ));
        }
        state.effect_buf.push((Some(id_monster), effect));
    }

    // The next move is rolled right behind this one, ahead of what the move sets off at the back
    state.effect_buf.push((
        None,
        Effect {
            effect_kind: EffectKind::MoveUpdate {
                move_override: None,
            },
            target: Some(Target::Direct(id_monster)),
        },
    ));

    // Explosive and Fading count down behind the roll, read as the move starts: a stack off per move, and at 1 the owner dies
    let modifiers = &state.entities[id_monster].modifiers;
    for kind in [ModifierKind::Explosive, ModifierKind::Fading] {
        if !has_modifier(modifiers, kind) {
            continue;
        }
        if modifier_stacks(modifiers, kind) > 1 {
            state.effect_buf.push((
                None,
                Effect {
                    effect_kind: EffectKind::ModifierDelta {
                        modifier_kind: kind,
                        stacks: -1,
                    },
                    target: Some(Target::Direct(id_monster)),
                },
            ));
        } else {
            state.effect_buf.push((
                None,
                Effect {
                    effect_kind: EffectKind::Death { with_leader: false },
                    target: Some(Target::Direct(id_monster)),
                },
            ));

            // Explosive's blast follows the death: an unscaled 30 with no source, so Torii and Plated Armor ignore it
            if kind == ModifierKind::Explosive {
                state.effect_buf.push((
                    None,
                    Effect {
                        effect_kind: EffectKind::DamageDeal {
                            amount: EXPLOSIVE_DAMAGE,
                            lifesteal: false,
                        },
                        target: Some(Target::Direct(state.id_character)),
                    },
                ));
            }
        }
    }
    flush_effects_from_buf_to_queue_front(state);
}
