use rand::Rng;

use crate::consts::ACT_LAST_BOSS_CHEST;
use crate::consts::GOLD_ELITE_MAX;
use crate::consts::GOLD_ELITE_MIN;
use crate::consts::GOLD_MONSTER_MAX;
use crate::consts::GOLD_MONSTER_MIN;
use crate::consts::RELIC_TIER_TH_COMMON;
use crate::consts::RELIC_TIER_TH_UNCOMMON;
use crate::effect::Amount;
use crate::effect::Effect;
use crate::effect::EffectKind;
use crate::effect::RelicExclusion;
use crate::effect::RelicRoll;
use crate::effect::RewardRollTrigger;
use crate::effect::Target;
use crate::effect::effect_from_template;
use crate::events::fight_loot;
use crate::game::GameState;
use crate::map::get_active_room_burning;
use crate::map::get_active_room_kind;
use crate::map::map_row_last;
use crate::modifier::modifier_clear;
use crate::relics::RELIC_COUNTERS_COMBAT_ONLY;
use crate::types::DeltaSign;
use crate::types::Key;
use crate::types::Location;
use crate::types::RelicName;
use crate::types::RoomKind;
use crate::types::reward_reset;
use crate::utils::draw_relic_excluding;
use crate::utils::has_relic;
use crate::utils::queue_effect_untargeted;
use crate::utils::relic_tier_by_roll;
use crate::utils::roll_boss_gold;

pub fn process_effect_combat_end(state: &mut GameState, escaped_character: bool) {
    assert!(state.combat.active, "CombatEnd outside combat");
    let escaped_monster = state.combat.this_combat_escaped;
    let thief_escaped = state.combat.this_combat_thief_escaped;

    // Clear the Character's modifiers and block
    modifier_clear(&mut state.entities[state.id_character].modifiers);
    state.entities[state.id_character].vitals.block = 0;

    // Combat-only Relic counters read 0 until the next combat
    for &name in RELIC_COUNTERS_COMBAT_ONLY {
        if let Some(id) = state.id_relics[name as usize] {
            state.entities[id].relic_counter = 0;
        }
    }

    // Card plays and turn phases still waiting never start
    state.card_play_queue.clear();
    state.phase_queue.clear();

    // The spent combat is closed here; what it reveals owns the aftermath
    state.combat.active = false;

    // Smoke Bomb: no rewards, unless a thief got away first; the map opens, or on the act's last map row an empty Reward
    if escaped_character && !thief_escaped {
        // The Relics the fight drops are still drawn, and lost for the run
        for (roll, exclusion) in relic_drops(state) {
            let tier = match roll {
                RelicRoll::Thresholds {
                    th_common,
                    th_uncommon,
                } => {
                    relic_tier_by_roll(state.rng.random_range(0..100) as u8, th_common, th_uncommon)
                }
                RelicRoll::Tier(tier) => tier,

                // A named or pool roll takes nothing from the tier pools
                RelicRoll::Pool(_) | RelicRoll::Name(_) => continue,
            };
            draw_relic_excluding(state, tier, exclusion);
        }

        // The Potion drop chance still drifts and the combat-end Relics still fire
        queue_effect_untargeted(
            state,
            EffectKind::RewardRollPotions {
                count: 1,
                trigger: RewardRollTrigger::SmokeBomb,
            },
        );
        queue_combat_end_relics(state);

        // A fled event fight spends its event; an unpaid bout resumes it as a won one does
        if state.event.active && fight_loot(&state.event, state.ascension).is_some() {
            state.event.consumed = true;
        }

        // The act's last map row has no next Room: its empty Reward's RoomExit enters the boss
        if matches!(state.map.location, Location::Overworld { y, .. } if y == map_row_last(state.act))
        {
            reward_reset(&mut state.reward);
            state.reward.active = true;
        }
        return;
    }

    // Queue order is RNG stream order: Cards, Relics, Potion, then gold
    if state.event.active {
        // Colosseum's unpaid bout: the potion roll drifts, the stage is cleared
        if fight_loot(&state.event, state.ascension).is_none() {
            queue_effect_untargeted(
                state,
                EffectKind::RewardRollPotions {
                    count: 1,
                    trigger: RewardRollTrigger::EventFightUnpaid,
                },
            );
        }

        // The fight belongs to the event it stacked over
        if let Some(loot) = fight_loot(&state.event, state.ascension) {
            queue_effect_untargeted(
                state,
                EffectKind::RewardRollCards {
                    bundles: 1,
                    trigger: RewardRollTrigger::EventFight,
                },
            );
            for (roll, exclusion) in relic_drops(state) {
                queue_effect_untargeted(state, EffectKind::RewardRollRelic { roll, exclusion });
            }
            queue_effect_untargeted(
                state,
                EffectKind::RewardRollPotions {
                    count: 1,
                    trigger: RewardRollTrigger::EventFight,
                },
            );
            if let Some(amount) = loot.gold {
                queue_effect_untargeted(state, EffectKind::RewardRollGold { amount });
            }

            // A won fight that pays loot spends its event: leaving its Reward leaves the Room
            state.event.active = false;
        }
    } else {
        // From Act 3 on, a Boss Room fight rolls no reward; every other fight rolls its reward
        if !(matches!(state.map.location, Location::BossRoom) && state.act > ACT_LAST_BOSS_CHEST) {
            // A "?" that resolved to a plain fight rewards as a normal Monster Room
            let room_kind = match get_active_room_kind(&state.map, &state.entities)
                .expect("Combat reward outside any room")
            {
                RoomKind::Unknown => RoomKind::CombatMonster,
                kind => kind,
            };

            // Boss gold pre-rolls here so Golden Idol still scales it at staging
            let gold_amount = match room_kind {
                RoomKind::CombatMonster => (!escaped_monster).then_some(Amount::Range {
                    min: GOLD_MONSTER_MIN,
                    max: GOLD_MONSTER_MAX,
                }),
                RoomKind::CombatElite => Some(Amount::Range {
                    min: GOLD_ELITE_MIN,
                    max: GOLD_ELITE_MAX,
                }),
                RoomKind::CombatBoss => Some(Amount::Absolute(roll_boss_gold(
                    &mut state.rng,
                    state.ascension,
                ))),
                _ => unreachable!("CombatEnd in a non-combat room: {room_kind:?}"),
            };

            // Prayer Wheel: adds a second Card bundle on normal fights
            let bundles = if room_kind == RoomKind::CombatMonster
                && has_relic(&state.id_relics, RelicName::PrayerWheel)
            {
                2
            } else {
                1
            };

            // The Reward context opens up front; the boss's Relics wait in its treasure Room
            reward_reset(&mut state.reward);
            state.reward.active = true;

            // The thieves' purse is its own reward item, without Golden Idol's bonus
            if state.combat.gold_stolen > 0 {
                state.reward.gold_stolen = Some(state.combat.gold_stolen);
            }

            // A won fight in the burning Room grants the Emerald Key; the mark is only drawn while the key isn't held
            if get_active_room_burning(&state.map, &state.entities) {
                queue_effect_untargeted(state, EffectKind::KeyObtain { key: Key::Emerald });
            }

            // Boss rewards draw from the rare pool only; Elites widen both bands
            let trigger = match room_kind {
                RoomKind::CombatBoss => RewardRollTrigger::CombatBoss,
                RoomKind::CombatElite => RewardRollTrigger::CombatElite,
                _ => RewardRollTrigger::CombatMonster,
            };
            queue_effect_untargeted(state, EffectKind::RewardRollCards { bundles, trigger });
            for (roll, exclusion) in relic_drops(state) {
                queue_effect_untargeted(state, EffectKind::RewardRollRelic { roll, exclusion });
            }
            queue_effect_untargeted(state, EffectKind::RewardRollPotions { count: 1, trigger });

            if let Some(amount) = gold_amount {
                queue_effect_untargeted(state, EffectKind::RewardRollGold { amount });
            }
        }
    }

    queue_combat_end_relics(state);

    // From Act 3 on, the run's last Boss Room fight ends it once the combat-end Relics have resolved, resting on Map: Act 3's last with the door shut, or the Heart
    if matches!(state.map.location, Location::BossRoom) && state.act > ACT_LAST_BOSS_CHEST {
        // Act 3's door opens with all three keys; no key can change between here and its RoomExit
        let door_open = state.act == 3 && state.key_emerald && state.key_ruby && state.key_sapphire;
        if state.encounter_pool_boss.is_empty() && !door_open {
            state.phase_queue.push_back((
                None,
                Effect {
                    effect_kind: EffectKind::GameOver,
                    target: None,
                },
            ));
        } else {
            // A boss fight still to come, or the open door, waits behind an empty Reward, whose RoomExit leads on
            reward_reset(&mut state.reward);
            state.reward.active = true;
        }
    }
}

// The Relics a fight drops: its event's staked loot, or an Elite's
fn relic_drops(state: &GameState) -> Vec<(RelicRoll, RelicExclusion)> {
    if state.event.active {
        let Some(loot) = fight_loot(&state.event, state.ascension) else {
            return Vec::new();
        };
        return loot
            .relics
            .into_iter()
            .flatten()
            .map(|roll| (roll, RelicExclusion::Unfiltered))
            .collect();
    }
    if get_active_room_kind(&state.map, &state.entities) != Some(RoomKind::CombatElite) {
        return Vec::new();
    }
    let roll = RelicRoll::Thresholds {
        th_common: RELIC_TIER_TH_COMMON,
        th_uncommon: RELIC_TIER_TH_UNCOMMON,
    };
    let mut drops = vec![(roll, RelicExclusion::Unfiltered)];

    // Black Star: a second drop with an independent tier roll
    if has_relic(&state.id_relics, RelicName::BlackStar) {
        drops.push((roll, RelicExclusion::NonCampfire));
    }
    drops
}

// Combat-end Relic hooks: they fire on a victory and on a Smoke Bomb alike
fn queue_combat_end_relics(state: &mut GameState) {
    // Meat on the Bone: ending combat at half HP or less heals 12
    if has_relic(&state.id_relics, RelicName::MeatOnTheBone) {
        let vitals = &state.entities[state.id_character].vitals;
        if vitals.health > 0 && vitals.health * 2 <= vitals.health_max {
            state.effect_queue.push_back((
                None,
                Effect {
                    effect_kind: EffectKind::HealthDelta {
                        sign: DeltaSign::Gain,
                        amount: Amount::Absolute(12),
                    },
                    target: Some(Target::Direct(state.id_character)),
                },
            ));
        }
    }

    // Combat-end Relic effects, in pickup order (Face of Cleric, etc.)
    let mut id_relics: Vec<usize> = state.id_relics.iter().flatten().copied().collect();
    id_relics.sort_unstable_by_key(|&id| state.entities[id].relic_seq);

    for id_relic in id_relics {
        for &effect_template in state.entities[id_relic].relic_effect_templates_combat_end {
            state
                .effect_queue
                .push_back((Some(id_relic), effect_from_template(effect_template)));
        }
    }
}
