use pyo3::prelude::*;
use strum::IntoEnumIterator;

use crate::consts::MAX_MONSTERS;
use crate::effect::CardPlay;
use crate::effect::Effect;
use crate::effect::EffectKind;
use crate::effect::EffectTemplate;
use crate::effect::PlaySource;
use crate::effect::RelicRoll;
use crate::effect::ScaledAt;
use crate::entity::Entity;
use crate::game::GameState;
use crate::modifier::ModifierKind;
use crate::modifier::Modifiers;
use crate::modifier::has_modifier;
use crate::modifier::modifier_stacks;
use crate::types::Location;
use crate::types::RelicName;
use crate::utils::entity_requires_target;
use crate::utils::get_card_effective_cost;
use crate::utils::has_relic;
use crate::utils::scale_attack_damage;
use crate::utils::scale_block_gain;
use crate::utils::slow_factor;
use crate::utils::strike_dummy_bonus;
use crate::utils::vuln_factor;
use crate::utils::weak_factor;
use crate::utils::wrist_blade_bonus;

use super::amount::PyAmount;
use super::amount::PyAmountScalar;
use super::amount::PyDeltaSign;
use super::card::PyCardColor;
use super::card::PyCardKind;
use super::card::PyCardName;
use super::card::PyCardPile;
use super::card::PyCardRarity;
use super::card::PyCostScope;
use super::macros::flat_variants;
use super::macros::mirror_enum;
use super::modifier::PyModifierKind;
use super::monster::PyMonsterName;
use super::relic::PyRelicExclusion;
use super::relic::PyRelicName;
use super::relic::PyRelicTier;
use super::target::PyTarget;
use super::target::PyTargetRule;
use crate::effect::RewardRollTrigger;

mirror_enum!(PyRewardRollTrigger from RewardRollTrigger, "RewardRollTrigger", {
    CallingBell, Cauldron, CombatBoss, CombatElite, CombatMonster, DreamCatcher, EventFight,
    EventFightUnpaid, Lab, NeowPotions, Orrery, SensoryStone, SmokeBomb, TinyHouse,
    WomanInBlue,
});

#[pyclass(eq, eq_int, frozen, name = "PlaySource", module = "slai._slai")]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, strum::EnumIter)]
pub enum PyPlaySource {
    Hand,
    DrawTop,
    Replay,
    ReplayCopy,
    TurnEnd,
}

#[pymethods]
impl PyPlaySource {
    // Declaration order, which is also int() order
    #[staticmethod]
    fn members() -> Vec<PyPlaySource> {
        PyPlaySource::iter().collect()
    }

    // Hash by raw discriminant so eq_int and hash agree; the derived hash
    // breaks Python's eq/hash contract for int-keyed dicts
    fn __hash__(&self) -> isize {
        *self as isize
    }
}

impl From<PlaySource> for PyPlaySource {
    fn from(play_source: PlaySource) -> Self {
        match play_source {
            PlaySource::Hand => Self::Hand,
            PlaySource::DrawTop => Self::DrawTop,
            PlaySource::Replay => Self::Replay,
            PlaySource::ReplayCopy { .. } => Self::ReplayCopy,
            PlaySource::TurnEnd { .. } => Self::TurnEnd,
        }
    }
}

// A Card play waiting in the card play queue; a Card queued twice has two
#[pyclass(eq, hash, frozen, get_all, name = "CardPlay", module = "slai._slai")]
#[derive(Debug, PartialEq, Eq, Hash)]
pub struct PyCardPlay {
    pub id_card: usize,

    // Shown only when the Card needs a target, the play isn't draw-top and it's still in the roster
    pub id_target: Option<usize>,
    pub play_source: PyPlaySource,
    pub energy: u16,         // Fixed when queued; X-cost Cards read it as X
    pub cost_effective: u16, // Fixed when queued; the play's cost, which a hand play pays
    pub draw_pile_size: u16, // Fixed when queued; Mind Blast hits for it
}

pub(crate) fn snapshot_card_play(state: &GameState, card_play: &CardPlay) -> PyCardPlay {
    PyCardPlay {
        id_card: card_play.id_card,
        id_target: id_target_shown(state, card_play),
        play_source: card_play.play_source.into(),
        energy: card_play.energy,
        cost_effective: card_play.cost_effective,
        draw_pile_size: card_play.draw_pile_size,
    }
}

pub(crate) fn id_target_shown(state: &GameState, card_play: &CardPlay) -> Option<usize> {
    card_play.id_target.filter(|&id_target| {
        card_play.play_source != PlaySource::DrawTop
            && entity_requires_target(&state.entities[card_play.id_card])
            && state.combat.id_monsters.contains(&Some(id_target))
    })
}

// An EffectKind as Python sees it: the kind's own fields, built by snapshot_effect_kind
// Mirrors only EffectKind variants reachable from static Card/Monster defs or a halted selection; snapshot_effect panics on runtime-only variants
flat_variants!(PyEffectKind as "EffectKind" {
    DamagePhysical => PyEffectKindDamagePhysical as "EffectKindDamagePhysical" { amount: u16, instances: u16, lifesteal: bool, if_poisoned: bool, block_from_hit: bool },
    HeelHookProc => PyEffectKindHeelHookProc as "EffectKindHeelHookProc" { damage: u16 },
    SkewerProc => PyEffectKindSkewerProc as "EffectKindSkewerProc" { damage: u16 },
    EscapePlanCheck => PyEffectKindEscapePlanCheck as "EffectKindEscapePlanCheck" { block: u16 },
    GlassKnifeDecay => PyEffectKindGlassKnifeDecay as "EffectKindGlassKnifeDecay" { delta: i16 },
    CardSetupSelect => PyEffectKindCardSetupSelect as "EffectKindCardSetupSelect" { free: bool, bottom: bool },
    CardNightmareSelect => PyEffectKindCardNightmareSelect as "EffectKindCardNightmareSelect",
    DistractionAdd => PyEffectKindDistractionAdd as "EffectKindDistractionAdd",
    SetCostOverride => PyEffectKindSetCostOverride as "EffectKindSetCostOverride" { amount: u16, only_reduce: bool, random: bool, scope: PyCostScope },
    DamageFinisher => PyEffectKindDamageFinisher as "EffectKindDamageFinisher" { damage: u16 },
    DamageFlechettes => PyEffectKindDamageFlechettes as "EffectKindDamageFlechettes" { damage: u16 },
    UnloadDiscard => PyEffectKindUnloadDiscard as "EffectKindUnloadDiscard",
    StormOfSteelProc => PyEffectKindStormOfSteelProc as "EffectKindStormOfSteelProc" { upgraded: bool },
    SneakyStrikeProc => PyEffectKindSneakyStrikeProc as "EffectKindSneakyStrikeProc" { energy: u8 },
    BlockGain => PyEffectKindBlockGain as "EffectKindBlockGain" { amount: u16 },
    BombArm => PyEffectKindBombArm as "EffectKindBombArm" { turns: u8, damage: u16 },
    LifestealHeal => PyEffectKindLifestealHeal as "EffectKindLifestealHeal",
    ModifierDelta => PyEffectKindModifierDelta as "EffectKindModifierDelta" { modifier_kind: PyModifierKind, stacks: i16 },
    ModifierMultiply => PyEffectKindModifierMultiply as "EffectKindModifierMultiply" { modifier_kind: PyModifierKind, factor: u8 },
    EnergyDelta => PyEffectKindEnergyDelta as "EffectKindEnergyDelta" { sign: PyDeltaSign, amount: u16 },
    CardAdd => PyEffectKindCardAdd as "EffectKindCardAdd" { card_name: PyCardName, card_pile: PyCardPile, count: u16, upgraded: bool },
    CardDraw => PyEffectKindCardDraw as "EffectKindCardDraw" { count: u16 },
    CardDrawUpTo => PyEffectKindCardDrawUpTo as "EffectKindCardDrawUpTo" { amount: u8 },
    CardDiscard => PyEffectKindCardDiscard as "EffectKindCardDiscard",
    CardRetain => PyEffectKindCardRetain as "EffectKindCardRetain",
    DamageMindBlast => PyEffectKindDamageMindBlast as "EffectKindDamageMindBlast" { damage: u16 },
    ShuffleCardPileDiscardIntoCardPileDraw => PyEffectKindShuffleCardPileDiscardIntoCardPileDraw as "EffectKindShuffleCardPileDiscardIntoCardPileDraw",
    MaxHealthDelta => PyEffectKindMaxHealthDelta as "EffectKindMaxHealthDelta" { sign: PyDeltaSign, amount: PyAmountScalar },
    HealthDelta => PyEffectKindHealthDelta as "EffectKindHealthDelta" { sign: PyDeltaSign, amount: PyAmountScalar },
    PotionAddRandom => PyEffectKindPotionAddRandom as "EffectKindPotionAddRandom" { limited: bool, uniform: bool },
    PotionDiscard => PyEffectKindPotionDiscard as "EffectKindPotionDiscard",
    RewardRollPotions => PyEffectKindRewardRollPotions as "EffectKindRewardRollPotions" { count: u8, trigger: PyRewardRollTrigger },
    RewardRollGold => PyEffectKindRewardRollGold as "EffectKindRewardRollGold" { amount: PyAmount },
    CardDiscoverRoll => PyEffectKindCardDiscoverRoll as "EffectKindCardDiscoverRoll" { card_kind: Option<PyCardKind>, color: PyCardColor, exclude: Vec<PyCardName>, count: u8 },
    GoldDelta => PyEffectKindGoldDelta as "EffectKindGoldDelta" { sign: PyDeltaSign, amount: PyAmount },
    RelicGrantRandom => PyEffectKindRelicGrantRandom as "EffectKindRelicGrantRandom" { tier: Option<PyRelicTier>, exclusion: PyRelicExclusion },
    WheelSpin => PyEffectKindWheelSpin as "EffectKindWheelSpin",
    BonfireOffer => PyEffectKindBonfireOffer as "EffectKindBonfireOffer",
    CardBottle => PyEffectKindCardBottle as "EffectKindCardBottle",
    MonsterSpawn => PyEffectKindMonsterSpawn as "EffectKindMonsterSpawn" { name: PyMonsterName },
    CombatStart => PyEffectKindCombatStart as "EffectKindCombatStart",
    AdventurerSearch => PyEffectKindAdventurerSearch as "EffectKindAdventurerSearch",
    RelicGrantSpecific => PyEffectKindRelicGrantSpecific as "EffectKindRelicGrantSpecific" { name: PyRelicName },
    EventAdvanceStage => PyEffectKindEventAdvanceStage as "EffectKindEventAdvanceStage" { delta: i8 },
    ScrapOozeReach => PyEffectKindScrapOozeReach as "EffectKindScrapOozeReach" { chance: u8, advance_on_miss: bool },
    EventConsume => PyEffectKindEventConsume as "EffectKindEventConsume",
    EventClose => PyEffectKindEventClose as "EffectKindEventClose",
    CardDiscoverSelect => PyEffectKindCardDiscoverSelect as "EffectKindCardDiscoverSelect" { cost_zero: Option<PyCostScope>, card_pile: PyCardPile, copies: u8 },
    CardAdopt => PyEffectKindCardAdopt as "EffectKindCardAdopt",
    CardPileEventRollClear => PyEffectKindCardPileEventRollClear as "EffectKindCardPileEventRollClear",
    CardPurge => PyEffectKindCardPurge as "EffectKindCardPurge",
    CardUpgrade => PyEffectKindCardUpgrade as "EffectKindCardUpgrade",
    RestSmith => PyEffectKindRestSmith as "EffectKindRestSmith",
    RestToke => PyEffectKindRestToke as "EffectKindRestToke",
    CardDuplicate => PyEffectKindCardDuplicate as "EffectKindCardDuplicate" { card_pile: PyCardPile },
    CardTransform => PyEffectKindCardTransform as "EffectKindCardTransform" { upgraded: bool },
    CardAddRandom => PyEffectKindCardAddRandom as "EffectKindCardAddRandom" { color: PyCardColor, card_kind: Option<PyCardKind>, card_pile: PyCardPile, count: u16, cost_zero: Option<PyCostScope>, upgraded: bool, rarity: Option<PyCardRarity> },
    CardDrawIfNoAttacks => PyEffectKindCardDrawIfNoAttacks as "EffectKindCardDrawIfNoAttacks" { count: u16 },
    HandOfGreedProc => PyEffectKindHandOfGreedProc as "EffectKindHandOfGreedProc" { gold: u16 },
    RitualDaggerProc => PyEffectKindRitualDaggerProc as "EffectKindRitualDaggerProc" { bump: u16 },
    CardExhaust => PyEffectKindCardExhaust as "EffectKindCardExhaust",
    CardMove => PyEffectKindCardMove as "EffectKindCardMove" { card_pile: PyCardPile, cost_zero: Option<PyCostScope> },
    CardPlayFromCardPileDrawTop => PyEffectKindCardPlayFromCardPileDrawTop as "EffectKindCardPlayFromCardPileDrawTop",
    Gamble => PyEffectKindGamble as "EffectKindGamble" { choose_discards: bool },
    CombatEnd => PyEffectKindCombatEnd as "EffectKindCombatEnd" { escaped_character: bool },
    RelicLose => PyEffectKindRelicLose as "EffectKindRelicLose",
    StrengthLoseTemp => PyEffectKindStrengthLoseTemp as "EffectKindStrengthLoseTemp" { stacks: i16 },
    MausoleumOpen => PyEffectKindMausoleumOpen as "EffectKindMausoleumOpen",
    KnowingSkullCostBump => PyEffectKindKnowingSkullCostBump as "EffectKindKnowingSkullCostBump",
    JoustBet => PyEffectKindJoustBet as "EffectKindJoustBet" { on_owner: bool },
    RelicGrantPool => PyEffectKindRelicGrantPool as "EffectKindRelicGrantPool" { pool: Vec<PyRelicName> },
    DebuffsClear => PyEffectKindDebuffsClear as "EffectKindDebuffsClear",
    HexaghostBurnIncrease => PyEffectKindHexaghostBurnIncrease as "EffectKindHexaghostBurnIncrease" { count: u8 },
    ModifierRemove => PyEffectKindModifierRemove as "EffectKindModifierRemove" { modifier_kind: PyModifierKind },
    ModifierStrengthNegativeRemove => PyEffectKindModifierStrengthNegativeRemove as "EffectKindModifierStrengthNegativeRemove",
    MonsterEscape => PyEffectKindMonsterEscape as "EffectKindMonsterEscape",
    MonsterRemove => PyEffectKindMonsterRemove as "EffectKindMonsterRemove",
    MonsterSplit => PyEffectKindMonsterSplit as "EffectKindMonsterSplit" { name: PyMonsterName },
    MonsterSummon => PyEffectKindMonsterSummon as "EffectKindMonsterSummon" { pool: Vec<PyMonsterName> },
    CardStasisSteal => PyEffectKindCardStasisSteal as "EffectKindCardStasisSteal",
    RewardRollCards => PyEffectKindRewardRollCards as "EffectKindRewardRollCards" { bundles: u8, trigger: PyRewardRollTrigger },
    LibraryCardsRoll => PyEffectKindLibraryCardsRoll as "EffectKindLibraryCardsRoll",
    NeowCardsRoll => PyEffectKindNeowCardsRoll as "EffectKindNeowCardsRoll" { colorless: bool, rare_only: bool },
    RewardRollRelic => PyEffectKindRewardRollRelic as "EffectKindRewardRollRelic" { pool: Vec<PyRelicName> },
    DamageDeal => PyEffectKindDamageDeal as "EffectKindDamageDeal" { amount: u16, lifesteal: bool },
    MatchFlipSeen => PyEffectKindMatchFlipSeen as "EffectKindMatchFlipSeen",
    MatchFlipUnseen => PyEffectKindMatchFlipUnseen as "EffectKindMatchFlipUnseen",
    HalfDeadRebirth => PyEffectKindHalfDeadRebirth as "EffectKindHalfDeadRebirth",
    HealthSet => PyEffectKindHealthSet as "EffectKindHealthSet" { amount: PyAmountScalar },
    RoomEnter => PyEffectKindRoomEnter as "EffectKindRoomEnter",
    PhilosopherStoneProc => PyEffectKindPhilosopherStoneProc as "EffectKindPhilosopherStoneProc",
});

// An effect as content defines it: its kind and the rule its targets resolve by
#[pyclass(
    eq,
    hash,
    frozen,
    get_all,
    name = "EffectTemplate",
    module = "slai._slai"
)]
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct PyEffectTemplate {
    pub effect_kind: PyEffectKind,
    pub target_rule: Option<PyTargetRule>,
}

// An effect an Entity holds or a selection waits on: its kind and its target
#[pyclass(eq, hash, frozen, get_all, name = "Effect", module = "slai._slai")]
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct PyEffect {
    pub effect_kind: PyEffectKind,
    pub target: Option<PyTarget>,
}

// A running game's Effects, Snecko Skull folded in; `card_combat` scales a Combat Card's play
pub(crate) fn snapshot_effects(
    state: &GameState,
    effects: &[Effect],
    card_combat: Option<(&Entity, u16, u16)>, // (Card, card_cost, draw_pile_size)
) -> Vec<PyEffect> {
    effects
        .iter()
        .map(|effect| {
            let mut py_effect = snapshot_effect(effect);
            match (&mut py_effect.effect_kind, card_combat) {
                // Snecko Skull: a positive Poison lands 1 higher
                (
                    PyEffectKind::ModifierDelta(PyEffectKindModifierDelta {
                        modifier_kind: PyModifierKind::Poison,
                        stacks,
                    }),
                    _,
                ) if *stacks > 0 && has_relic(&state.id_relics, RelicName::SneckoSkull) => {
                    *stacks += 1
                }
                (
                    PyEffectKind::DamagePhysical(PyEffectKindDamagePhysical {
                        amount: damage, ..
                    })
                    | PyEffectKind::DamageFinisher(PyEffectKindDamageFinisher { damage })
                    | PyEffectKind::DamageFlechettes(PyEffectKindDamageFlechettes { damage })
                    | PyEffectKind::HeelHookProc(PyEffectKindHeelHookProc { damage })
                    | PyEffectKind::SkewerProc(PyEffectKindSkewerProc { damage }),
                    Some((card, cost, _)),
                ) => *damage = adjusted_damage(state, card, cost, *damage, None),
                (
                    PyEffectKind::DamageMindBlast(PyEffectKindDamageMindBlast { damage }),
                    Some((card, cost, draw_pile_size)),
                ) => *damage = adjusted_damage(state, card, cost, draw_pile_size, None),
                (
                    PyEffectKind::BlockGain(PyEffectKindBlockGain { amount: block })
                    | PyEffectKind::EscapePlanCheck(PyEffectKindEscapePlanCheck { block }),
                    Some(_),
                ) => *block = adjusted_block(state, *block),
                // Dodge and Roll's next-turn block scales like its block
                (
                    PyEffectKind::ModifierDelta(PyEffectKindModifierDelta {
                        modifier_kind: PyModifierKind::NextTurnBlock,
                        stacks,
                    }),
                    Some(_),
                ) => *stacks = adjusted_block(state, (*stacks).max(0) as u16) as i16,
                _ => {}
            }
            py_effect
        })
        .collect()
}

// A Combat Card's scaled hit, the same for all its hits; Paper Krane never applies to it
fn adjusted_damage(
    state: &GameState,
    card: &Entity,
    cost: u16,
    base: u16,
    mods_target: Option<&Modifiers>, // The Monster it hits, when known; Odd Mushroom never applies
) -> u16 {
    let mods_char = &state.entities[state.id_character].modifiers;

    // Strike Dummy and Wrist Blade join the base damage before scaling
    let bonus = strike_dummy_bonus(card.card_name, &state.id_relics)
        + wrist_blade_bonus(card, cost, &state.id_relics);
    let vigor = if has_modifier(mods_char, ModifierKind::Vigor) {
        modifier_stacks(mods_char, ModifierKind::Vigor).max(0) as u16
    } else {
        0
    };
    let str_stacks = if has_modifier(mods_char, ModifierKind::Strength) {
        modifier_stacks(mods_char, ModifierKind::Strength)
    } else {
        0
    };

    // The target's Slow stacks, Vulnerable, Flight and Intangible; a targetless hit reads none
    let (slow_stacks, is_vulnerable, flight, is_intangible) = match mods_target {
        Some(mods) => (
            modifier_stacks(mods, ModifierKind::Slow),
            has_modifier(mods, ModifierKind::Vulnerable),
            has_modifier(mods, ModifierKind::Flight),
            has_modifier(mods, ModifierKind::Intangible),
        ),
        None => (0, false, false, false),
    };
    let damage = scale_attack_damage(
        base.saturating_add(bonus).saturating_add(vigor),
        str_stacks,
        has_modifier(mods_char, ModifierKind::DoubleDamage),
        has_modifier(mods_char, ModifierKind::PenNib),
        weak_factor(has_modifier(mods_char, ModifierKind::Weak), false),
        slow_factor(slow_stacks),
        vuln_factor(is_vulnerable, false),
        flight,
    ) as u16;

    // Intangible (target): clamps down, so a computed 0 stays 0
    if is_intangible && damage > 1 {
        1
    } else {
        damage
    }
}

// The hit the game shows with the Card hovered over each slot's Monster, None where it shows none
pub(crate) fn snapshot_damage_card(
    state: &GameState,
    id_card: usize,
) -> [Option<u16>; MAX_MONSTERS] {
    let combat = &state.combat;
    let card = &state.entities[id_card];
    let cost = get_card_effective_cost(card, combat.energy.energy_current);

    // The raw hit `snapshot_effects` scales, which every attack Effect of a Card shares
    let base = card.card_effects_play[..card.card_effects_play_len as usize]
        .iter()
        .find_map(|effect| match effect.effect_kind {
            EffectKind::DamagePhysical { amount, .. } => Some(amount),
            EffectKind::DamageFinisher { damage }
            | EffectKind::DamageFlechettes { damage }
            | EffectKind::HeelHookProc { damage }
            | EffectKind::SkewerProc { damage } => Some(damage),
            EffectKind::DamageMindBlast => Some(combat.id_card_pile_draw.len() as u16),
            _ => None,
        });

    combat.id_monsters.map(|id_monster| {
        let monster = &state.entities[id_monster?];
        if monster.monster_half_dead {
            return None;
        }
        base.map(|base| adjusted_damage(state, card, cost, base, Some(&monster.modifiers)))
    })
}

fn adjusted_block(state: &GameState, base: u16) -> u16 {
    let mods_char = &state.entities[state.id_character].modifiers;
    if has_modifier(mods_char, ModifierKind::NoBlock) {
        return 0;
    }
    let dex = if has_modifier(mods_char, ModifierKind::Dexterity) {
        modifier_stacks(mods_char, ModifierKind::Dexterity)
    } else {
        0
    };
    scale_block_gain(base, dex, has_modifier(mods_char, ModifierKind::Frail))
}

pub(crate) fn snapshot_effect_template(effect_template: &EffectTemplate) -> PyEffectTemplate {
    PyEffectTemplate {
        effect_kind: snapshot_effect_kind(effect_template.effect_kind),
        target_rule: effect_template.target_rule.map(Into::into),
    }
}

pub(crate) fn snapshot_effect(effect: &Effect) -> PyEffect {
    PyEffect {
        effect_kind: snapshot_effect_kind(effect.effect_kind),
        target: effect.target.map(Into::into),
    }
}

fn snapshot_effect_kind(effect_kind: EffectKind) -> PyEffectKind {
    match effect_kind {
        // A hit scaled as its play started is pushed at runtime only
        EffectKind::DamagePhysical {
            amount,
            instances,
            lifesteal,
            if_poisoned,
            block_from_hit,
            scaled_at: ScaledAt::Now,
        } => PyEffectKind::DamagePhysical(PyEffectKindDamagePhysical {
            amount,
            instances,
            lifesteal,
            if_poisoned,
            block_from_hit,
        }),
        EffectKind::HeelHookProc { damage } => {
            PyEffectKind::HeelHookProc(PyEffectKindHeelHookProc { damage })
        }
        EffectKind::SkewerProc { damage } => {
            PyEffectKind::SkewerProc(PyEffectKindSkewerProc { damage })
        }
        EffectKind::EscapePlanCheck { block } => {
            PyEffectKind::EscapePlanCheck(PyEffectKindEscapePlanCheck { block })
        }
        EffectKind::GlassKnifeDecay { delta } => {
            PyEffectKind::GlassKnifeDecay(PyEffectKindGlassKnifeDecay { delta })
        }
        EffectKind::CardSetupSelect { free, bottom } => {
            PyEffectKind::CardSetupSelect(PyEffectKindCardSetupSelect { free, bottom })
        }
        EffectKind::CardNightmareSelect => {
            PyEffectKind::CardNightmareSelect(PyEffectKindCardNightmareSelect)
        }
        EffectKind::DistractionAdd => PyEffectKind::DistractionAdd(PyEffectKindDistractionAdd),
        EffectKind::SetCostOverride {
            amount,
            only_reduce,
            random,
            scope,
        } => PyEffectKind::SetCostOverride(PyEffectKindSetCostOverride {
            amount,
            only_reduce,
            random,
            scope: scope.into(),
        }),
        EffectKind::DamageFinisher { damage } => {
            PyEffectKind::DamageFinisher(PyEffectKindDamageFinisher { damage })
        }
        EffectKind::DamageFlechettes { damage } => {
            PyEffectKind::DamageFlechettes(PyEffectKindDamageFlechettes { damage })
        }
        EffectKind::UnloadDiscard => PyEffectKind::UnloadDiscard(PyEffectKindUnloadDiscard),
        EffectKind::StormOfSteelProc { upgraded } => {
            PyEffectKind::StormOfSteelProc(PyEffectKindStormOfSteelProc { upgraded })
        }
        EffectKind::SneakyStrikeProc { energy } => {
            PyEffectKind::SneakyStrikeProc(PyEffectKindSneakyStrikeProc { energy })
        }
        EffectKind::BombArm { turns, damage } => {
            PyEffectKind::BombArm(PyEffectKindBombArm { turns, damage })
        }
        EffectKind::LifestealHeal => PyEffectKind::LifestealHeal(PyEffectKindLifestealHeal),
        EffectKind::BlockGain { amount } => {
            PyEffectKind::BlockGain(PyEffectKindBlockGain { amount })
        }
        EffectKind::ModifierDelta {
            modifier_kind,
            stacks,
        } => PyEffectKind::ModifierDelta(PyEffectKindModifierDelta {
            modifier_kind: modifier_kind.into(),
            stacks,
        }),
        EffectKind::ModifierMultiply {
            modifier_kind,
            factor,
        } => PyEffectKind::ModifierMultiply(PyEffectKindModifierMultiply {
            modifier_kind: modifier_kind.into(),
            factor,
        }),
        EffectKind::EnergyDelta { sign, amount } => {
            PyEffectKind::EnergyDelta(PyEffectKindEnergyDelta {
                sign: sign.into(),
                amount,
            })
        }
        EffectKind::CardAdd {
            card_name,
            card_pile,
            count,
            upgraded,
        } => PyEffectKind::CardAdd(PyEffectKindCardAdd {
            card_name: card_name.into(),
            card_pile: card_pile.into(),
            count,
            upgraded,
        }),
        EffectKind::CardDraw { count } => PyEffectKind::CardDraw(PyEffectKindCardDraw { count }),
        EffectKind::CardDrawUpTo { amount } => {
            PyEffectKind::CardDrawUpTo(PyEffectKindCardDrawUpTo { amount })
        }
        EffectKind::CardDiscard { source: _ } => PyEffectKind::CardDiscard(PyEffectKindCardDiscard),
        EffectKind::CardRetain => PyEffectKind::CardRetain(PyEffectKindCardRetain),
        // The draw pile sets the damage in combat; the Card's own base is 0
        EffectKind::DamageMindBlast => {
            PyEffectKind::DamageMindBlast(PyEffectKindDamageMindBlast { damage: 0 })
        }
        EffectKind::ShuffleCardPileDiscardIntoCardPileDraw => {
            PyEffectKind::ShuffleCardPileDiscardIntoCardPileDraw(
                PyEffectKindShuffleCardPileDiscardIntoCardPileDraw,
            )
        }
        EffectKind::GoldDelta { sign, amount } => PyEffectKind::GoldDelta(PyEffectKindGoldDelta {
            sign: sign.into(),
            amount: amount.into(),
        }),
        EffectKind::HealthDelta { sign, amount } => {
            PyEffectKind::HealthDelta(PyEffectKindHealthDelta {
                sign: sign.into(),
                amount: amount.into(),
            })
        }
        EffectKind::MaxHealthDelta { sign, amount } => {
            PyEffectKind::MaxHealthDelta(PyEffectKindMaxHealthDelta {
                sign: sign.into(),
                amount: amount.into(),
            })
        }
        EffectKind::CardPurge => PyEffectKind::CardPurge(PyEffectKindCardPurge),
        EffectKind::CardDuplicate { card_pile } => {
            PyEffectKind::CardDuplicate(PyEffectKindCardDuplicate {
                card_pile: card_pile.into(),
            })
        }
        EffectKind::CardTransform { upgraded } => {
            PyEffectKind::CardTransform(PyEffectKindCardTransform { upgraded })
        }
        EffectKind::RelicGrantRandom { tier, exclusion } => {
            PyEffectKind::RelicGrantRandom(PyEffectKindRelicGrantRandom {
                tier: tier.map(Into::into),
                exclusion: exclusion.into(),
            })
        }
        EffectKind::RelicLose => PyEffectKind::RelicLose(PyEffectKindRelicLose),
        EffectKind::WheelSpin => PyEffectKind::WheelSpin(PyEffectKindWheelSpin),
        EffectKind::BonfireOffer => PyEffectKind::BonfireOffer(PyEffectKindBonfireOffer),
        EffectKind::CardBottle => PyEffectKind::CardBottle(PyEffectKindCardBottle),
        EffectKind::MonsterSpawn { name, .. } => {
            PyEffectKind::MonsterSpawn(PyEffectKindMonsterSpawn { name: name.into() })
        }
        EffectKind::CombatStart { .. } => PyEffectKind::CombatStart(PyEffectKindCombatStart),
        EffectKind::AdventurerSearch => {
            PyEffectKind::AdventurerSearch(PyEffectKindAdventurerSearch)
        }
        EffectKind::RelicGrantSpecific { name } => {
            PyEffectKind::RelicGrantSpecific(PyEffectKindRelicGrantSpecific { name: name.into() })
        }
        EffectKind::EventAdvanceStage { delta } => {
            PyEffectKind::EventAdvanceStage(PyEffectKindEventAdvanceStage { delta })
        }
        EffectKind::ScrapOozeReach {
            chance,
            advance_on_miss,
        } => PyEffectKind::ScrapOozeReach(PyEffectKindScrapOozeReach {
            chance,
            advance_on_miss,
        }),
        EffectKind::EventConsume => PyEffectKind::EventConsume(PyEffectKindEventConsume),
        EffectKind::EventClose => PyEffectKind::EventClose(PyEffectKindEventClose),
        EffectKind::PotionAddRandom { limited, uniform } => {
            PyEffectKind::PotionAddRandom(PyEffectKindPotionAddRandom { limited, uniform })
        }
        EffectKind::PotionDiscard => PyEffectKind::PotionDiscard(PyEffectKindPotionDiscard),
        EffectKind::RewardRollPotions { count, trigger } => {
            PyEffectKind::RewardRollPotions(PyEffectKindRewardRollPotions {
                count,
                trigger: trigger.into(),
            })
        }
        EffectKind::RewardRollGold { amount } => {
            PyEffectKind::RewardRollGold(PyEffectKindRewardRollGold {
                amount: amount.into(),
            })
        }
        EffectKind::CardDiscoverRoll {
            card_kind,
            color,
            exclude,
            count,
        } => PyEffectKind::CardDiscoverRoll(PyEffectKindCardDiscoverRoll {
            card_kind: card_kind.map(Into::into),
            color: color.into(),
            exclude: exclude.iter().map(|&card_name| card_name.into()).collect(),
            count,
        }),
        EffectKind::CardUpgrade => PyEffectKind::CardUpgrade(PyEffectKindCardUpgrade),
        EffectKind::RestSmith => PyEffectKind::RestSmith(PyEffectKindRestSmith),
        EffectKind::RestToke => PyEffectKind::RestToke(PyEffectKindRestToke),
        EffectKind::CardDiscoverSelect {
            cost_zero,
            card_pile,
            copies,
        } => PyEffectKind::CardDiscoverSelect(PyEffectKindCardDiscoverSelect {
            card_pile: card_pile.into(),
            copies,
            cost_zero: cost_zero.map(|cost_scope| cost_scope.into()),
        }),
        // Rows and halted selections hold only the first pass; the landing pass is queued at runtime
        EffectKind::CardAdopt { landing: false } => PyEffectKind::CardAdopt(PyEffectKindCardAdopt),
        EffectKind::CardPileEventRollClear => {
            PyEffectKind::CardPileEventRollClear(PyEffectKindCardPileEventRollClear)
        }
        EffectKind::CardAddRandom {
            color,
            card_kind,
            card_pile,
            count,
            cost_zero,
            upgraded,
            rarity,
        } => PyEffectKind::CardAddRandom(PyEffectKindCardAddRandom {
            color: color.into(),
            card_kind: card_kind.map(Into::into),
            card_pile: card_pile.into(),
            count,
            cost_zero: cost_zero.map(|cost_scope| cost_scope.into()),
            upgraded,
            rarity: rarity.map(Into::into),
        }),
        EffectKind::CardDrawIfNoAttacks { count } => {
            PyEffectKind::CardDrawIfNoAttacks(PyEffectKindCardDrawIfNoAttacks { count })
        }
        EffectKind::HandOfGreedProc { gold } => {
            PyEffectKind::HandOfGreedProc(PyEffectKindHandOfGreedProc { gold })
        }
        EffectKind::RitualDaggerProc { bump } => {
            PyEffectKind::RitualDaggerProc(PyEffectKindRitualDaggerProc { bump })
        }
        EffectKind::CardExhaust => PyEffectKind::CardExhaust(PyEffectKindCardExhaust),
        EffectKind::CardMove {
            card_pile,
            cost_zero,
        } => PyEffectKind::CardMove(PyEffectKindCardMove {
            card_pile: card_pile.into(),
            cost_zero: cost_zero.map(|cost_scope| cost_scope.into()),
        }),
        EffectKind::CardPlayFromCardPileDrawTop => {
            PyEffectKind::CardPlayFromCardPileDrawTop(PyEffectKindCardPlayFromCardPileDrawTop)
        }
        EffectKind::Gamble { choose_discards } => {
            PyEffectKind::Gamble(PyEffectKindGamble { choose_discards })
        }
        EffectKind::CombatEnd { escaped_character } => {
            PyEffectKind::CombatEnd(PyEffectKindCombatEnd { escaped_character })
        }
        EffectKind::StrengthLoseTemp { stacks } => {
            PyEffectKind::StrengthLoseTemp(PyEffectKindStrengthLoseTemp { stacks })
        }
        EffectKind::MausoleumOpen => PyEffectKind::MausoleumOpen(PyEffectKindMausoleumOpen),
        EffectKind::KnowingSkullCostBump => {
            PyEffectKind::KnowingSkullCostBump(PyEffectKindKnowingSkullCostBump)
        }
        EffectKind::JoustBet { on_owner } => {
            PyEffectKind::JoustBet(PyEffectKindJoustBet { on_owner })
        }
        EffectKind::RelicGrantPool { pool } => {
            PyEffectKind::RelicGrantPool(PyEffectKindRelicGrantPool {
                pool: pool.iter().map(|&relic_name| relic_name.into()).collect(),
            })
        }
        EffectKind::DebuffsClear => PyEffectKind::DebuffsClear(PyEffectKindDebuffsClear),
        EffectKind::HexaghostBurnIncrease { count } => {
            PyEffectKind::HexaghostBurnIncrease(PyEffectKindHexaghostBurnIncrease { count })
        }
        EffectKind::ModifierRemove { modifier_kind } => {
            PyEffectKind::ModifierRemove(PyEffectKindModifierRemove {
                modifier_kind: modifier_kind.into(),
            })
        }
        EffectKind::ModifierStrengthNegativeRemove => {
            PyEffectKind::ModifierStrengthNegativeRemove(PyEffectKindModifierStrengthNegativeRemove)
        }
        EffectKind::MonsterEscape => PyEffectKind::MonsterEscape(PyEffectKindMonsterEscape),
        EffectKind::MonsterRemove => PyEffectKind::MonsterRemove(PyEffectKindMonsterRemove),
        EffectKind::MonsterSplit { name, .. } => {
            PyEffectKind::MonsterSplit(PyEffectKindMonsterSplit { name: name.into() })
        }
        EffectKind::MonsterSummon { summon } => {
            PyEffectKind::MonsterSummon(PyEffectKindMonsterSummon {
                pool: summon
                    .pool
                    .iter()
                    .map(|&monster_name| monster_name.into())
                    .collect(),
            })
        }
        EffectKind::CardStasisSteal => PyEffectKind::CardStasisSteal(PyEffectKindCardStasisSteal),
        EffectKind::RewardRollCards { bundles, trigger } => {
            PyEffectKind::RewardRollCards(PyEffectKindRewardRollCards {
                bundles,
                trigger: trigger.into(),
            })
        }
        EffectKind::LibraryCardsRoll => {
            PyEffectKind::LibraryCardsRoll(PyEffectKindLibraryCardsRoll)
        }
        EffectKind::NeowCardsRoll {
            colorless,
            rare_only,
        } => PyEffectKind::NeowCardsRoll(PyEffectKindNeowCardsRoll {
            colorless,
            rare_only,
        }),
        // Static defs stage only pool rolls (Cursed Tome's book)
        EffectKind::RewardRollRelic {
            roll: RelicRoll::Pool(pool),
            ..
        } => PyEffectKind::RewardRollRelic(PyEffectKindRewardRollRelic {
            pool: pool.iter().map(|&relic_name| relic_name.into()).collect(),
        }),
        EffectKind::DamageDeal { amount, lifesteal } => {
            PyEffectKind::DamageDeal(PyEffectKindDamageDeal { amount, lifesteal })
        }
        EffectKind::MatchFlipSeen => PyEffectKind::MatchFlipSeen(PyEffectKindMatchFlipSeen),
        EffectKind::MatchFlipUnseen => PyEffectKind::MatchFlipUnseen(PyEffectKindMatchFlipUnseen),
        EffectKind::HalfDeadRebirth => PyEffectKind::HalfDeadRebirth(PyEffectKindHalfDeadRebirth),
        EffectKind::HealthSet { amount } => PyEffectKind::HealthSet(PyEffectKindHealthSet {
            amount: amount.into(),
        }),
        EffectKind::RoomEnter {
            location: Location::BossRoom,
            landing: false,
        } => PyEffectKind::RoomEnter(PyEffectKindRoomEnter),
        EffectKind::PhilosopherStoneProc => {
            PyEffectKind::PhilosopherStoneProc(PyEffectKindPhilosopherStoneProc)
        }
        other => unreachable!(
            "snapshot_effect: unexpected EffectKind on static Card effect: {:?}",
            other
        ),
    }
}
