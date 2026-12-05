use rand::Rng;

use crate::cards::ALL_CARDS;
use crate::cards::CardTemplate;
use crate::cards::get_card;
use crate::effect::Effect;
use crate::effect::EffectKind;
use crate::effect::Target;
use crate::game::GameState;
use crate::types::CardColor;
use crate::types::CardKind;
use crate::types::CardPile;
use crate::types::CardRarity;
use crate::types::CostScope;
use crate::utils::card_name_bound_curse;
use crate::utils::card_name_healing;
use crate::utils::flush_effects_from_buf_to_queue_front;
use crate::utils::push_entity;

#[allow(clippy::too_many_arguments)]
pub fn process_effect_card_add_random(
    state: &mut GameState,
    color: CardColor,
    kind: Option<CardKind>,
    pile: CardPile,
    count: u16,
    cost_zero: Option<CostScope>,
    upgraded: bool,
    rarity: Option<CardRarity>,
) {
    let pool: Vec<&CardTemplate> = ALL_CARDS
        .iter()
        .filter(|card| card.color == color)
        .filter(|card| kind.is_none_or(|card_kind| card.kind == card_kind))
        .filter(|card| {
            rarity.map_or(
                matches!(
                    card.rarity,
                    CardRarity::Common | CardRarity::Uncommon | CardRarity::Rare
                ),
                |card_rarity| card.rarity == card_rarity,
            )
        })
        .filter(|card| !card_name_bound_curse(card.name))
        .filter(|card| card.kind != CardKind::Status)
        .filter(|card| !state.combat.active || !card_name_healing(card.name))
        .map(|card| &**card)
        .collect();

    // The Cards enter their pile in creation order
    state.effect_buf.clear();
    for _ in 0..count {
        let name = pool[state.rng.random_range(0..pool.len())].name;
        let id_card = push_entity(&mut state.entities, get_card(name, upgraded));

        // Deck additions route through the obtain hook
        let kind = if pile == CardPile::Deck {
            EffectKind::CardAdopt { landing: false }
        } else {
            EffectKind::CardPlace { pile }
        };
        state.effect_buf.push((
            None,
            Effect {
                effect_kind: kind,
                target: Some(Target::Direct(id_card)),
            },
        ));

        if let Some(scope) = cost_zero {
            state.effect_buf.push((
                None,
                Effect {
                    effect_kind: EffectKind::SetCostOverride {
                        amount: 0,
                        only_reduce: false,
                        random: false,
                        scope,
                    },
                    target: Some(Target::Direct(id_card)),
                },
            ));
        }
    }
    flush_effects_from_buf_to_queue_front(state);
}
