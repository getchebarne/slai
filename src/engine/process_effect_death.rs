use crate::consts::MAX_SIZE_CARD_PILE_HAND;
use crate::effect::CandidatePool;
use crate::effect::Effect;
use crate::effect::EffectKind;
use crate::effect::SelectionKind;
use crate::effect::TARGET_MONSTERS_ALL;
use crate::effect::Target;
use crate::effect::TargetRule;
use crate::game::GameState;
use crate::modifier::ModifierKind;
use crate::modifier::has_modifier;
use crate::modifier::modifier_clear;
use crate::modifier::modifier_stacks;
use crate::monsters::awakened_one;
use crate::monsters::darkling;
use crate::monsters::monster_half_dies;
use crate::potions::remove_potion;
use crate::types::Combat;
use crate::types::DeltaSign;
use crate::types::MonsterName;
use crate::types::PotionName;
use crate::types::RelicName;
use crate::utils::flush_effects_from_buf_to_queue_front;
use crate::utils::has_relic;
use crate::utils::resolve_health_fraction;

pub fn process_effect_death(id_target: Option<usize>, state: &mut GameState, with_leader: bool) {
    let id_target = id_target.expect("Death requires id_target");

    // Death is not re-entrant: a second pass would re-fire the on-death triggers
    if state.entities[id_target].dead {
        return;
    }

    // Character death: clear pending work, mark dead, signal game over
    if id_target == state.id_character {
        // Mark of the Bloom: nothing revives the Character
        let can_revive = !has_relic(&state.id_relics, RelicName::MarkOfTheBloom);

        // Fairy in a Bottle: consumed to revive by its own heal (doubled with Sacred Bark); checked before Lizard Tail
        if can_revive
            && let Some(id_potion) = state
                .id_potions
                .iter()
                .copied()
                .find(|&id| state.entities[id].potion_name == PotionName::Fairy)
        {
            remove_potion(&mut state.id_potions, id_potion);
            let EffectKind::HealthDelta { amount, .. } =
                state.entities[id_potion].potion_effect_templates[0].effect_kind
            else {
                unreachable!("Fairy in a Bottle revives through its HealthDelta");
            };
            let vitals = &mut state.entities[state.id_character].vitals;
            vitals.health =
                resolve_health_fraction(vitals.health_max, state.event.health_max_at_open, amount);
            return;
        }

        // Lizard Tail: once per run, survive at half max HP instead
        if can_revive
            && let Some(id_relic) = state.id_relics[RelicName::LizardTail as usize]
            && !state.entities[id_relic].relic_used_up
        {
            // Mark as used up
            state.entities[id_relic].relic_used_up = true;

            // Set HP to half-of-max
            let vitals = &mut state.entities[state.id_character].vitals;
            vitals.health = (vitals.health_max / 2).max(1);
            return;
        }

        // Mark Character as dead, zero its block, set `game_over` flag, and clear the queued work: effects, waiting Card plays, turn phases
        state.entities[state.id_character].dead = true;
        state.entities[state.id_character].vitals.block = 0;
        state.game_over = true;
        state.effect_queue.clear();
        state.card_play_queue.clear();
        state.phase_queue.clear();
        return;
    }

    // Monster-death path
    assert!(
        state.combat.active,
        "Monster death outside the Combat frame"
    );

    // A Monster its own rule spares goes half-dead instead: it keeps its slot, its turns and the combat going, at 0 HP with no block; a half-dead Monster's next Death is its last
    if !state.entities[id_target].monster_half_dead
        && monster_half_dies(&state.entities, id_target, &state.combat.id_monsters)
    {
        let monster = &mut state.entities[id_target];
        monster.monster_half_dead = true;
        monster.vitals.block = 0;

        // Its on-death triggers fire as at a death the other Monsters survive, behind everything queued
        state.effect_buf.clear();
        push_on_death_triggers(state, id_target);
        state.effect_queue.extend(state.effect_buf.drain(..));

        // The Awakened One's first form falls: at once the waiting Card plays are dropped, its debuffs, Curiosity and Unawakened go, and Rebirth is its move; Rebirth is set again behind everything queued
        if state.entities[id_target].monster_name == MonsterName::AwakenedOne {
            let effect_move_update_rebirth = (
                None,
                Effect {
                    effect_kind: EffectKind::MoveUpdate {
                        move_override: Some(awakened_one::IDX_MOVE_REBIRTH),
                    },
                    target: Some(Target::Direct(id_target)),
                },
            );
            state.effect_buf.push((
                None,
                Effect {
                    effect_kind: EffectKind::CardPlayQueueClear,
                    target: None,
                },
            ));
            state.effect_buf.push((
                None,
                Effect {
                    effect_kind: EffectKind::DebuffsClear,
                    target: Some(Target::Direct(id_target)),
                },
            ));
            for kind in [ModifierKind::Curiosity, ModifierKind::Unawakened] {
                state.effect_buf.push((
                    None,
                    Effect {
                        effect_kind: EffectKind::ModifierRemove {
                            modifier_kind: kind,
                        },
                        target: Some(Target::Direct(id_target)),
                    },
                ));
            }
            state.effect_buf.push(effect_move_update_rebirth);
            flush_effects_from_buf_to_queue_front(state);
            state.effect_queue.push_back(effect_move_update_rebirth);
        }

        // A Darkling falls: every Modifier goes and Count is its move at once; Count is set again behind everything queued, over the roll its own attack queued
        if state.entities[id_target].monster_name == MonsterName::Darkling {
            modifier_clear(&mut state.entities[id_target].modifiers);
            let effect_move_update_count = (
                None,
                Effect {
                    effect_kind: EffectKind::MoveUpdate {
                        move_override: Some(darkling::IDX_MOVE_COUNT),
                    },
                    target: Some(Target::Direct(id_target)),
                },
            );
            state.effect_queue.push_front(effect_move_update_count);
            state.effect_queue.push_back(effect_move_update_count);
        }
        return;
    }
    let Combat {
        id_monsters,
        id_card_pile_hand,
        id_card_pile_stasis,
        gold_stolen: gold_stolen_total,
        this_combat_monster_died,
        ..
    } = &mut state.combat;
    *this_combat_monster_died = true;
    let id_character = state.id_character;

    // Mark the Monster dead, half-dead no more, drop it from the roster, and check if combat continues
    let was_half_dead = state.entities[id_target].monster_half_dead;
    state.entities[id_target].dead = true;
    state.entities[id_target].monster_half_dead = false;
    let slot = id_monsters.iter().position(|slot| *slot == Some(id_target));
    if let Some(slot) = slot {
        id_monsters[slot] = None; // Clear from `id_monsters` Vec
    }

    // Calculate if there're any Monsters left; a half-dead one keeps the combat going
    let any_left = id_monsters.iter().any(|slot| slot.is_some());

    // Stolen gold is staged as its own reward item; claimed at reward screen; skips Golden Idol
    *gold_stolen_total += state.entities[id_target].monster_gold_stolen;
    state.entities[id_target].monster_gold_stolen = 0;

    if !any_left {
        // No waiting Card play starts after the last kill, unless another Monster's rule makes it (minions falling with their leader, half-dead Darklings with the last one standing): then the turn end's self-plays still play, and the play gate refuses the rest
        if !with_leader && !was_half_dead {
            state.card_play_queue.clear();
        }

        // The last kill ends the combat: no turn phase starts, and only the queued heals, block and damage resolve, Hand of Greed, Ritual Dagger and Beat of Death with them, and every queued routing still puts its Card in its pile
        state.phase_queue.clear();
        state.effect_queue.retain(|(_, e)| {
            matches!(
                e.effect_kind,
                EffectKind::HealthDelta { .. }
                    | EffectKind::LifestealHeal
                    | EffectKind::BlockGain { .. }
                    | EffectKind::DamageDeal { .. }
                    | EffectKind::DamagePhysical { .. }
                    | EffectKind::DamageFinisher { .. }
                    | EffectKind::DamageFlechettes { .. }
                    | EffectKind::PoisonTick { .. }
                    | EffectKind::HandOfGreedProc { .. }
                    | EffectKind::RitualDaggerProc { .. }
                    | EffectKind::BeatOfDeathProc
                    | EffectKind::CardPlayRelocate
            )
        });

        // The combat closes once that work and all it sets off have resolved
        state.phase_queue.push_back((
            None,
            Effect {
                effect_kind: EffectKind::CombatEnd {
                    escaped_character: false,
                },
                target: None,
            },
        ));
        return;
    }

    let target = &state.entities[id_target];

    // A leader's death drains its minions: survivors that are all Minions escape or die
    let drains_minions = !has_modifier(&target.modifiers, ModifierKind::Minion)
        && id_monsters
            .iter()
            .flatten()
            .all(|&id| has_modifier(&state.entities[id].modifiers, ModifierKind::Minion));
    let gremlins_flee = drains_minions && target.monster_name == MonsterName::GremlinLeader;
    let minions_fall = drains_minions && !gremlins_flee;

    // A leader other than the Gremlin Leader takes its minions down at once
    if minions_fall {
        for id_monster in id_monsters.iter() {
            if let Some(id) = *id_monster {
                state.effect_queue.push_front((
                    None,
                    Effect {
                        effect_kind: EffectKind::Death { with_leader: true },
                        target: Some(Target::Direct(id)),
                    },
                ));
            }
        }
    }

    // The last Darkling standing takes the half-dead ones down with it at once, in slot order; their on-death triggers wait at the back, where the last kill drops them
    if target.monster_name == MonsterName::Darkling && !was_half_dead {
        for &id_monster in id_monsters.iter().flatten().rev() {
            state.effect_queue.push_front((
                None,
                Effect {
                    effect_kind: EffectKind::Death { with_leader: false },
                    target: Some(Target::Direct(id_monster)),
                },
            ));
        }
    }

    // The other on-death effects, staged in order
    state.effect_buf.clear();

    // Stasis: the hostage comes back ahead of the Relics' effects; a death that ends the combat leaves it to the combat reset
    if let Some(slot) = slot
        && let Some(id_card) = id_card_pile_stasis[slot].take()
    {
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

    // Corpse Explosion, then the on-death Relics
    push_on_death_triggers(state, id_target);

    // Gremlin Leader: its gremlins flee last; minions escaping here don't skip rewards because of `RoomKind::CombatElite`
    if gremlins_flee {
        for id_monster in state.combat.id_monsters.iter() {
            if let Some(id) = *id_monster {
                state.effect_buf.push((
                    None,
                    Effect {
                        effect_kind: EffectKind::MonsterEscape,
                        target: Some(Target::Direct(id)),
                    },
                ));
            }
        }
    }

    // Awakened One: its Cultists flee its final death, its on-death triggers fire again behind them, and the waiting Card plays are dropped at once
    if state.entities[id_target].monster_name == MonsterName::AwakenedOne {
        for id_monster in state.combat.id_monsters.iter() {
            if let Some(id) = *id_monster
                && state.entities[id].monster_name == MonsterName::Cultist
            {
                state.effect_buf.push((
                    None,
                    Effect {
                        effect_kind: EffectKind::MonsterEscape,
                        target: Some(Target::Direct(id)),
                    },
                ));
            }
        }
        push_on_death_triggers(state, id_target);
        state.effect_queue.push_front((
            None,
            Effect {
                effect_kind: EffectKind::CardPlayQueueClear,
                target: None,
            },
        ));
    }

    // The survivor's Back Attack ends at once, and Surrounded ends behind the staged effects
    if has_modifier(
        &state.entities[id_character].modifiers,
        ModifierKind::Surrounded,
    ) {
        state.effect_queue.push_front((
            None,
            Effect {
                effect_kind: EffectKind::ModifierRemove {
                    modifier_kind: ModifierKind::BackAttack,
                },
                target: Some(Target::Resolve(TARGET_MONSTERS_ALL)),
            },
        ));
        state.effect_buf.push((
            None,
            Effect {
                effect_kind: EffectKind::ModifierRemove {
                    modifier_kind: ModifierKind::Surrounded,
                },
                target: Some(Target::Direct(id_character)),
            },
        ));
    }

    // The staged effects land behind everything queued; while minions fall with their leader, its death and theirs land them at once
    if minions_fall || with_leader {
        flush_effects_from_buf_to_queue_front(state);
    } else {
        state.effect_queue.extend(state.effect_buf.drain(..));
    }

    // Spore Cloud: the Character gains Vulnerable at once
    let modifiers = &state.entities[id_target].modifiers;
    if has_modifier(modifiers, ModifierKind::SporeCloud) {
        state.effect_queue.push_front((
            None,
            Effect {
                effect_kind: EffectKind::ModifierDelta {
                    modifier_kind: ModifierKind::Vulnerable,
                    stacks: modifier_stacks(modifiers, ModifierKind::SporeCloud),
                },
                target: Some(Target::Direct(id_character)),
            },
        ));
    }
}

// The on-death triggers of a death or half-death the other Monsters survive, staged in `effect_buf` from the dying Monster's Modifiers as they stand
fn push_on_death_triggers(state: &mut GameState, id_target: usize) {
    let target = &state.entities[id_target];

    // CorpseExplosion: max_health to every Monster but a half-dead one; no source scaling, no Envenom proc
    if has_modifier(&target.modifiers, ModifierKind::CorpseExplosion) {
        let damage = target.vitals.health_max.saturating_mul(
            modifier_stacks(&target.modifiers, ModifierKind::CorpseExplosion).max(0) as u16,
        );
        state.effect_buf.push((
            None,
            Effect {
                effect_kind: EffectKind::DamageDeal {
                    amount: damage,
                    lifesteal: false,
                },
                target: Some(Target::Resolve(TARGET_MONSTERS_ALL)),
            },
        ));
    }

    // The on-death Relics fire in pickup order
    let mut id_relics: Vec<usize> = state.id_relics.iter().flatten().copied().collect();
    id_relics.sort_unstable_by_key(|&id| state.entities[id].relic_seq);
    for id_relic in id_relics {
        match state.entities[id_relic].relic_name {
            // Gremlin Horn: a Monster's death or half-death grants 1 energy and draws 1
            RelicName::GremlinHorn => {
                state.effect_buf.push((
                    None,
                    Effect {
                        effect_kind: EffectKind::EnergyDelta {
                            sign: DeltaSign::Gain,
                            amount: 1,
                        },
                        target: None,
                    },
                ));
                state.effect_buf.push((
                    None,
                    Effect {
                        effect_kind: EffectKind::CardDraw { count: 1 },
                        target: None,
                    },
                ));
            }

            // The Specimen: the Character moves the dying Monster's Poison to a random Monster that isn't half-dead
            RelicName::TheSpecimen if has_modifier(&target.modifiers, ModifierKind::Poison) => {
                state.effect_buf.push((
                    Some(state.id_character),
                    Effect {
                        effect_kind: EffectKind::ModifierDelta {
                            modifier_kind: ModifierKind::Poison,
                            stacks: modifier_stacks(&target.modifiers, ModifierKind::Poison),
                        },
                        target: Some(Target::Resolve(TargetRule {
                            candidate_pool: CandidatePool::Monsters,
                            filters: &[],
                            selection_kind: SelectionKind::Random { count: 1 },
                        })),
                    },
                ));
            }
            _ => {}
        }
    }
}
