use rand::Rng;

use crate::consts::ENERGY_MAX_BASE;
use crate::effect::Amount;
use crate::effect::Effect;
use crate::effect::EffectKind;
use crate::effect::ReadAt;
use crate::effect::Rounding;
use crate::effect::TARGET_MONSTERS_ALL;
use crate::effect::Target;
use crate::game::GameState;
use crate::map::get_active_room_burning;
use crate::modifier::ModifierKind;
use crate::relics::RELIC_COUNTERS_PER_COMBAT;
use crate::types::Combat;
use crate::types::DeltaSign;
use crate::types::Energy;
use crate::types::MonsterKind;
use crate::types::RelicName;
use crate::utils::has_relic;
use crate::utils::push_entity;
use crate::utils::shuffle;

pub fn process_effect_combat_start(state: &mut GameState, elite: bool) {
    // MonsterSpawn opens the combat reset; only what CombatStart computes is written here
    assert!(state.combat.active, "CombatStart outside combat");
    let Combat {
        id_card_pile_draw,
        id_monsters,
        id_card_origins,
        energy,
        boss_fight,
        ..
    } = &mut state.combat;

    // A boss Monster in the opening roster makes the whole combat a boss fight
    *boss_fight = id_monsters
        .iter()
        .flatten()
        .any(|&id| state.entities[id].monster_kind == MonsterKind::Boss);

    // Energy Relics: +1 for each owned one
    let mut energy_max = ENERGY_MAX_BASE;
    for name in [
        RelicName::PhilosopherStone,
        RelicName::CoffeeDripper,
        RelicName::FusionHammer,
        RelicName::Sozu,
        RelicName::CursedKey,
        RelicName::BustedCrown,
        RelicName::Ectoplasm,
        RelicName::VelvetChoker,
        RelicName::RunicDome,
    ] {
        if has_relic(&state.id_relics, name) {
            energy_max += 1;
        }
    }

    // Slaver's Collar: +1 max energy in elite and boss fights only
    if has_relic(&state.id_relics, RelicName::SlaversCollar) && (elite || *boss_fight) {
        energy_max += 1;
    }

    // Energy starts empty; the turn-1 refill fills it
    *energy = Energy {
        energy_current: 0,
        energy_max,
    };

    // Per-combat Relic counters start from zero; the per-turn ones reset at the turn start
    for &name in RELIC_COUNTERS_PER_COMBAT {
        if let Some(id) = state.id_relics[name as usize] {
            state.entities[id].relic_counter = 0;
        }
    }

    // Innate and bottled Cards sit on top of the draw pile, ahead of the shuffled rest
    let idx_other = id_card_pile_draw.len();
    let mut ids_innate: Vec<usize> = Vec::new();
    for idx in 0..state.id_card_pile_deck.len() {
        let id_card_src = state.id_card_pile_deck[idx];
        let card = state.entities[id_card_src];
        let id_card = push_entity(&mut state.entities, card);
        id_card_origins.push((id_card, id_card_src));
        if card.card_innate || card.card_bottled {
            ids_innate.push(id_card);
        } else {
            id_card_pile_draw.push(id_card);
        }
    }

    shuffle(&mut id_card_pile_draw[idx_other..], &mut state.rng);
    shuffle(&mut ids_innate, &mut state.rng);
    id_card_pile_draw.extend_from_slice(&ids_innate);

    // The whole opening roster stands now: its first moves roll ahead of everything
    state.effect_queue.push_front((
        None,
        Effect {
            effect_kind: EffectKind::MoveUpdate {
                move_override: None,
            },
            target: Some(Target::Resolve(TARGET_MONSTERS_ALL)),
        },
    ));

    // The burning Room: one roll buffs the opening roster, behind its spawn kits and ahead of the battle-start Relics
    if get_active_room_burning(&state.map, &state.entities) {
        let act = state.act as i16;
        let kind = match state.rng.random_range(0..4) {
            0 => EffectKind::ModifierDelta {
                modifier_kind: ModifierKind::Strength,
                stacks: act + 1,
            },
            1 => EffectKind::MaxHealthDelta {
                sign: DeltaSign::Gain,
                amount: Amount::Relative {
                    numerator: 1,
                    denominator: 4,
                    rounding: Rounding::HalfUp,
                    read_at: ReadAt::Now,
                },
            },
            2 => EffectKind::ModifierDelta {
                modifier_kind: ModifierKind::Metallicize,
                stacks: 2 * act + 2,
            },
            3 => EffectKind::ModifierDelta {
                modifier_kind: ModifierKind::Regeneration,
                stacks: 2 * act + 1,
            },
            roll => unreachable!("Burning buff roll out of range: {roll}"),
        };
        state.effect_queue.push_back((
            None,
            Effect {
                effect_kind: kind,
                target: Some(Target::Resolve(TARGET_MONSTERS_ALL)),
            },
        ));
    }

    // Pantograph: a fight a boss Monster opened starts with a 25 HP heal
    if has_relic(&state.id_relics, RelicName::Pantograph) && *boss_fight {
        state.effect_queue.push_back((
            None,
            Effect {
                effect_kind: EffectKind::HealthDelta {
                    sign: DeltaSign::Gain,
                    amount: Amount::Absolute(25),
                },
                target: Some(Target::Direct(state.id_character)),
            },
        ));
    }

    // Ancient Tea Set: primed by the last rest site (counter 1), spends it for 2 energy
    if let Some(id) = state.id_relics[RelicName::AncientTeaSet as usize]
        && state.entities[id].relic_counter == 1
    {
        state.entities[id].relic_counter = 0;
        state.effect_queue.push_back((
            None,
            Effect {
                effect_kind: EffectKind::EnergyDelta {
                    sign: DeltaSign::Gain,
                    amount: 2,
                },
                target: None,
            },
        ));
    }

    // Preserved Insect: elite Monsters above 3/4 HP drop to it
    if has_relic(&state.id_relics, RelicName::PreservedInsect) && elite {
        for id in id_monsters.iter().flatten().copied() {
            state.effect_queue.push_back((
                None,
                Effect {
                    effect_kind: EffectKind::HealthSet {
                        amount: Amount::Relative {
                            numerator: 3,
                            denominator: 4,
                            rounding: Rounding::Truncate,
                            read_at: ReadAt::Now,
                        },
                    },
                    target: Some(Target::Direct(id)),
                },
            ));
        }
    }

    // Neow's Lament: spend a charge to set every spawned Monster to 1 HP (after Preserved Insect)
    if let Some(id) = state.id_relics[RelicName::NeowsLament as usize]
        && state.entities[id].relic_counter > 0
    {
        let relic = &mut state.entities[id];

        // Decrease counter
        relic.relic_counter -= 1;
        relic.relic_used_up = relic.relic_counter == 0;

        // One effect for every spawned Monster
        for id_monster in id_monsters.iter().flatten().copied() {
            state.effect_queue.push_back((
                None,
                Effect {
                    effect_kind: EffectKind::HealthSet {
                        amount: Amount::Absolute(1),
                    },
                    target: Some(Target::Direct(id_monster)),
                },
            ));
        }
    }

    // Girya: combats open with Strength equal to lifts
    if let Some(id) = state.id_relics[RelicName::Girya as usize]
        && state.entities[id].relic_counter > 0
    {
        state.effect_queue.push_back((
            None,
            Effect {
                effect_kind: EffectKind::ModifierDelta {
                    modifier_kind: ModifierKind::Strength,
                    stacks: state.entities[id].relic_counter,
                },
                target: Some(Target::Direct(state.id_character)),
            },
        ));
    }

    // Du-Vu Doll: combat starts with 1 Strength per Curse its counter holds
    if let Some(id) = state.id_relics[RelicName::DuVuDoll as usize]
        && state.entities[id].relic_counter > 0
    {
        state.effect_queue.push_back((
            None,
            Effect {
                effect_kind: EffectKind::ModifierDelta {
                    modifier_kind: ModifierKind::Strength,
                    stacks: state.entities[id].relic_counter,
                },
                target: Some(Target::Direct(state.id_character)),
            },
        ));
    }

    // Sling of Courage: Elite fights open with 2 Strength
    if has_relic(&state.id_relics, RelicName::SlingOfCourage) && elite {
        state.effect_queue.push_back((
            None,
            Effect {
                effect_kind: EffectKind::ModifierDelta {
                    modifier_kind: ModifierKind::Strength,
                    stacks: 2,
                },
                target: Some(Target::Direct(state.id_character)),
            },
        ));
    }

    // The first TurnStartCharacter waits for everything already queued for the combat start
    state.effect_queue.push_back((
        None,
        Effect {
            effect_kind: EffectKind::TurnStartCharacter,
            target: None,
        },
    ));
}
