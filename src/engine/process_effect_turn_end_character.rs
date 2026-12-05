use crate::consts::ORICHALCUM_BLOCK;
use crate::effect::Amount;
use crate::effect::CandidatePool;
use crate::effect::CardPlay;
use crate::effect::DiscardSource;
use crate::effect::Effect;
use crate::effect::EffectKind;
use crate::effect::PlaySource;
use crate::effect::SelectionKind;
use crate::effect::Target;
use crate::effect::TargetRule;
use crate::effect::TurnEndCharacterStage;
use crate::effect::TurnMonstersStage;
use crate::effect::effect_from_template;
use crate::entity::CostOverride;
use crate::game::GameState;
use crate::modifier::ModifierKind;
use crate::modifier::PRIORITY_DEFAULT;
use crate::modifier::has_modifier;
use crate::modifier::modifier_set_not_new;
use crate::modifier::modifier_stacks;
use crate::types::CardName;
use crate::types::Combat;
use crate::types::CostScope;
use crate::types::DeltaSign;
use crate::types::RelicName;
use crate::utils::flush_effects_from_buf_to_queue_front;
use crate::utils::get_card_effective_cost;
use crate::utils::has_relic;
use crate::utils::hook_order;
use crate::utils::shuffle;

// The Character's turn ends in stages: its Relics and Plated Armor now, then each self-playing Card as a waiting play; the per-turn cost resets and its other Modifiers wait behind all of it, and the exhausts and discards behind those
pub fn process_effect_turn_end_character(state: &mut GameState, stage: TurnEndCharacterStage) {
    assert!(
        state.combat.active,
        "process_effect_turn_end_character outside the Combat frame"
    );

    match stage {
        TurnEndCharacterStage::FirstPass => {
            // An early turn end raised inside the turn end runs this pass again: its Relics, Plated Armor and the self-play scan, and nothing else
            let rerun = state.combat.turn_end_started;

            // The Character's turn is ending
            state.combat.turn_end_started = true;
            state.combat.turn_end_pending = false;

            let Combat {
                id_card_pile_hand,
                id_card_pile_draw,
                energy,
                ..
            } = &state.combat;

            // Clear effect buffer. The Relic and Plated Armor effects below go through effect_buf so they resolve in order
            state.effect_buf.clear();

            // What the turn applied stops being new before Doubt and Shame land; the first Monster turn start re-clears all but Weak and Frail
            if !rerun {
                modifier_set_not_new(&mut state.entities[state.id_character].modifiers);
            }

            // Orichalcum: Character gains 6 block if it has none, ahead of the other turn-end Relics
            if state.entities[state.id_character].vitals.block == 0
                && has_relic(&state.id_relics, RelicName::Orichalcum)
            {
                state.effect_buf.push((
                    None,
                    Effect {
                        effect_kind: EffectKind::BlockGain {
                            amount: ORICHALCUM_BLOCK,
                        },
                        target: Some(Target::Direct(state.id_character)),
                    },
                ));
            }

            // Turn-end Relic effects, in pickup order (Stone Calendar's damage, Nilry's Codex discover)
            let mut id_relics: Vec<usize> = state.id_relics.iter().flatten().copied().collect();
            id_relics.sort_unstable_by_key(|&id| state.entities[id].relic_seq);

            for id_relic in id_relics {
                let relic = &state.entities[id_relic];

                // Stone Calendar: fires once, at the end of the turn its counter reaches the reset threshold (turn 7)
                if relic.relic_name == RelicName::StoneCalendar
                    && relic.relic_counter == relic.relic_counter_reset
                {
                    for &effect_template in relic.relic_effect_templates_counter {
                        state
                            .effect_buf
                            .push((Some(id_relic), effect_from_template(effect_template)));
                    }
                }
                for &effect_template in relic.relic_effect_templates_turn_end {
                    state
                        .effect_buf
                        .push((Some(id_relic), effect_from_template(effect_template)));
                }
            }

            let mods_char = &state.entities[state.id_character].modifiers;

            // Plated Armor: gain block equal to stacks
            if has_modifier(mods_char, ModifierKind::PlatedArmor) {
                let stacks = modifier_stacks(mods_char, ModifierKind::PlatedArmor);
                state.effect_buf.push((
                    Some(state.id_character),
                    Effect {
                        effect_kind: EffectKind::BlockGain {
                            amount: stacks as u16,
                        },
                        target: Some(Target::Direct(state.id_character)),
                    },
                ));
            }

            // Burn / Decay / Regret / Doubt / Shame play themselves out of hand, each once everything queued before it has resolved
            let hand_size = id_card_pile_hand.len() as u16;
            let mut card_played_itself = false;
            for &id_card in id_card_pile_hand.iter() {
                if matches!(
                    state.entities[id_card].card_name,
                    CardName::Burn
                        | CardName::Decay
                        | CardName::Regret
                        | CardName::Doubt
                        | CardName::Shame
                ) {
                    card_played_itself = true;
                    state.card_play_queue.push_back(CardPlay {
                        id_card,
                        id_target: None,
                        play_source: PlaySource::TurnEnd { hand_size },
                        energy: energy.energy_current,
                        cost_effective: get_card_effective_cost(
                            &state.entities[id_card],
                            energy.energy_current,
                        ),
                        draw_pile_size: id_card_pile_draw.len() as u16,
                    });
                }
            }

            if !rerun {
                // Unceasing Top: the turn end's rest draws 1 into an empty hand unless a Card played itself out of hand
                if has_relic(&state.id_relics, RelicName::UnceasingTop) && !card_played_itself {
                    state.phase_queue.push_back((
                        None,
                        Effect {
                            effect_kind: EffectKind::UnceasingTopDraw,
                            target: None,
                        },
                    ));
                }

                // The end-of-turn Modifiers and the discard wait for the Cards above and all they set off
                state.phase_queue.push_back((
                    None,
                    Effect {
                        effect_kind: EffectKind::TurnEndCharacter {
                            stage: TurnEndCharacterStage::Landing,
                        },
                        target: None,
                    },
                ));
            }

            flush_effects_from_buf_to_queue_front(state);
        }

        TurnEndCharacterStage::Landing => {
            let Combat {
                id_card_pile_hand,
                id_card_pile_draw,
                id_card_pile_discard,
                bombs,
                ..
            } = &state.combat;

            // Per-turn Card cost overrides clear in the hand and the draw and discard piles, ahead of every hook below; exhausted and Stasis-held Cards keep theirs
            for &id_card in id_card_pile_hand
                .iter()
                .chain(id_card_pile_draw.iter())
                .chain(id_card_pile_discard.iter())
            {
                let card = &mut state.entities[id_card];
                if matches!(
                    card.card_cost_override,
                    Some(CostOverride {
                        scope: CostScope::Turn,
                        ..
                    })
                ) {
                    card.card_cost_override = None;
                }
            }

            let mods_char = &state.entities[state.id_character].modifiers;

            // Regeneration: heal `stacks`, then decrement by 1 (removed at 0); ahead of every other Modifier
            if has_modifier(mods_char, ModifierKind::Regeneration) {
                let stacks = modifier_stacks(mods_char, ModifierKind::Regeneration);
                state.effect_queue.push_back((
                    None,
                    Effect {
                        effect_kind: EffectKind::HealthDelta {
                            sign: DeltaSign::Gain,
                            amount: Amount::Absolute(stacks.max(0) as u16),
                        },
                        target: Some(Target::Direct(state.id_character)),
                    },
                ));
                state.effect_queue.push_back((
                    None,
                    Effect {
                        effect_kind: EffectKind::ModifierDelta {
                            modifier_kind: ModifierKind::Regeneration,
                            stacks: -1,
                        },
                        target: Some(Target::Direct(state.id_character)),
                    },
                ));
            }

            // The other end-of-turn hooks fire by priority, then by stamp; each Bomb is its own hook
            let mut hooks = Vec::new();

            // Retain: select up to `stacks` Cards to keep through the end-of-turn discard
            if has_modifier(mods_char, ModifierKind::Retain)
                && !id_card_pile_hand.is_empty()
                // Runic Pyramid: keeps the whole hand
                && !has_relic(&state.id_relics, RelicName::RunicPyramid)
            {
                let stacks = modifier_stacks(mods_char, ModifierKind::Retain);
                hooks.push((
                    hook_order(mods_char, ModifierKind::Retain),
                    (
                        None,
                        Effect {
                            effect_kind: EffectKind::CardRetain,
                            target: Some(Target::Resolve(TargetRule {
                                candidate_pool: CandidatePool::CardPileHand,
                                filters: &[],
                                selection_kind: SelectionKind::InputUpTo {
                                    count: stacks.max(0) as u16,
                                },
                            })),
                        },
                    ),
                ));
            }

            // Ritual: gain `stacks` Strength each turn end; a Monster's Ritual gains at the round end instead
            if has_modifier(mods_char, ModifierKind::Ritual) {
                let stacks = modifier_stacks(mods_char, ModifierKind::Ritual);
                hooks.push((
                    hook_order(mods_char, ModifierKind::Ritual),
                    (
                        None,
                        Effect {
                            effect_kind: EffectKind::ModifierDelta {
                                modifier_kind: ModifierKind::Strength,
                                stacks,
                            },
                            target: Some(Target::Direct(state.id_character)),
                        },
                    ),
                ));
            }

            // Wraith Form: lose `stacks` Dexterity each turn end
            if has_modifier(mods_char, ModifierKind::WraithForm) {
                let stacks = modifier_stacks(mods_char, ModifierKind::WraithForm);
                hooks.push((
                    hook_order(mods_char, ModifierKind::WraithForm),
                    (
                        None,
                        Effect {
                            effect_kind: EffectKind::ModifierDelta {
                                modifier_kind: ModifierKind::Dexterity,
                                stacks: -stacks,
                            },
                            target: Some(Target::Direct(state.id_character)),
                        },
                    ),
                ));
            }

            // Lose{Strength,Dexterity}: the borrowed stacks leave at turn end
            for (mod_kind, mod_kind_lose) in [
                (ModifierKind::Strength, ModifierKind::LoseStrength),
                (ModifierKind::Dexterity, ModifierKind::LoseDexterity),
            ] {
                if has_modifier(mods_char, mod_kind_lose) {
                    let stacks = modifier_stacks(mods_char, mod_kind_lose);
                    hooks.push((
                        hook_order(mods_char, mod_kind_lose),
                        (
                            None,
                            Effect {
                                effect_kind: EffectKind::ModifierDelta {
                                    modifier_kind: mod_kind,
                                    stacks: -stacks,
                                },
                                target: Some(Target::Direct(state.id_character)),
                            },
                        ),
                    ));
                    hooks.push((
                        hook_order(mods_char, mod_kind_lose),
                        (
                            None,
                            Effect {
                                effect_kind: EffectKind::ModifierRemove {
                                    modifier_kind: mod_kind_lose,
                                },
                                target: Some(Target::Direct(state.id_character)),
                            },
                        ),
                    ));
                }
            }

            // Queue `EffectKind::ModifierRemove`s for Modifiers that clear at end of turn
            for mod_kind in [
                ModifierKind::Burst,
                ModifierKind::NoDraw,
                ModifierKind::Entangled,
            ] {
                if has_modifier(mods_char, mod_kind) {
                    hooks.push((
                        hook_order(mods_char, mod_kind),
                        (
                            None,
                            Effect {
                                effect_kind: EffectKind::ModifierRemove {
                                    modifier_kind: mod_kind,
                                },
                                target: Some(Target::Direct(state.id_character)),
                            },
                        ),
                    ));
                }
            }

            // Each Bomb counts down and detonates at its own stamp; one stamped after Retain still shows its old fuse at the selection
            for &(_, _, seq) in bombs.iter() {
                hooks.push((
                    (PRIORITY_DEFAULT, seq),
                    (
                        None,
                        Effect {
                            effect_kind: EffectKind::BombTick { seq },
                            target: None,
                        },
                    ),
                ));
            }

            // Constricted: an unscaled hit of its stacks with no source, so Torii, Thorns and Plated Armor ignore it; its priority puts it last
            if has_modifier(mods_char, ModifierKind::Constricted) {
                let stacks = modifier_stacks(mods_char, ModifierKind::Constricted);
                hooks.push((
                    hook_order(mods_char, ModifierKind::Constricted),
                    (
                        None,
                        Effect {
                            effect_kind: EffectKind::DamageDeal {
                                amount: stacks as u16,
                                lifesteal: false,
                            },
                            target: Some(Target::Direct(state.id_character)),
                        },
                    ),
                ));
            }

            // A stable sort keeps each hook's own effects in order
            hooks.sort_by_key(|&(order, _)| order);
            state
                .effect_queue
                .extend(hooks.into_iter().map(|(_, effect)| effect));

            // The exhausts and discards read the hand once the hooks and what they set off at the front have resolved
            state.effect_queue.push_back((
                None,
                Effect {
                    effect_kind: EffectKind::TurnEndCharacter {
                        stage: TurnEndCharacterStage::Discard,
                    },
                    target: None,
                },
            ));

            // The Monster turns start as an ordinary effect behind the exhausts and discards (Dead Branch's Card), not a phase: what is queued before it runs lands ahead of them, what is queued after lands behind
            state.effect_queue.push_back((
                None,
                Effect {
                    effect_kind: EffectKind::TurnMonsters {
                        stage: TurnMonstersStage::TurnStarts,
                    },
                    target: None,
                },
            ));
        }

        // The hand as the hooks left it, the Cards Centennial Puzzle drew from Constricted's tick included
        TurnEndCharacterStage::Discard => {
            let Combat {
                id_card_pile_hand, ..
            } = &state.combat;
            state.effect_buf.clear();

            // Ethereal Cards exhaust first, in random order, each spending its free play
            let mut id_ethereal: Vec<usize> = id_card_pile_hand
                .iter()
                .copied()
                .filter(|&id| state.entities[id].card_ethereal)
                .collect();
            shuffle(&mut id_ethereal, &mut state.rng);
            for id_card in id_ethereal {
                state.effect_buf.push((
                    None,
                    Effect {
                        effect_kind: EffectKind::CardExhaust,
                        target: Some(Target::Direct(id_card)),
                    },
                ));
                state.effect_buf.push((
                    None,
                    Effect {
                        effect_kind: EffectKind::CardFreePlaySpend,
                        target: Some(Target::Direct(id_card)),
                    },
                ));
            }

            // The rest leave from the right, so the leftmost ends on top of the discard pile; Runic Pyramid keeps them
            if !has_relic(&state.id_relics, RelicName::RunicPyramid) {
                for &id_card in id_card_pile_hand.iter().rev() {
                    if state.entities[id_card].card_ethereal {
                        continue;
                    }
                    state.effect_buf.push((
                        None,
                        Effect {
                            effect_kind: EffectKind::CardDiscard {
                                source: DiscardSource::EndOfTurn,
                            },
                            target: Some(Target::Direct(id_card)),
                        },
                    ));
                }
            }

            // Ahead of the Monster turns and of what the hooks queued behind them (Gremlin Horn's draw)
            flush_effects_from_buf_to_queue_front(state);
        }
    }
}
