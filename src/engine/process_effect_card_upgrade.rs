use crate::cards::get_card;
use crate::cards::get_card_template;
use crate::effect::EffectKind;
use crate::entity::CostOverride;
use crate::game::GameState;
use crate::types::CostScope;
use crate::utils::get_card_cost_this_turn;

pub fn process_effect_card_upgrade(id_target: Option<usize>, state: &mut GameState) {
    let id_target = id_target.expect("CardUpgrade requires id_target");
    let card = state.entities[id_target];

    // A Card is upgraded at most once
    if card.card_upgraded {
        return;
    }

    // Get upgraded variant
    let card_template = get_card_template(card.card_name, false);
    let mut card_upgraded = get_card(card.card_name, true);

    // Add to the live instance, so in-combat growth and decay survive it
    let slots = (card_upgraded.card_effect_templates_play_len as usize)
        .min(card_template.effect_templates_play_len as usize)
        .min(card.card_effect_templates_play_len as usize);
    for idx in 0..slots {
        let delta = match (
            card_template.effect_templates_play[idx].effect_kind,
            card.card_effect_templates_play[idx].effect_kind,
        ) {
            (
                EffectKind::DamagePhysical { amount: base, .. },
                EffectKind::DamagePhysical { amount: live, .. },
            )
            | (EffectKind::BlockGain { amount: base }, EffectKind::BlockGain { amount: live }) => {
                live as i32 - base as i32
            }
            _ => 0,
        };
        if delta == 0 {
            continue;
        }
        match &mut card_upgraded.card_effect_templates_play[idx].effect_kind {
            EffectKind::DamagePhysical { amount, .. } | EffectKind::BlockGain { amount } => {
                *amount = (*amount as i32 + delta).clamp(0, u16::MAX as i32) as u16;
            }
            _ => {}
        }
    }

    // Snapshot runtime-preserved fields: cost, cost override, free-to-play-once, bottled status, price
    let (cost, cost_override) = if card_upgraded.card_cost == u16::from(card_template.cost) {
        (card.card_cost, card.card_cost_override)
    } else {
        // The combat cost becomes the new printed cost and the cost this turn keeps its offset; 0 stays 0
        let cost = card_upgraded.card_cost;
        let cost_this_turn = match get_card_cost_this_turn(&card) {
            0 => 0,
            old => (cost as i32 + old as i32 - card.card_cost as i32).max(0) as u16,
        };
        let cost_override = (cost_this_turn != cost).then_some(CostOverride {
            amount: cost_this_turn,
            scope: CostScope::Turn,
        });
        (cost, cost_override)
    };

    // Overwrite non-upgraded variant with upgraded one
    state.entities[id_target] = card_upgraded;

    // Stamp preserved fields
    state.entities[id_target].card_cost = cost;
    state.entities[id_target].card_cost_override = cost_override;
    state.entities[id_target].card_free_to_play_once = card.card_free_to_play_once;
    state.entities[id_target].card_draw_visible = card.card_draw_visible;
    state.entities[id_target].card_bottled = card.card_bottled;
    state.entities[id_target].price = card.price;
}
