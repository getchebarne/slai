use rand::Rng;

use crate::consts::BURN_DAMAGE;
use crate::consts::BURN_DAMAGE_UPGRADED;
use crate::consts::CHEMICAL_X_REPEATS;
use crate::consts::DECAY_DAMAGE;
use crate::consts::MAX_SIZE_CARD_PILE_HAND;
use crate::consts::PANACHE_PLAYS;
use crate::effect::Amount;
use crate::effect::CardPlay;
use crate::effect::Effect;
use crate::effect::EffectKind;
use crate::effect::PlaySource;
use crate::effect::ScaledAt;
use crate::effect::TARGET_MONSTERS_ALL;
use crate::effect::Target;
use crate::effect::effect_from_template;
use crate::entity::CardCostKind;
use crate::entity::Entity;
use crate::game::GameState;
use crate::modifier::ModifierKind;
use crate::modifier::has_modifier;
use crate::modifier::modifier_stacks;
use crate::relics::trigger_relic_counter;
use crate::types::CardKind;
use crate::types::CardName;
use crate::types::CardPile;
use crate::types::Combat;
use crate::types::CostScope;
use crate::types::DeltaSign;
use crate::types::RelicName;
use crate::utils::detach_card;
use crate::utils::entity_requires_target;
use crate::utils::flush_effects_from_buf_to_queue_front;
use crate::utils::get_card_effective_cost;
use crate::utils::has_relic;
use crate::utils::is_play_restriction_satisfied;
use crate::utils::play_cap_reached;
use crate::utils::push_entity;
use crate::utils::wrist_blade_bonus;

// Starts the next waiting Card play; a replay plays the Card, or Necronomicon's copy of it, where it lies
pub fn process_card_play(state: &mut GameState, card_play: CardPlay) {
    let CardPlay {
        id_card,
        id_target,
        play_source,
        energy,
        cost_effective,
        draw_pile_size,
    } = card_play;

    assert!(
        state.combat.active,
        "process_card_play outside the Combat frame"
    );

    // A Card playing itself out of hand at the turn end leaves the hand, resolves its effect, then goes to its pile; no play hook fires
    if let PlaySource::TurnEnd { hand_size } = play_source {
        detach_card(&mut state.combat, id_card);
        let card = &state.entities[id_card];
        let kind = match card.card_name {
            CardName::Burn => EffectKind::DamageDeal {
                amount: if card.card_upgraded {
                    BURN_DAMAGE_UPGRADED
                } else {
                    BURN_DAMAGE
                },
                lifesteal: false,
            },
            CardName::Decay => EffectKind::DamageDeal {
                amount: DECAY_DAMAGE,
                lifesteal: false,
            },
            CardName::Regret => EffectKind::HealthDelta {
                sign: DeltaSign::Loss,
                amount: Amount::Absolute(hand_size),
            },
            CardName::Doubt => EffectKind::ModifierDelta {
                modifier_kind: ModifierKind::Weak,
                stacks: 1,
            },
            CardName::Shame => EffectKind::ModifierDelta {
                modifier_kind: ModifierKind::Frail,
                stacks: 1,
            },
            name => unreachable!("{name:?} never plays itself at the turn end"),
        };
        state.effect_buf.clear();
        state.effect_buf.push((
            None,
            Effect {
                effect_kind: kind,
                target: Some(Target::Direct(state.id_character)),
            },
        ));
        state.effect_buf.push((
            None,
            Effect {
                effect_kind: EffectKind::CardPlayRelocate,
                target: Some(Target::Direct(id_card)),
            },
        ));
        flush_effects_from_buf_to_queue_front(state);
        return;
    }

    // Thinking Ahead puts back only if the hand held a Card as it was played, itself included;
    // Setup and Forethought check at the selection, and nothing refills the hand before it: same result
    let hand_nonempty_at_start = !state.combat.id_card_pile_hand.is_empty();

    // A Card's reshuffle (Deep Breath) happens only if the discard pile held Cards as it was played
    let discard_nonempty_at_start = !state.combat.id_card_pile_discard.is_empty();

    // A hand play leaves the hand up front; the Card stays pile-less until relocated
    if play_source == PlaySource::Hand {
        detach_card(&mut state.combat, id_card);
    }

    // A play from the hand or the draw pile spends free-to-play-once, whether or not it goes ahead; a replay never does
    let replay = matches!(
        play_source,
        PlaySource::Replay | PlaySource::ReplayCopy { .. }
    );
    if !replay {
        state.entities[id_card].card_free_to_play_once = false;
    }

    let Combat {
        id_card_pile_hand,
        id_card_pile_draw,
        id_monsters,
        id_monster_selected,
        this_turn_attacks,
        this_turn_cards_played,
        orange_pellets_played_attack,
        orange_pellets_played_skill,
        orange_pellets_played_power,
        turn_ended,
        panache_countdown,
        ..
    } = &mut state.combat;

    // Read-only here: copied out so the body below can borrow the whole state
    let id_character = state.id_character;
    let card = state.entities[id_card];

    // The Card's selected-Monster effects resolve against this play's target
    *id_monster_selected = id_target;

    // Draw-top plays and replays are re-gated when served; a Card needing a target is refused once its target has left the roster, and none plays once the turn has ended or every Monster is gone
    let target_gone = entity_requires_target(&card)
        && id_target.is_some_and(|id| !id_monsters.contains(&Some(id)));
    let monsters_gone = id_monsters.iter().all(Option::is_none);
    let entangled = has_modifier(
        &state.entities[id_character].modifiers,
        ModifierKind::Entangled,
    );
    let playable = is_play_restriction_satisfied(
        card.card_play_restriction,
        card.card_kind,
        id_card_pile_draw,
        &state.entities,
        &state.id_relics,
    ) && !(entangled && card.card_kind == CardKind::Attack)
        && !target_gone
        && !monsters_gone
        && !*turn_ended
        && !play_cap_reached(
            id_card_pile_hand,
            &state.entities,
            &state.id_relics,
            *this_turn_cards_played,
        );
    if !playable {
        match play_source {
            PlaySource::Hand => unreachable!("a hand play is legal when served"),

            // Routed to its pile untriggered
            PlaySource::DrawTop => state.effect_queue.push_front((
                None,
                Effect {
                    effect_kind: EffectKind::CardPlayRelocate,
                    target: Some(Target::Direct(id_card)),
                },
            )),

            // The replay fizzles: no counters, no hooks
            PlaySource::Replay | PlaySource::ReplayCopy { .. } => {}

            PlaySource::TurnEnd { .. } => unreachable!("a turn-end play starts before the gate"),
        }
        return;
    }

    // Increase this-turn-played-Cards counter
    *this_turn_cards_played = this_turn_cards_played.saturating_add(1);

    // Pocketwatch and Velvet Choker count the turn's plays; the play cap stops Velvet Choker's at 6
    for name in [RelicName::Pocketwatch, RelicName::VelvetChoker] {
        if let Some(id) = state.id_relics[name as usize] {
            state.entities[id].relic_counter += 1;
        }
    }

    if card.card_kind == CardKind::Attack {
        // Increase this-turn-played-attacks counter
        *this_turn_attacks = this_turn_attacks.saturating_add(1);
    }

    // A Card needing a target whose target went half-dead, or that has none, is counted and does nothing more: no hook, no effect, no relocation, so a draw-top Card ends in no pile
    if entity_requires_target(&card)
        && id_target.is_none_or(|id| state.entities[id].monster_half_dead)
    {
        assert!(
            play_source != PlaySource::Hand,
            "a hand play never meets a half-dead target"
        );
        return;
    }

    // On-power play triggers
    let mut urn_heal = false;
    let mut id_mummified = None;
    if card.card_kind == CardKind::Power {
        // Bird-Faced Urn: playing a Power heals 2
        urn_heal = has_relic(&state.id_relics, RelicName::BirdFacedUrn);

        // Mummified Hand: roll a random still-costed hand Card to make free this turn
        if has_relic(&state.id_relics, RelicName::MummifiedHand) {
            id_mummified = roll_costed_hand_card(
                &*id_card_pile_hand,
                &state.entities,
                &mut state.rng,
                id_card,
                energy,
            );
        }
    }

    // Clear effect buffer — prepare it to be filled
    state.effect_buf.clear();

    // Mummified Hand's cut resolves first, so a replay of this play rolls another Card
    if let Some(id_mummified) = id_mummified {
        state.effect_buf.push((
            None,
            Effect {
                effect_kind: EffectKind::SetCostOverride {
                    amount: 0,
                    only_reduce: false,
                    random: false,
                    scope: CostScope::Turn,
                },
                target: Some(Target::Direct(id_mummified)),
            },
        ));
    }

    // Energy loss: only a hand play pays the cost its play carries
    if play_source == PlaySource::Hand {
        state.effect_buf.push((
            None,
            Effect {
                effect_kind: EffectKind::EnergyDelta {
                    sign: DeltaSign::Loss,
                    amount: cost_effective,
                },
                target: None,
            },
        ));
    }

    // Pain: each copy in hand bleeds 1 HP on any other Card play
    for idx in 0..id_card_pile_hand.len() {
        if state.entities[id_card_pile_hand[idx]].card_name == CardName::Pain {
            state.effect_buf.push((
                None,
                Effect {
                    effect_kind: EffectKind::HealthDelta {
                        sign: DeltaSign::Loss,
                        amount: Amount::Absolute(1),
                    },
                    target: Some(Target::Direct(id_character)),
                },
            ));
        }
    }

    // Enrage (enemy): a played Skill grants Strength ahead of the Skill's effects, behind Pain
    if card.card_kind == CardKind::Skill {
        for id_monster in id_monsters.iter().flatten().copied() {
            let mods_monster = &state.entities[id_monster].modifiers;
            if has_modifier(mods_monster, ModifierKind::Enrage) {
                let stacks = modifier_stacks(mods_monster, ModifierKind::Enrage);
                state.effect_buf.push((
                    Some(id_monster),
                    Effect {
                        effect_kind: EffectKind::ModifierDelta {
                            modifier_kind: ModifierKind::Strength,
                            stacks,
                        },
                        target: Some(Target::Direct(id_monster)),
                    },
                ));
            }
        }
    }

    // Bird-Faced Urn's heal also runs ahead of the Card's effects, behind Pain
    if urn_heal {
        state.effect_buf.push((
            None,
            Effect {
                effect_kind: EffectKind::HealthDelta {
                    sign: DeltaSign::Gain,
                    amount: Amount::Absolute(2),
                },
                target: Some(Target::Direct(id_character)),
            },
        ));
    }

    // Blue Candle / Medical Kit: a Relic-enabled play exhausts the Card for the rest of combat
    if card.card_kind == CardKind::Curse && has_relic(&state.id_relics, RelicName::BlueCandle) {
        state.entities[id_card].card_exhaust = true;
    } else if card.card_kind == CardKind::Status
        && has_relic(&state.id_relics, RelicName::MedicalKit)
    {
        state.entities[id_card].card_exhaust = true;
    }

    // Necronomicon: the first Attack costing 2+ each turn is played twice
    let necronomicon = if !replay
        && card.card_kind == CardKind::Attack
        && cost_effective >= 2
        && let Some(id) = state.id_relics[RelicName::Necronomicon as usize]
        && state.entities[id].relic_counter == 0
    {
        state.entities[id].relic_counter = 1;
        true
    } else {
        false
    };

    let mods_char = &state.entities[id_character].modifiers;

    // Burst (skill-only) doubles; X-cost multiplies by X; they stack multiplicatively
    // X-cost reads `energy`, the X fixed when the play was queued
    let mul = match card.card_cost_kind {
        CardCostKind::XCost { offset } => {
            let x = (energy as i16 + offset as i16).max(0) as usize;

            // Chemical X: X+2 on effect reps; energy paid is unchanged
            if has_relic(&state.id_relics, RelicName::ChemicalX) {
                x + CHEMICAL_X_REPEATS
            } else {
                x
            }
        }
        _ => 1,
    };
    let burst = !replay
        && has_modifier(mods_char, ModifierKind::Burst)
        && card.card_kind == CardKind::Skill;

    // DuplicateNextCardPlay replays any Card kind; additive with Burst
    let stacks_duplication = modifier_stacks(mods_char, ModifierKind::DuplicateNextCardPlay);
    let duplication = !replay && stacks_duplication > 0;

    // Burst and Duplication spend their stack before the Card's effects resolve
    if burst {
        state.effect_buf.push((
            Some(id_character),
            Effect {
                effect_kind: EffectKind::ModifierDelta {
                    modifier_kind: ModifierKind::Burst,
                    stacks: -1,
                },
                target: Some(Target::Direct(id_character)),
            },
        ));
    }
    if duplication {
        state.effect_buf.push((
            Some(id_character),
            Effect {
                effect_kind: EffectKind::ModifierDelta {
                    modifier_kind: ModifierKind::DuplicateNextCardPlay,
                    stacks: -1,
                },
                target: Some(Target::Direct(id_character)),
            },
        ));
    }

    // Wrist Blade: attacks that cost 0 deal +4 per hit
    let bonus_wrist_blade = wrist_blade_bonus(&card, cost_effective, &state.id_relics);

    // X-cost repeats the effects inside the one play
    let mut effects_x_cost = Vec::new();
    for &effect_template in
        card.card_effect_templates_play[..card.card_effect_templates_play_len as usize].iter()
    {
        if matches!(
            effect_template.effect_kind,
            EffectKind::CardSetupSelect { .. }
        ) && !hand_nonempty_at_start
        {
            continue;
        }
        if matches!(
            effect_template.effect_kind,
            EffectKind::ShuffleCardPileDiscardIntoCardPileDraw
        ) {
            if !discard_nonempty_at_start {
                continue;
            }

            // A Card's reshuffle fires its Relic hooks first
            state.effect_buf.push((
                None,
                Effect {
                    effect_kind: EffectKind::ShuffleRelicHooks,
                    target: None,
                },
            ));
        }
        let mut effect = effect_from_template(effect_template);
        let mut id_source = Some(id_card);

        // A Necronomicon copy's changes to itself land on its original: Glass Knife's decay and Ritual Dagger's growth
        if let PlaySource::ReplayCopy { id_card_original } = play_source {
            match effect.effect_kind {
                EffectKind::GlassKnifeDecay { .. } => {
                    effect.target = Some(Target::Direct(id_card_original))
                }
                EffectKind::RitualDaggerProc { .. } => id_source = Some(id_card_original),
                _ => {}
            }
        }

        // Mind Blast hits for the draw pile's size its CardPlay carries
        if matches!(effect.effect_kind, EffectKind::DamageMindBlast) {
            effect.effect_kind = EffectKind::DamagePhysical {
                amount: draw_pile_size,
                instances: 1,
                lifesteal: false,
                if_poisoned: false,
                block_from_hit: false,
                scaled_at: ScaledAt::Now,
            };
        }

        // Add Wrist Blade bonus to every hit of the Card's damage
        match &mut effect.effect_kind {
            EffectKind::DamagePhysical { amount, .. } => *amount += bonus_wrist_blade,
            EffectKind::DamageFinisher { damage }
            | EffectKind::DamageFlechettes { damage }
            | EffectKind::HeelHookProc { damage }
            | EffectKind::SkewerProc { damage } => *damage += bonus_wrist_blade,
            _ => {}
        }

        // An X-cost Card's Modifier changes and created Cards wait for the end of the buffer
        let buf = match (card.card_cost_kind, effect.effect_kind) {
            (
                CardCostKind::XCost { .. },
                EffectKind::ModifierDelta { .. } | EffectKind::CardAddRandom { .. },
            ) => &mut effects_x_cost,
            _ => &mut state.effect_buf,
        };

        // `EffectKind::ModifierDelta` scales its stacks into a single application whatever X is (e.g., Malaise)
        if let EffectKind::ModifierDelta { stacks, .. } = &mut effect.effect_kind {
            *stacks *= mul as i16;
            buf.push((id_source, effect));
            continue;
        }
        for _ in 0..mul {
            buf.push((id_source, effect));
        }
    }

    // After Image: gain `stacks` block on Card play
    if has_modifier(mods_char, ModifierKind::AfterImage) {
        let stacks = modifier_stacks(mods_char, ModifierKind::AfterImage);
        state.effect_buf.push((
            Some(id_character),
            Effect {
                effect_kind: EffectKind::BlockGain {
                    amount: stacks as u16,
                },
                target: Some(Target::Direct(id_character)),
            },
        ));
    }

    // Panache: every 5th Card played while active hits all enemies for `stacks`; the sweep lands behind After Image
    if has_modifier(mods_char, ModifierKind::Panache) {
        *panache_countdown -= 1;
        if *panache_countdown == 0 {
            *panache_countdown = PANACHE_PLAYS;
            let stacks = modifier_stacks(mods_char, ModifierKind::Panache);
            state.effect_buf.push((
                None,
                Effect {
                    effect_kind: EffectKind::DamageDeal {
                        amount: stacks.max(0) as u16,
                        lifesteal: false,
                    },
                    target: Some(Target::Resolve(TARGET_MONSTERS_ALL)),
                },
            ));
        }
    }

    // A spent DuplicateNextCardPlay stays at 0 stacks until the Card's effects have resolved, `effects_x_cost` excepted
    if duplication && stacks_duplication == 1 {
        state.effect_buf.push((
            None,
            Effect {
                effect_kind: EffectKind::ModifierRemove {
                    modifier_kind: ModifierKind::DuplicateNextCardPlay,
                },
                target: Some(Target::Direct(id_character)),
            },
        ));
    }

    // Vigor
    if card.card_kind == CardKind::Attack && has_modifier(mods_char, ModifierKind::Vigor) {
        state.effect_buf.push((
            None,
            Effect {
                effect_kind: EffectKind::ModifierRemove {
                    modifier_kind: ModifierKind::Vigor,
                },
                target: Some(Target::Direct(id_character)),
            },
        ));
    }

    // Pen Nib: the doubled Attack spends the charge
    if card.card_kind == CardKind::Attack && has_modifier(mods_char, ModifierKind::PenNib) {
        state.effect_buf.push((
            None,
            Effect {
                effect_kind: EffectKind::ModifierRemove {
                    modifier_kind: ModifierKind::PenNib,
                },
                target: Some(Target::Direct(id_character)),
            },
        ));
    }

    // Hex: playing a non-Attack shuffles Dazed into the draw pile
    if card.card_kind != CardKind::Attack && has_modifier(mods_char, ModifierKind::Hex) {
        let stacks = modifier_stacks(mods_char, ModifierKind::Hex);
        state.effect_buf.push((
            None,
            Effect {
                effect_kind: EffectKind::CardAdd {
                    card_name: CardName::Dazed,
                    card_pile: CardPile::Draw,
                    count: stacks.max(0) as u16,
                    upgraded: false,
                },
                target: None,
            },
        ));
    }

    // On-use Relics count the play behind the Character's Modifier hooks, in pickup order
    let mut id_relics: Vec<usize> = state.id_relics.iter().flatten().copied().collect();
    id_relics.sort_unstable_by_key(|&id| state.entities[id].relic_seq);
    for id_relic in id_relics {
        match (state.entities[id_relic].relic_name, card.card_kind) {
            // Kunai, Shuriken, Ornamental Fan and Nunchaku count Attacks, Letter Opener Skills, Ink Bottle every Card
            (
                RelicName::Kunai
                | RelicName::Shuriken
                | RelicName::OrnamentalFan
                | RelicName::Nunchaku,
                CardKind::Attack,
            )
            | (RelicName::LetterOpener, CardKind::Skill)
            | (RelicName::InkBottle, _) => {
                if trigger_relic_counter(&mut state.entities[id_relic]) {
                    for &effect_template in state.entities[id_relic].relic_effect_templates_counter
                    {
                        state
                            .effect_buf
                            .push((Some(id_relic), effect_from_template(effect_template)));
                    }
                }
            }

            // Art of War: an Attack used this turn latches the counter, and next turn gives no energy
            (RelicName::ArtOfWar, CardKind::Attack) => state.entities[id_relic].relic_counter = 1,

            // Pen Nib: every 10th Attack is doubled; the 9th primes the charge, the 10th starts the count over
            (RelicName::PenNib, CardKind::Attack) => {
                let relic = &mut state.entities[id_relic];
                if !trigger_relic_counter(relic)
                    && relic.relic_counter == relic.relic_counter_reset - 1
                {
                    state.effect_buf.push((
                        None,
                        Effect {
                            effect_kind: EffectKind::ModifierDelta {
                                modifier_kind: ModifierKind::PenNib,
                                stacks: 1,
                            },
                            target: Some(Target::Direct(id_character)),
                        },
                    ));
                }
            }

            // Blue Candle: a played Curse costs 1 HP
            (RelicName::BlueCandle, CardKind::Curse) => state.effect_buf.push((
                None,
                Effect {
                    effect_kind: EffectKind::HealthDelta {
                        sign: DeltaSign::Loss,
                        amount: Amount::Absolute(1),
                    },
                    target: Some(Target::Direct(id_character)),
                },
            )),

            // Orange Pellets: Attack + Skill + Power in one turn sweeps all debuffs
            (RelicName::OrangePellets, _) => orange_pellets_track_and_sweep(
                orange_pellets_played_attack,
                orange_pellets_played_skill,
                orange_pellets_played_power,
                &mut state.effect_buf,
                card.card_kind,
                id_character,
            ),
            _ => {}
        }
    }

    // Sharp Hide (enemy)
    if card.card_kind == CardKind::Attack {
        for id_monster in id_monsters.iter().flatten().copied() {
            let monster_modifiers = &state.entities[id_monster].modifiers;
            if has_modifier(monster_modifiers, ModifierKind::SharpHide) {
                let stacks = modifier_stacks(monster_modifiers, ModifierKind::SharpHide);
                state.effect_buf.push((
                    None,
                    Effect {
                        effect_kind: EffectKind::DamageDeal {
                            amount: stacks as u16,
                            lifesteal: false,
                        },
                        target: Some(Target::Direct(id_character)),
                    },
                ));
            }
        }
    }

    // Curiosity (enemy): a played Power gives its owner Strength behind the Card's effects, ahead of Choke
    if card.card_kind == CardKind::Power {
        for id_monster in id_monsters.iter().flatten().copied() {
            let mods_monster = &state.entities[id_monster].modifiers;
            if has_modifier(mods_monster, ModifierKind::Curiosity) {
                let stacks = modifier_stacks(mods_monster, ModifierKind::Curiosity);
                state.effect_buf.push((
                    Some(id_monster),
                    Effect {
                        effect_kind: EffectKind::ModifierDelta {
                            modifier_kind: ModifierKind::Strength,
                            stacks,
                        },
                        target: Some(Target::Direct(id_monster)),
                    },
                ));
            }
        }
    }

    // Choke (enemy): lands behind the played Card's effects, ahead of Skewer's hits and `effects_x_cost`
    for id_monster in id_monsters.iter().flatten().copied() {
        let mods_monster = &state.entities[id_monster].modifiers;
        if has_modifier(mods_monster, ModifierKind::Choke) {
            let stacks = modifier_stacks(mods_monster, ModifierKind::Choke);
            state.effect_buf.push((
                None,
                Effect {
                    effect_kind: EffectKind::HealthDelta {
                        sign: DeltaSign::Loss,
                        amount: Amount::Absolute(stacks as u16),
                    },
                    target: Some(Target::Direct(id_monster)),
                },
            ));
        }
    }

    // After-use Monster hooks: every play that gets this far reaches them behind its on-use hooks and ahead of its routing; what they set off lands behind Thousand Cuts' sweep
    for id_monster in id_monsters.iter().flatten().copied() {
        let mods_monster = &state.entities[id_monster].modifiers;

        // Time Warp counts the play
        if has_modifier(mods_monster, ModifierKind::TimeWarp) {
            state.effect_buf.push((
                None,
                Effect {
                    effect_kind: EffectKind::TimeWarpProc,
                    target: Some(Target::Direct(id_monster)),
                },
            ));
        }

        // Slow counts the play
        if has_modifier(mods_monster, ModifierKind::Slow) {
            state.effect_buf.push((
                None,
                Effect {
                    effect_kind: EffectKind::SlowProc,
                    target: Some(Target::Direct(id_monster)),
                },
            ));
        }

        // Beat of Death answers the play
        if has_modifier(mods_monster, ModifierKind::BeatOfDeath) {
            state.effect_buf.push((
                None,
                Effect {
                    effect_kind: EffectKind::BeatOfDeathProc,
                    target: Some(Target::Direct(id_monster)),
                },
            ));
        }
    }

    // Route the played Card to its pile once every on-use hook has resolved; a replay leaves it where it lies
    if !replay {
        state.effect_buf.push((
            None,
            Effect {
                effect_kind: EffectKind::CardPlayRelocate,
                target: Some(Target::Direct(id_card)),
            },
        ));
    }

    // Thousand Cuts: every Card played hits all enemies for `stacks`; the sweep lands once the played Card is routed
    let mods_char = &state.entities[id_character].modifiers;
    if has_modifier(mods_char, ModifierKind::ThousandCuts) {
        let stacks = modifier_stacks(mods_char, ModifierKind::ThousandCuts);
        state.effect_buf.push((
            None,
            Effect {
                effect_kind: EffectKind::DamageDeal {
                    amount: stacks as u16,
                    lifesteal: false,
                },
                target: Some(Target::Resolve(TARGET_MONSTERS_ALL)),
            },
        ));
    }

    // Burst and Duplication replay the Card itself ahead of any waiting play, with this play's target, X, cost and draw pile size; its changes (Glass Knife, Ritual Dagger) carry over
    for _ in 0..burst as usize + duplication as usize {
        state.card_play_queue.push_front(CardPlay {
            id_card,
            id_target,
            play_source: PlaySource::Replay,
            energy,
            cost_effective,
            draw_pile_size,
        });
    }

    // Necronomicon replays a copy of the Card as this play started, kept in no pile and pushed last so it plays first; its Mind Blast reads the draw pile as this play starts
    if necronomicon {
        let id_copy = push_entity(&mut state.entities, card);
        state.card_play_queue.push_front(CardPlay {
            id_card: id_copy,
            id_target,
            play_source: PlaySource::ReplayCopy {
                id_card_original: id_card,
            },
            energy,
            cost_effective,
            draw_pile_size: state.combat.id_card_pile_draw.len() as u16,
        });
    }

    // An X-cost Card's Modifier changes and created Cards land behind the play's routing and Thousand Cuts' sweep, ahead of what its hooks queue at the back
    state.effect_buf.extend(effects_x_cost);
    flush_effects_from_buf_to_queue_front(state);
}

// One random hand Card that still costs energy this turn
fn roll_costed_hand_card(
    id_card_pile_hand: &[usize],
    entities: &[Entity],
    rng: &mut impl Rng,
    id_card_played: usize,
    energy_current: u16,
) -> Option<usize> {
    let mut cards_valid = [0usize; MAX_SIZE_CARD_PILE_HAND];
    let mut num = 0;
    for &id_card in id_card_pile_hand.iter() {
        // Exclude just-played Card
        if id_card == id_card_played {
            continue;
        }

        // Calculate base and effective costs
        let card = &entities[id_card];
        let cost_base_positive =
            !matches!(card.card_cost_kind, CardCostKind::XCost { .. }) && card.card_cost > 0;
        let cost_effective = get_card_effective_cost(card, energy_current);

        // Only consider eligible if the base cost and effective costs are grater than zero (excludes X-cost)
        if cost_base_positive && cost_effective > 0 {
            cards_valid[num] = id_card;
            num += 1;
        }
    }

    // Sample
    if num > 0 {
        Some(cards_valid[rng.random_range(0..num)])
    } else {
        None
    }
}

// Marks the played kind for Orange Pellets; once all three are marked, clears the marks and queues the Character's debuff sweep
fn orange_pellets_track_and_sweep(
    played_attack: &mut bool,
    played_skill: &mut bool,
    played_power: &mut bool,
    effect_buf: &mut Vec<(Option<usize>, Effect)>,
    card_kind: CardKind,
    id_character: usize,
) {
    match card_kind {
        CardKind::Attack => *played_attack = true,
        CardKind::Skill => *played_skill = true,
        CardKind::Power => *played_power = true,
        _ => return,
    }

    if !(*played_attack && *played_skill && *played_power) {
        return;
    }
    *played_attack = false;
    *played_skill = false;
    *played_power = false;
    effect_buf.push((
        None,
        Effect {
            effect_kind: EffectKind::DebuffsClear,
            target: Some(Target::Direct(id_character)),
        },
    ));
}
