use crate::cards::get_card;
use crate::effect::Effect;
use crate::effect::EffectKind;
use crate::effect::Target;
use crate::entity::CardCostKind;
use crate::game::GameState;
use crate::modifier::ModifierKind;
use crate::modifier::has_modifier;
use crate::types::CardName;
use crate::types::CardPile;
use crate::utils::flush_effects_from_buf_to_queue_front;
use crate::utils::push_entity;

pub fn process_effect_card_add(
    state: &mut GameState,
    card_name: CardName,
    pile: CardPile,
    count: u16,
    upgraded: bool,
) {
    // Deck additions route through the obtain hook, one effect per Card
    if pile == CardPile::Deck {
        for _ in 0..count {
            let card = get_card(card_name, upgraded);
            let id_card = push_entity(&mut state.entities, card);
            state.effect_queue.push_front((
                None,
                Effect {
                    effect_kind: EffectKind::CardAdopt { landing: false },
                    target: Some(Target::Direct(id_card)),
                },
            ));
        }
        return;
    }

    // The Cards enter their pile in creation order
    let has_accuracy = has_modifier(
        &state.entities[state.id_character].modifiers,
        ModifierKind::Accuracy,
    );
    state.effect_buf.clear();
    for _ in 0..count {
        let card = get_card(card_name, upgraded);
        let id_card = push_entity(&mut state.entities, card);
        state.effect_buf.push((
            None,
            Effect {
                effect_kind: EffectKind::CardPlace { pile },
                target: Some(Target::Direct(id_card)),
            },
        ));

        // Accuracy: a new Shiv starts at its printed damage plus Accuracy, wherever it lands
        if has_accuracy && card_name == CardName::Shiv {
            state.effect_buf.push((
                None,
                Effect {
                    effect_kind: EffectKind::AccuracyResync,
                    target: Some(Target::Direct(id_card)),
                },
            ));
        }

        // A created Eviscerate starts its cost this turn at its combat cost less this turn's discards
        if card.card_cost_kind == CardCostKind::MinusDiscardsThisTurn {
            state.effect_buf.push((
                None,
                Effect {
                    effect_kind: EffectKind::CardCostMinusDiscards,
                    target: Some(Target::Direct(id_card)),
                },
            ));
        }
    }
    flush_effects_from_buf_to_queue_front(state);
}
