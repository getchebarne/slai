use crate::cards::get_card;
use crate::effect::Effect;
use crate::effect::EffectKind;
use crate::entity::Entity;
use crate::game::GameState;
use crate::types::CardName;
use crate::types::CardPile;
use crate::types::Combat;

// Upgrade existing Burns in the draw and discard piles, then add `count`
// upgraded Burns to the discard pile
pub fn process_effect_hexaghost_burn_increase(state: &mut GameState, count: u8) {
    assert!(
        state.combat.active,
        "process_effect_hexaghost_burn_increase outside the Combat frame"
    );
    let Combat {
        id_card_pile_draw,
        id_card_pile_discard,
        ..
    } = &mut state.combat;

    // A Relic-made exhaust lasts through the upgrade
    let burn_upgraded = get_card(CardName::Burn, true);
    for idx in 0..id_card_pile_draw.len() {
        let id_card = id_card_pile_draw[idx];
        if state.entities[id_card].card_name == CardName::Burn
            && !state.entities[id_card].card_upgraded
        {
            // A known draw depth lasts through the upgrade too
            state.entities[id_card] = Entity {
                card_exhaust: state.entities[id_card].card_exhaust,
                card_draw_visible: state.entities[id_card].card_draw_visible,
                ..burn_upgraded
            };
        }
    }
    for idx in 0..id_card_pile_discard.len() {
        let id_card = id_card_pile_discard[idx];
        if state.entities[id_card].card_name == CardName::Burn
            && !state.entities[id_card].card_upgraded
        {
            state.entities[id_card] = Entity {
                card_exhaust: state.entities[id_card].card_exhaust,
                ..burn_upgraded
            };
        }
    }

    if count > 0 {
        state.effect_queue.push_front((
            None,
            Effect {
                effect_kind: EffectKind::CardAdd {
                    card_name: CardName::Burn,
                    card_pile: CardPile::Discard,
                    count: count as u16,
                    upgraded: true,
                },
                target: None,
            },
        ));
    }
}
