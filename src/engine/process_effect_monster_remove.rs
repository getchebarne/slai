use crate::consts::MAX_SIZE_CARD_PILE_HAND;
use crate::effect::Effect;
use crate::effect::EffectKind;
use crate::effect::Target;
use crate::game::GameState;
use crate::types::Combat;
use crate::utils::flush_effects_from_buf_to_queue_front;

pub fn process_effect_monster_remove(id_target: Option<usize>, state: &mut GameState) {
    assert!(
        state.combat.active,
        "process_effect_monster_remove outside the Combat frame"
    );
    let Combat {
        id_monsters,
        id_card_pile_hand,
        id_card_pile_stasis,
        ..
    } = &mut state.combat;
    let id_target = id_target.expect("MonsterRemove requires id_target");

    // Mark as dead
    state.entities[id_target].dead = true;

    // Remove it
    state.effect_buf.clear();
    if let Some(slot) = id_monsters.iter().position(|slot| *slot == Some(id_target)) {
        id_monsters[slot] = None;
        if let Some(id_card) = id_card_pile_stasis[slot].take() {
            state.effect_buf.push((
                None,
                Effect {
                    effect_kind: EffectKind::CardStasisReturn {
                        hand_full: id_card_pile_hand.len() >= MAX_SIZE_CARD_PILE_HAND,
                    },
                    target: Some(Target::Direct(id_card)),
                },
            ));
        }
    }

    // Check for combat end
    let any_left = id_monsters.iter().any(|slot| slot.is_some());
    flush_effects_from_buf_to_queue_front(state);
    if !any_left {
        state.effect_queue.clear();
        state.effect_queue.push_back((
            None,
            Effect {
                effect_kind: EffectKind::CombatEnd {
                    escaped_character: false,
                },
                target: None,
            },
        ));
    }
}
