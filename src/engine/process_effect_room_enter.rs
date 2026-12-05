use rand::Rng;

use crate::consts::BOSS_RELIC_REWARD_COUNT;
use crate::consts::CHEST_SMALL_PCT;
use crate::consts::CHEST_SMALL_PLUS_MEDIUM_PCT;
use crate::consts::EVENT_SPECIAL_CHANCE;
use crate::consts::MAP_HEIGHT;
use crate::consts::UNKNOWN_CHANCE_BASE_MONSTER;
use crate::consts::UNKNOWN_CHANCE_BASE_SHOP;
use crate::consts::UNKNOWN_CHANCE_BASE_TREASURE;
use crate::effect::Amount;
use crate::effect::Effect;
use crate::effect::EffectKind;
use crate::effect::RelicExclusion;
use crate::effect::Target;
use crate::events::BEGGAR_COST_PURGE;
use crate::events::FOUNTAIN_CURSE_FILTERS;
use crate::events::spawn_event;
use crate::game::GameState;
use crate::map::get_active_room_kind;
use crate::monsters::encounters::generate_act_elites;
use crate::monsters::encounters::spawn_encounter_monsters;
use crate::relics::get_relic;
use crate::relics::trigger_relic_counter;
use crate::types::ChestKind;
use crate::types::DeltaSign;
use crate::types::EventName;
use crate::types::Location;
use crate::types::RelicName;
use crate::types::RelicTier;
use crate::types::RoomKind;
use crate::utils::draw_relic_excluding;
use crate::utils::filter_candidates;
use crate::utils::flush_effects_from_buf_to_queue_front;
use crate::utils::has_relic;
use crate::utils::push_entity;

pub fn process_effect_room_enter(state: &mut GameState, location: Location, landing: bool) {
    state.map.location = location;
    let room_kind = get_active_room_kind(&state.map, &state.entities);

    // The entry Relics pay out first, so everything the Room generates sees their gold
    if !landing {
        // Every Room entered counts one floor, before anything in it reads the floor
        state.floor += 1;

        // Maw Bank: 12 gold on every Room entry until deactivated
        if let Some(id) = state.id_relics[RelicName::MawBank as usize]
            && !state.entities[id].relic_used_up
        {
            state.effect_buf.push((
                None,
                Effect {
                    effect_kind: EffectKind::GoldDelta {
                        sign: DeltaSign::Gain,
                        amount: Amount::Absolute(12),
                    },
                    target: Some(Target::Direct(state.id_character)),
                },
            ));
        }

        // Ssserpent Head: gain 50 gold on entering a "?" Room, whatever it resolves to
        if room_kind == Some(RoomKind::Unknown)
            && has_relic(&state.id_relics, RelicName::SsserpentHead)
        {
            state.effect_buf.push((
                None,
                Effect {
                    effect_kind: EffectKind::GoldDelta {
                        sign: DeltaSign::Gain,
                        amount: Amount::Absolute(50),
                    },
                    target: None,
                },
            ));
        }
        state.effect_buf.push((
            None,
            Effect {
                effect_kind: EffectKind::RoomEnter {
                    location,
                    landing: true,
                },
                target: None,
            },
        ));
        flush_effects_from_buf_to_queue_front(state);
        return;
    }

    // The victory room holds nothing: its landing starts the act transition
    let Some(room_kind) = room_kind else {
        state.effect_queue.push_front((
            None,
            Effect {
                effect_kind: EffectKind::ActTransition,
                target: None,
            },
        ));
        return;
    };

    // A "?" (Unknown) node resolves into a concrete kind on entry via drifting odds
    let room_kind_resolved = if room_kind == RoomKind::Unknown {
        // The recorded kind is still the Room just left; this entry overwrites it below
        let left_shop = state.map.room_kind_resolved == Some(RoomKind::Shop);
        roll_unknown_room(state, left_shop)
    } else {
        room_kind
    };
    state.map.room_kind_resolved = Some(room_kind_resolved);

    match room_kind_resolved {
        RoomKind::CombatBoss => {
            // Spawn boss
            let encounter = state.encounter_boss;
            spawn_encounter_monsters(state, encounter, false);
        }
        RoomKind::CombatMonster => {
            // Pop an encounter and spawn its Monsters
            let encounter = state.encounter_pool_normal.remove(0);
            spawn_encounter_monsters(state, encounter, false);
        }
        RoomKind::CombatElite => {
            // Pop an encounter and spawn its Monsters; an act that runs out rolls a fresh list
            if state.encounter_pool_elite.is_empty() {
                generate_act_elites(state.act, &mut state.encounter_pool_elite, &mut state.rng);
            }
            let encounter = state.encounter_pool_elite.remove(0);
            spawn_encounter_monsters(state, encounter, true);
        }
        RoomKind::RestSite => {
            state.rest_site.consumed = false;
            state.rest_site.active = true;

            // Eternal Feather: 3 HP per 5 deck Cards on arrival
            if has_relic(&state.id_relics, RelicName::EternalFeather) {
                let heal = (state.id_card_pile_deck.len() / 5) * 3;
                state.effect_queue.push_back((
                    None,
                    Effect {
                        effect_kind: EffectKind::HealthDelta {
                            sign: DeltaSign::Gain,
                            amount: Amount::Absolute(heal as u16),
                        },
                        target: Some(Target::Direct(state.id_character)),
                    },
                ));
            }

            // Ancient Tea Set: prime for the next combat
            if let Some(id) = state.id_relics[RelicName::AncientTeaSet as usize] {
                state.entities[id].relic_counter = 1;
            }
        }
        RoomKind::Treasure => {
            // The Boss Room's treasure is the boss chest, holding three Boss Relics; any other rolls its kind
            state.chest.id_relics.clear();
            if state.map.location == Location::BossTreasure {
                for _ in 0..BOSS_RELIC_REWARD_COUNT {
                    let name =
                        draw_relic_excluding(state, RelicTier::Boss, RelicExclusion::Unfiltered);
                    let id_relic = push_entity(&mut state.entities, get_relic(name));
                    state.chest.id_relics.push(id_relic);
                }
                state.chest.chest_kind = ChestKind::Boss;
            } else {
                let roll = state.rng.random_range(0..100) as u8;
                state.chest.chest_kind = if roll < CHEST_SMALL_PCT {
                    ChestKind::Small
                } else if roll < CHEST_SMALL_PLUS_MEDIUM_PCT {
                    ChestKind::Medium
                } else {
                    ChestKind::Large
                };
            }
            state.chest.chest_opened = false;
            state.chest.active = true;
        }
        RoomKind::EventRoom => {
            let name = draw_random_event(state).expect("Event room with no drawable event");
            let id_event_options = spawn_event(state, name);
            state.event.name = name;
            state.event.id_event_options = id_event_options;
            state.event.active = true;
        }
        // ShopBuild fills the shop context; until it runs the focus stays Map
        RoomKind::Shop => {
            // Meal Ticket: Heal 15 on shop enter
            if has_relic(&state.id_relics, RelicName::MealTicket) {
                state.effect_queue.push_back((
                    None,
                    Effect {
                        effect_kind: EffectKind::HealthDelta {
                            sign: DeltaSign::Gain,
                            amount: Amount::Absolute(15),
                        },
                        target: Some(Target::Direct(state.id_character)),
                    },
                ));
            }
            state.effect_queue.push_front((
                None,
                Effect {
                    effect_kind: EffectKind::ShopBuild,
                    target: None,
                },
            ));
        }
        RoomKind::Unknown => {
            unreachable!("Unknown is resolved into a concrete kind before dispatch")
        }
    }
}

// Resolve a "?" Room into a concrete kind, then drift the running tallies
fn roll_unknown_room(state: &mut GameState, left_shop: bool) -> RoomKind {
    // Tiny Chest: every 4th ? Room is forced Treasure; drift still runs as if rolled
    let force_treasure = state.id_relics[RelicName::TinyChest as usize]
        .is_some_and(|id| trigger_relic_counter(&mut state.entities[id]));

    // Resolve the Room kind
    let mut room_kind_resolved = if force_treasure {
        RoomKind::Treasure
    } else {
        let idx = state.rng.random_range(0..100) as i32;
        let chance_monster = (state.unknown_chance_monster * 100.0) as i32;

        // A ? entered straight out of a Shop cannot roll another one
        let chance_shop = if left_shop {
            0
        } else {
            (state.unknown_chance_shop * 100.0) as i32
        };
        let chance_treasure = (state.unknown_chance_treasure * 100.0) as i32;

        // The bands fill a 100-slot table in order, and a later band can take slot 99
        let bands = [
            (RoomKind::CombatMonster, chance_monster),
            (RoomKind::Shop, chance_shop),
            (RoomKind::Treasure, chance_treasure),
        ];
        let mut slots = [RoomKind::EventRoom; 100];
        let mut start = 0;
        for (kind, size) in bands {
            let (from, to) = (start.min(99), (start + size).min(100));
            for slot in &mut slots[from as usize..to as usize] {
                *slot = kind;
            }
            start += size;
        }
        slots[idx as usize]
    };

    // Drift: the chosen type resets to base, every other type accumulates by its base
    state.unknown_chance_monster = if room_kind_resolved == RoomKind::CombatMonster {
        UNKNOWN_CHANCE_BASE_MONSTER
    } else {
        state.unknown_chance_monster + UNKNOWN_CHANCE_BASE_MONSTER
    };
    state.unknown_chance_shop = if room_kind_resolved == RoomKind::Shop {
        UNKNOWN_CHANCE_BASE_SHOP
    } else {
        state.unknown_chance_shop + UNKNOWN_CHANCE_BASE_SHOP
    };
    state.unknown_chance_treasure = if room_kind_resolved == RoomKind::Treasure {
        UNKNOWN_CHANCE_BASE_TREASURE
    } else {
        state.unknown_chance_treasure + UNKNOWN_CHANCE_BASE_TREASURE
    };

    // Juzu Bracelet: a Monster resolution becomes an event (after the drift settles)
    if room_kind_resolved == RoomKind::CombatMonster
        && has_relic(&state.id_relics, RelicName::JuzuBracelet)
    {
        room_kind_resolved = RoomKind::EventRoom;
    }

    room_kind_resolved
}

// 25% special pool (shrines + one-time events), else event pool; an exhausted
// pool falls back to the other, both empty -> None
fn draw_random_event(state: &mut GameState) -> Option<EventName> {
    if state.rng.random_range(0.0..1.0f32) < EVENT_SPECIAL_CHANCE {
        draw_event_special(state).or_else(|| draw_event(state))
    } else {
        draw_event(state).or_else(|| draw_event_special(state))
    }
}

fn draw_event(state: &mut GameState) -> Option<EventName> {
    // Draw-gated events stay pooled until eligible
    let gold = state.entities[state.id_character].character_gold;
    let vitals = state.entities[state.id_character].vitals;
    let row = match state.map.location {
        Location::Overworld { y, .. } => y,
        _ => 0,
    };
    let floor = state.floor;
    let eligible: Vec<usize> = state
        .pool_events
        .iter()
        .enumerate()
        .filter(|&(_, &name)| match name {
            EventName::TheCleric => gold >= 35,
            EventName::Beggar => gold >= BEGGAR_COST_PURGE,
            EventName::Colosseum => row > MAP_HEIGHT / 2,
            EventName::Mushrooms | EventName::DeadAdventurer => floor > 6,
            EventName::TheMoaiHead => {
                has_relic(&state.id_relics, RelicName::GoldenIdol)
                    || vitals.health <= vitals.health_max / 2
            }
            _ => true,
        })
        .map(|(i, _)| i)
        .collect();

    // Early return if empty
    if eligible.is_empty() {
        return None;
    }

    // Roll, pop from `pool_events` and return the rolled event's name
    let idx = eligible[state.rng.random_range(0..eligible.len())];
    Some(state.pool_events.swap_remove(idx))
}

fn draw_event_special(state: &mut GameState) -> Option<EventName> {
    // Draw-gated specials stay pooled until eligible
    let gold = state.entities[state.id_character].character_gold;

    // Calculate if there's any removable curses in the deck. This gates "The Divine Fountain"
    let mut removable_curses = state.id_card_pile_deck.clone();
    filter_candidates(
        FOUNTAIN_CURSE_FILTERS,
        &mut removable_curses,
        &state.entities,
        None,
    );
    let has_removable_curse = !removable_curses.is_empty();

    // Calculate eligible specials
    let eligible: Vec<usize> = state
        .pool_event_special
        .iter()
        .enumerate()
        .filter(|&(_, &name)| match name {
            EventName::TheDivineFountain => has_removable_curse,
            EventName::TheWomanInBlue => gold >= 50,
            EventName::TheJoust => gold >= 50,
            EventName::Designer => gold >= 75,
            EventName::Nloth => state.id_relics.iter().flatten().nth(1).is_some(),
            EventName::KnowingSkull => state.entities[state.id_character].vitals.health > 12,

            // Secret Portal: always eligible, a placeholder until its gate is decided
            EventName::SecretPortal => true,
            _ => true,
        })
        .map(|(i, _)| i)
        .collect();

    // Early return if empty
    if eligible.is_empty() {
        return None;
    }

    // Roll, pop from `pool_event_special` and return the rolled special's name
    let idx = eligible[state.rng.random_range(0..eligible.len())];
    Some(state.pool_event_special.swap_remove(idx))
}
