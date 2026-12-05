use crate::cards::POOL_COMMON_GREEN_CARD;
use crate::cards::POOL_RARE_GREEN_CARD;
use crate::cards::POOL_UNCOMMON_GREEN_CARD;
use crate::cards::get_card;
use crate::cards::get_card_template;
use crate::effect::Effect;
use crate::effect::EffectKind;
use crate::effect::Target;
use crate::game::GameState;
use crate::types::CardKind;
use crate::types::CardName;
use crate::types::CardPile;
use crate::types::CostScope;
use crate::utils::card_name_healing;
use crate::utils::flush_effects_from_buf_to_queue_front;
use crate::utils::push_entity;
use rand::Rng;

// Random Silent Skill into hand, costing 0 this turn
pub fn process_effect_distraction_add(state: &mut GameState) {
    let mut buf = [CardName::Strike; 64];
    let mut num = 0;
    for pool in [
        POOL_COMMON_GREEN_CARD,
        POOL_UNCOMMON_GREEN_CARD,
        POOL_RARE_GREEN_CARD,
    ] {
        for &name in pool {
            if card_name_healing(name) {
                continue;
            }
            if get_card_template(name, false).kind != CardKind::Skill {
                continue;
            }
            buf[num] = name;
            num += 1;
        }
    }
    if num == 0 {
        return;
    }

    let card_name = buf[state.rng.random_range(0..num)];
    let id_card = push_entity(&mut state.entities, get_card(card_name, false));
    state.effect_buf.clear();
    state.effect_buf.push((
        None,
        Effect {
            effect_kind: EffectKind::CardPlace {
                pile: CardPile::Hand,
            },
            target: Some(Target::Direct(id_card)),
        },
    ));

    // Costs 0 this turn
    state.effect_buf.push((
        None,
        Effect {
            effect_kind: EffectKind::SetCostOverride {
                amount: 0,
                only_reduce: false,
                random: false,
                scope: CostScope::Turn,
            },
            target: Some(Target::Direct(id_card)),
        },
    ));
    flush_effects_from_buf_to_queue_front(state);
}
