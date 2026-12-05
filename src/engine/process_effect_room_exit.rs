use crate::consts::ACT_LAST_BOSS_CHEST;
use crate::effect::Effect;
use crate::effect::EffectKind;
use crate::game::GameState;
use crate::map::map_row_last;
use crate::types::Focus;
use crate::types::Location;
use crate::utils::context_focus;

pub fn process_effect_room_exit(state: &mut GameState) {
    // Close the focused context
    match context_focus(state) {
        Focus::Reward => state.reward.active = false,
        Focus::Combat => unreachable!("RoomExit during combat"),
        Focus::Shop => state.shop.active = false,
        Focus::Chest => state.chest.active = false,
        Focus::RestSite => state.rest_site.active = false,
        Focus::Event => state.event.active = false,
        Focus::Map => unreachable!("RoomExit with no context to close"),
    }

    // Closing a Reward overlay reveals its live host; the Room itself is not
    // left until every context is closed, so the exit logic below stays out
    if context_focus(state) != Focus::Map {
        return;
    }

    // An Act 1 or Act 2 Boss Room opens onto its treasure Room, whose exit starts the next act
    match state.map.location {
        Location::BossRoom if state.act <= ACT_LAST_BOSS_CHEST => {
            state.effect_queue.push_front((
                None,
                Effect {
                    effect_kind: EffectKind::RoomEnter {
                        location: Location::BossTreasure,
                        landing: false,
                    },
                    target: None,
                },
            ));
            return;
        }
        Location::BossTreasure => {
            state.effect_queue.push_front((
                None,
                Effect {
                    effect_kind: EffectKind::ActTransition,
                    target: None,
                },
            ));
            return;
        }

        // A boss fight still to come opens in a fresh Boss Room, its boss moved into `encounter_boss`
        Location::BossRoom if !state.encounter_pool_boss.is_empty() => {
            state.encounter_boss = state.encounter_pool_boss.remove(0);
            state.effect_queue.push_front((
                None,
                Effect {
                    effect_kind: EffectKind::RoomEnter {
                        location: Location::BossRoom,
                        landing: false,
                    },
                    target: None,
                },
            ));
            return;
        }

        // Only the open door's stop leaves an Act 3 Boss Room with no boss to come: it leads into the victory room
        Location::BossRoom if state.act == 3 => {
            state.effect_queue.push_front((
                None,
                Effect {
                    effect_kind: EffectKind::RoomEnter {
                        location: Location::Victory,
                        landing: false,
                    },
                    target: None,
                },
            ));
            return;
        }
        _ => {}
    }

    // Leaving a Room on the act's last map row (a row-14 rest site, Act 4's elite) enters the boss; Secret Portal enters it from its event
    if matches!(state.map.location, Location::Overworld { y, .. } if y == map_row_last(state.act)) {
        state.effect_queue.push_front((
            None,
            Effect {
                effect_kind: EffectKind::RoomEnter {
                    location: Location::BossRoom,
                    landing: false,
                },
                target: None,
            },
        ));
    }
}
