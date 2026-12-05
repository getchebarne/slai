use pyo3::prelude::*;

mod action;
mod cards;
mod character;
mod consts;
mod effect;
mod engine;
mod entity;
mod events;
mod ffi;
mod game;
mod map;
mod modifier;
mod monsters;
mod potions;
mod relics;
mod types;
mod utils;

use ffi::PyAction;
use ffi::PyGameState;
use ffi::from_internal_action;
use ffi::snapshot_state;
use ffi::to_internal_action;
use game::create_game_state;
use game::step;

// GameEnv

#[pyclass(module = "slai._slai")]
struct GameEnv {
    state: game::GameState,
}

#[pymethods]
impl GameEnv {
    #[new]
    #[pyo3(signature = (ascension=0, fast_mode=false, neow=false))]
    fn new(ascension: u8, fast_mode: bool, neow: bool) -> Self {
        // Placeholder seed; consumers must call `reset(seed=...)` before stepping (gymnasium convention)
        let state = create_game_state(ascension, 0, fast_mode, neow);
        GameEnv { state }
    }

    // Start a fresh run. Returns the initial obs
    #[pyo3(signature = (seed=42))]
    fn reset(&mut self, py: Python<'_>, seed: u64) -> PyResult<PyGameState> {
        let asc = self.state.ascension;
        self.state = create_game_state(asc, seed, self.state.fast_mode, self.state.neow);
        snapshot_state(py, &self.state)
    }

    // Apply an action. Returns `(obs, terminated)`; a won run terminates only after Act 3's last boss fight without all three keys, or after the Heart with them
    fn step(&mut self, py: Python<'_>, action: PyAction) -> PyResult<(PyGameState, bool)> {
        let internal =
            to_internal_action(action).map_err(pyo3::exceptions::PyValueError::new_err)?;
        step(&mut self.state, internal).map_err(pyo3::exceptions::PyValueError::new_err)?;
        let obs = snapshot_state(py, &self.state)?;
        Ok((obs, self.state.game_over))
    }

    // Cached at every settle point; empty when game_over
    fn get_legal_actions(&self) -> Vec<PyAction> {
        self.state
            .legal_actions
            .iter()
            .cloned()
            .map(from_internal_action)
            .collect()
    }
}

#[pymodule]
mod _slai {
    use super::consts;

    #[pymodule_export]
    use super::GameEnv;
    // Action layer
    #[pymodule_export]
    use super::ffi::PyAction;
    #[pymodule_export]
    use super::ffi::PyActionType;
    // Snapshot views
    #[pymodule_export]
    use super::ffi::PyCard;
    #[pymodule_export]
    use super::ffi::PyCardPlay;
    #[pymodule_export]
    use super::ffi::PyCharacter;
    #[pymodule_export]
    use super::ffi::PyEffect;
    #[pymodule_export]
    use super::ffi::PyEnergy;
    #[pymodule_export]
    use super::ffi::PyEventOption;
    #[pymodule_export]
    use super::ffi::PyGameState;
    #[pymodule_export]
    use super::ffi::PyIntent;
    #[pymodule_export]
    use super::ffi::PyMap;
    #[pymodule_export]
    use super::ffi::PyModifier;
    #[pymodule_export]
    use super::ffi::PyMonster;
    #[pymodule_export]
    use super::ffi::PyPotion;
    #[pymodule_export]
    use super::ffi::PyRelic;
    #[pymodule_export]
    use super::ffi::PyRoom;
    #[pymodule_export]
    use super::ffi::PyTargetRule;
    // Unit enums
    #[pymodule_export]
    use super::ffi::PyCandidateFilter;
    #[pymodule_export]
    use super::ffi::PyCardColor;
    #[pymodule_export]
    use super::ffi::PyCardKind;
    #[pymodule_export]
    use super::ffi::PyCardName;
    #[pymodule_export]
    use super::ffi::PyCardRarity;
    #[pymodule_export]
    use super::ffi::PyDeltaSign;
    #[pymodule_export]
    use super::ffi::PyIntentKind;
    #[pymodule_export]
    use super::ffi::PyModifierKind;
    #[pymodule_export]
    use super::ffi::PyMonsterEncounter;
    #[pymodule_export]
    use super::ffi::PyMonsterName;
    #[pymodule_export]
    use super::ffi::PyPlayRestriction;
    #[pymodule_export]
    use super::ffi::PyPlaySource;
    #[pymodule_export]
    use super::ffi::PyPotionName;
    #[pymodule_export]
    use super::ffi::PyPotionRarity;
    #[pymodule_export]
    use super::ffi::PyPotionTemplate;
    #[pymodule_export]
    use super::ffi::PyReadAt;
    #[pymodule_export]
    use super::ffi::PyRelicExclusion;
    #[pymodule_export]
    use super::ffi::PyRelicName;
    #[pymodule_export]
    use super::ffi::PyRelicTier;
    #[pymodule_export]
    use super::ffi::PyRoomKind;
    #[pymodule_export]
    use super::ffi::PyRounding;
    // Flat variant classes (Python-side union aliases live in python/slai/__init__.py)
    #[pymodule_export]
    use super::ffi::PyAmountAbsolute;
    #[pymodule_export]
    use super::ffi::PyAmountRange;
    #[pymodule_export]
    use super::ffi::PyAmountRelative;
    #[pymodule_export]
    use super::ffi::PyCandidatePool;
    #[pymodule_export]
    use super::ffi::PyCardCostKindFixed;
    #[pymodule_export]
    use super::ffi::PyCardCostKindGrowsOnDamageInstanceTaken;
    #[pymodule_export]
    use super::ffi::PyCardCostKindMinusDiscardsThisTurn;
    #[pymodule_export]
    use super::ffi::PyCardCostKindXCost;
    #[pymodule_export]
    use super::ffi::PyCardPile;
    #[pymodule_export]
    use super::ffi::PyChest;
    #[pymodule_export]
    use super::ffi::PyChestKind;
    #[pymodule_export]
    use super::ffi::PyCombat;
    #[pymodule_export]
    use super::ffi::PyCostScope;
    #[pymodule_export]
    use super::ffi::PyEffectKindAdventurerSearch;
    #[pymodule_export]
    use super::ffi::PyEffectKindBlockGain;
    #[pymodule_export]
    use super::ffi::PyEffectKindBombArm;
    #[pymodule_export]
    use super::ffi::PyEffectKindBonfireOffer;
    #[pymodule_export]
    use super::ffi::PyEffectKindCardAdd;
    #[pymodule_export]
    use super::ffi::PyEffectKindCardAddRandom;
    #[pymodule_export]
    use super::ffi::PyEffectKindCardAdopt;
    #[pymodule_export]
    use super::ffi::PyEffectKindCardBottle;
    #[pymodule_export]
    use super::ffi::PyEffectKindCardDiscard;
    #[pymodule_export]
    use super::ffi::PyEffectKindCardDiscoverRoll;
    #[pymodule_export]
    use super::ffi::PyEffectKindCardDiscoverSelect;
    #[pymodule_export]
    use super::ffi::PyEffectKindCardDraw;
    #[pymodule_export]
    use super::ffi::PyEffectKindCardDrawIfNoAttacks;
    #[pymodule_export]
    use super::ffi::PyEffectKindCardDrawUpTo;
    #[pymodule_export]
    use super::ffi::PyEffectKindCardDuplicate;
    #[pymodule_export]
    use super::ffi::PyEffectKindCardExhaust;
    #[pymodule_export]
    use super::ffi::PyEffectKindCardMove;
    #[pymodule_export]
    use super::ffi::PyEffectKindCardNightmareSelect;
    #[pymodule_export]
    use super::ffi::PyEffectKindCardPileEventRollClear;
    #[pymodule_export]
    use super::ffi::PyEffectKindCardPlayFromCardPileDrawTop;
    #[pymodule_export]
    use super::ffi::PyEffectKindCardPurge;
    #[pymodule_export]
    use super::ffi::PyEffectKindCardRetain;
    #[pymodule_export]
    use super::ffi::PyEffectKindCardSetupSelect;
    #[pymodule_export]
    use super::ffi::PyEffectKindCardStasisSteal;
    #[pymodule_export]
    use super::ffi::PyEffectKindCardTransform;
    #[pymodule_export]
    use super::ffi::PyEffectKindCardUpgrade;
    #[pymodule_export]
    use super::ffi::PyEffectKindCombatEnd;
    #[pymodule_export]
    use super::ffi::PyEffectKindCombatStart;
    #[pymodule_export]
    use super::ffi::PyEffectKindDamageDeal;
    #[pymodule_export]
    use super::ffi::PyEffectKindDamageFinisher;
    #[pymodule_export]
    use super::ffi::PyEffectKindDamageFlechettes;
    #[pymodule_export]
    use super::ffi::PyEffectKindDamageMindBlast;
    #[pymodule_export]
    use super::ffi::PyEffectKindDamagePhysical;
    #[pymodule_export]
    use super::ffi::PyEffectKindDebuffsClear;
    #[pymodule_export]
    use super::ffi::PyEffectKindDistractionAdd;
    #[pymodule_export]
    use super::ffi::PyEffectKindEnergyDelta;
    #[pymodule_export]
    use super::ffi::PyEffectKindEscapePlanCheck;
    #[pymodule_export]
    use super::ffi::PyEffectKindEventAdvanceStage;
    #[pymodule_export]
    use super::ffi::PyEffectKindEventClose;
    #[pymodule_export]
    use super::ffi::PyEffectKindEventConsume;
    #[pymodule_export]
    use super::ffi::PyEffectKindGamble;
    #[pymodule_export]
    use super::ffi::PyEffectKindGlassKnifeDecay;
    #[pymodule_export]
    use super::ffi::PyEffectKindGoldDelta;
    #[pymodule_export]
    use super::ffi::PyEffectKindHalfDeadRebirth;
    #[pymodule_export]
    use super::ffi::PyEffectKindHandOfGreedProc;
    #[pymodule_export]
    use super::ffi::PyEffectKindHealthDelta;
    #[pymodule_export]
    use super::ffi::PyEffectKindHealthSet;
    #[pymodule_export]
    use super::ffi::PyEffectKindHeelHookProc;
    #[pymodule_export]
    use super::ffi::PyEffectKindHexaghostBurnIncrease;
    #[pymodule_export]
    use super::ffi::PyEffectKindJoustBet;
    #[pymodule_export]
    use super::ffi::PyEffectKindKnowingSkullCostBump;
    #[pymodule_export]
    use super::ffi::PyEffectKindLibraryCardsRoll;
    #[pymodule_export]
    use super::ffi::PyEffectKindLifestealHeal;
    #[pymodule_export]
    use super::ffi::PyEffectKindMatchFlipSeen;
    #[pymodule_export]
    use super::ffi::PyEffectKindMatchFlipUnseen;
    #[pymodule_export]
    use super::ffi::PyEffectKindMausoleumOpen;
    #[pymodule_export]
    use super::ffi::PyEffectKindMaxHealthDelta;
    #[pymodule_export]
    use super::ffi::PyEffectKindModifierDelta;
    #[pymodule_export]
    use super::ffi::PyEffectKindModifierMultiply;
    #[pymodule_export]
    use super::ffi::PyEffectKindModifierRemove;
    #[pymodule_export]
    use super::ffi::PyEffectKindModifierStrengthNegativeRemove;
    #[pymodule_export]
    use super::ffi::PyEffectKindMonsterEscape;
    #[pymodule_export]
    use super::ffi::PyEffectKindMonsterRemove;
    #[pymodule_export]
    use super::ffi::PyEffectKindMonsterSpawn;
    #[pymodule_export]
    use super::ffi::PyEffectKindMonsterSplit;
    #[pymodule_export]
    use super::ffi::PyEffectKindMonsterSummon;
    #[pymodule_export]
    use super::ffi::PyEffectKindNeowCardsRoll;
    #[pymodule_export]
    use super::ffi::PyEffectKindPhilosopherStoneProc;
    #[pymodule_export]
    use super::ffi::PyEffectKindPotionAddRandom;
    #[pymodule_export]
    use super::ffi::PyEffectKindPotionDiscard;
    #[pymodule_export]
    use super::ffi::PyEffectKindRelicGrantPool;
    #[pymodule_export]
    use super::ffi::PyEffectKindRelicGrantRandom;
    #[pymodule_export]
    use super::ffi::PyEffectKindRelicGrantSpecific;
    #[pymodule_export]
    use super::ffi::PyEffectKindRelicLose;
    #[pymodule_export]
    use super::ffi::PyEffectKindRestSmith;
    #[pymodule_export]
    use super::ffi::PyEffectKindRestToke;
    #[pymodule_export]
    use super::ffi::PyEffectKindRewardRollCards;
    #[pymodule_export]
    use super::ffi::PyEffectKindRewardRollGold;
    #[pymodule_export]
    use super::ffi::PyEffectKindRewardRollPotions;
    #[pymodule_export]
    use super::ffi::PyEffectKindRewardRollRelic;
    #[pymodule_export]
    use super::ffi::PyEffectKindRitualDaggerProc;
    #[pymodule_export]
    use super::ffi::PyEffectKindRoomEnter;
    #[pymodule_export]
    use super::ffi::PyEffectKindScrapOozeReach;
    #[pymodule_export]
    use super::ffi::PyEffectKindSetCostOverride;
    #[pymodule_export]
    use super::ffi::PyEffectKindShuffleCardPileDiscardIntoCardPileDraw;
    #[pymodule_export]
    use super::ffi::PyEffectKindSkewerProc;
    #[pymodule_export]
    use super::ffi::PyEffectKindSneakyStrikeProc;
    #[pymodule_export]
    use super::ffi::PyEffectKindStormOfSteelProc;
    #[pymodule_export]
    use super::ffi::PyEffectKindStrengthLoseTemp;
    #[pymodule_export]
    use super::ffi::PyEffectKindUnloadDiscard;
    #[pymodule_export]
    use super::ffi::PyEffectKindWheelSpin;
    #[pymodule_export]
    use super::ffi::PyEvent;
    #[pymodule_export]
    use super::ffi::PyLocationBossRoom;
    #[pymodule_export]
    use super::ffi::PyLocationBossTreasure;
    #[pymodule_export]
    use super::ffi::PyLocationOverworld;
    #[pymodule_export]
    use super::ffi::PyLocationStart;
    #[pymodule_export]
    use super::ffi::PyLocationVictory;
    #[pymodule_export]
    use super::ffi::PyRestSite;
    #[pymodule_export]
    use super::ffi::PyReward;
    #[pymodule_export]
    use super::ffi::PyRewardRollTrigger;
    #[pymodule_export]
    use super::ffi::PySelectionKindAll;
    #[pymodule_export]
    use super::ffi::PySelectionKindInput;
    #[pymodule_export]
    use super::ffi::PySelectionKindInputUpTo;
    #[pymodule_export]
    use super::ffi::PySelectionKindRandom;
    #[pymodule_export]
    use super::ffi::PySelectionKindSingle;
    #[pymodule_export]
    use super::ffi::PyShop;
    #[pymodule_export]
    use super::ffi::PyTargetResolve;
    // Content catalog: template classes + state-free enumeration functions
    #[pymodule_export]
    use super::ffi::PyCardTemplate;
    #[pymodule_export]
    use super::ffi::PyEffectTemplate;
    #[pymodule_export]
    use super::ffi::PyEventName;
    #[pymodule_export]
    use super::ffi::PyEventOptionTemplate;
    #[pymodule_export]
    use super::ffi::PyModifierSpawnTemplate;
    #[pymodule_export]
    use super::ffi::PyMonsterKind;
    #[pymodule_export]
    use super::ffi::PyMonsterMoveTemplate;
    #[pymodule_export]
    use super::ffi::PyMonsterTemplate;
    #[pymodule_export]
    use super::ffi::PyRelicTemplate;
    #[pymodule_export]
    use super::ffi::template::get_card_templates;
    #[pymodule_export]
    use super::ffi::template::get_event_option_templates;
    #[pymodule_export]
    use super::ffi::template::get_monster_templates;
    #[pymodule_export]
    use super::ffi::template::get_potion_templates;
    #[pymodule_export]
    use super::ffi::template::get_relic_templates;

    // Constants surface
    #[pymodule_export]
    const ENERGY_MAX_BASE: u16 = consts::ENERGY_MAX_BASE;

    // Neow's boss swap and one boss Relic per boss chest each give at most +1 energy
    #[pymodule_export]
    const MAX_ENERGY_MAX: u16 = consts::ENERGY_MAX_BASE + 1 + consts::ACT_LAST_BOSS_CHEST as u16;

    #[pymodule_export]
    const MAX_MOVE_HISTORY: usize = consts::MAX_MOVE_HISTORY;
    #[pymodule_export]
    const NUM_ENCOUNTERS_EASY_ACT1: usize = consts::NUM_ENCOUNTERS_EASY_ACT1;
    #[pymodule_export]
    const TIME_WARP_PLAYS: i16 = consts::TIME_WARP_PLAYS;
    #[pymodule_export]
    const PANACHE_PLAYS: u8 = consts::PANACHE_PLAYS;
    #[pymodule_export]
    const MAX_NORMALITY_PLAYS: u16 = consts::NORMALITY_PLAYS_MAX;
    #[pymodule_export]
    const MAX_VELVET_CHOKER_PLAYS: i16 = consts::VELVET_CHOKER_PLAYS_MAX;
    #[pymodule_export]
    const MAX_POCKETWATCH_PLAYS: i16 = consts::POCKETWATCH_PLAYS_MAX;
    #[pymodule_export]
    const ORICHALCUM_BLOCK: u16 = consts::ORICHALCUM_BLOCK;
    #[pymodule_export]
    const MIN_BOOT_DAMAGE: u16 = consts::BOOT_DAMAGE_MIN;
    #[pymodule_export]
    const MAX_BOOT_DAMAGE: u16 = consts::BOOT_DAMAGE_MAX;
    #[pymodule_export]
    const BOOT_DAMAGE_LANDED: u16 = consts::BOOT_DAMAGE_LANDED;
    #[pymodule_export]
    const MIN_TORII_DAMAGE: u16 = consts::TORII_DAMAGE_MIN;
    #[pymodule_export]
    const MAX_TORII_DAMAGE: u16 = consts::TORII_DAMAGE_MAX;
    #[pymodule_export]
    const TORII_DAMAGE_LANDED: u16 = consts::TORII_DAMAGE_LANDED;
    #[pymodule_export]
    const BURN_DAMAGE: u16 = consts::BURN_DAMAGE;
    #[pymodule_export]
    const BURN_DAMAGE_UPGRADED: u16 = consts::BURN_DAMAGE_UPGRADED;
    #[pymodule_export]
    const DECAY_DAMAGE: u16 = consts::DECAY_DAMAGE;
    #[pymodule_export]
    const EXPLOSIVE_DAMAGE: u16 = consts::EXPLOSIVE_DAMAGE;
    #[pymodule_export]
    const NUM_CHEMICAL_X_REPEATS: usize = consts::CHEMICAL_X_REPEATS;
    #[pymodule_export]
    const MAX_MONSTERS: usize = consts::MAX_MONSTERS;
    #[pymodule_export]
    const MAX_SIZE_CARD_PILE_HAND: usize = consts::MAX_SIZE_CARD_PILE_HAND;

    // Capacity: base 3 plus Question Card's +1; the roll base is CARD_REWARD_BASE_COUNT
    #[pymodule_export]
    const MAX_COMBAT_CARD_REWARD: usize = 4;
    const _: () = assert!(consts::CARD_REWARD_BASE_COUNT + 1 <= MAX_COMBAT_CARD_REWARD);

    #[pymodule_export]
    const MAX_REWARD_CARD_BUNDLES: usize = consts::ORRERY_BUNDLE_COUNT;
    #[pymodule_export]
    const NUM_CAULDRON_POTIONS: usize = consts::CAULDRON_POTION_COUNT;

    // Event roll-pool stakes: the widest offer any event places in `id_roll_*`
    #[pymodule_export]
    const MAX_SIZE_CARD_PILE_EVENT_ROLL: usize = consts::LIBRARY_CARD_COUNT; // The Library
    const _: () =
        assert!(2 * consts::MATCH_AND_KEEP_ATTEMPTS as usize <= MAX_SIZE_CARD_PILE_EVENT_ROLL);
    #[pymodule_export]
    const MAX_SIZE_RELIC_EVENT_ROLL: usize = 2; // N'loth's two owned relics
    #[pymodule_export]
    const MAX_SIZE_POTION_EVENT_ROLL: usize = 1; // We Meet Again

    #[pymodule_export]
    const MAX_POTION_SLOTS: usize = consts::POTION_SLOTS_MAX;
    #[pymodule_export]
    const NUM_BOSS_RELIC_REWARDS: usize = consts::BOSS_RELIC_REWARD_COUNT;
    #[pymodule_export]
    const SHOP_SLOTS_CARD_TOTAL: usize = consts::SHOP_SLOTS_CARD_TOTAL;
    #[pymodule_export]
    const SHOP_SLOTS_RELIC: usize = consts::SHOP_SLOTS_RELIC;
    #[pymodule_export]
    const SHOP_SLOTS_POTION: usize = consts::SHOP_SLOTS_POTION;
    #[pymodule_export]
    const NUM_DISCOVER_ROLLS: u8 = consts::DISCOVER_ROLL_COUNT;
    #[pymodule_export]
    const BOMB_FUSE_TURNS: u8 = consts::BOMB_FUSE_TURNS;
    #[pymodule_export]
    const FACTOR_VULN: f32 = consts::FACTOR_VULN;
    #[pymodule_export]
    const HEXAGHOST_DIVIDER_HITS: u8 = consts::HEXAGHOST_DIVIDER_HITS;
    #[pymodule_export]
    const HEXAGHOST_DIVIDER_DIVISOR: u16 = consts::HEXAGHOST_DIVIDER_DIVISOR;
    #[pymodule_export]
    const MAP_HEIGHT: usize = consts::MAP_HEIGHT;

    // The last act a run can reach; without all three keys the run ends at Act 3's last boss
    #[pymodule_export]
    const ACT_FINAL: u8 = 4;

    // The top Ascension
    #[pymodule_export]
    const MAX_ASCENSION: u8 = 20;

    #[pymodule_export]
    const MAP_WIDTH: usize = consts::MAP_WIDTH;
    #[pymodule_export]
    const MAP_ROW_TREASURE: usize = consts::MAP_ROW_TREASURE;
    #[pymodule_export]
    const CARD_REWARD_ROLL_OFFSET_BASE: i8 = consts::CARD_REWARD_ROLL_OFFSET_BASE;
    #[pymodule_export]
    const MIN_CARD_REWARD_ROLL_OFFSET: i8 = consts::CARD_REWARD_ROLL_OFFSET_MIN;
    #[pymodule_export]
    const POTION_DROP_CHANCE_BASE: i32 = consts::POTION_DROP_CHANCE_BASE;
    #[pymodule_export]
    const MATCH_AND_KEEP_ATTEMPTS: u8 = consts::MATCH_AND_KEEP_ATTEMPTS;
    #[pymodule_export]
    const NUM_MATCH_AND_KEEP_CARDS: usize =
        consts::MATCH_AND_KEEP_NAME_COUNT * consts::MATCH_AND_KEEP_COPIES;

    // Derived stock-price ceilings, post-A16 markup, pre-discount (discounts only lower)
    #[pymodule_export]
    const MAX_SHOP_PRICE_CARD: u16 = consts::bump_price_a16(price_sup(
        consts::SHOP_PRICE_CARD_RARE * consts::SHOP_PRICE_COLORLESS_NUMER
            / consts::SHOP_PRICE_COLORLESS_DENOM,
        consts::SHOP_PRICE_CARD_VARIANCE_MAX,
    ));

    // Circlet's Special price stays out: it reaches a shelf only once the Rare pool is spent
    #[pymodule_export]
    const MAX_SHOP_PRICE_RELIC: u16 = consts::bump_price_a16(price_sup(
        consts::SHOP_PRICE_RELIC_RARE,
        consts::SHOP_PRICE_RELIC_POTION_VARIANCE_MAX,
    ));
    #[pymodule_export]
    const MAX_SHOP_PRICE_POTION: u16 = consts::bump_price_a16(price_sup(
        consts::SHOP_PRICE_POTION_RARE,
        consts::SHOP_PRICE_RELIC_POTION_VARIANCE_MAX,
    ));

    // Largest price the half-open variance roll in engine/shop.rs can produce
    const fn price_sup(base: u16, variance_max: f32) -> u16 {
        let max = base as f32 * variance_max;
        let truncated = max as u16;

        if truncated as f32 == max {
            truncated - 1
        } else {
            truncated
        }
    }
}
