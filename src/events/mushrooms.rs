use crate::effect::Amount;
use crate::effect::EffectKind;
use crate::effect::EffectTemplate;
use crate::effect::ReadAt;
use crate::effect::RelicRoll;
use crate::effect::Rounding;
use crate::effect::TARGET_CHARACTER;
use crate::events::EFFECT_EVENT_CONSUME;
use crate::events::EventLoot;
use crate::events::EventOptionTemplate;
use crate::events::bake_options;
use crate::events::make_event_option_template;
use crate::game::GameState;
use crate::types::CardName;
use crate::types::CardPile;
use crate::types::DeltaSign;
use crate::types::MonsterName;
use crate::types::RelicName;

const fn spawn_fungi(slot: usize) -> EffectTemplate {
    EffectTemplate {
        effect_kind: EffectKind::MonsterSpawn {
            name: MonsterName::FungiBeast,
            minion: false,
            slot,
        },
        target_rule: None,
    }
}

// Stomp: fight 3 Fungi Beasts — the reward roll gives gold and an Odd Mushroom
const OPTION_STOMP: &[EffectTemplate] = &[
    spawn_fungi(0),
    spawn_fungi(1),
    spawn_fungi(2),
    EffectTemplate {
        effect_kind: EffectKind::CombatStart { elite: false },
        target_rule: None,
    },
];

// Staked on the Stomp fight; paid out by `fight_loot` when the combat ends
pub const FIGHT_LOOT: EventLoot = EventLoot {
    gold: Some(Amount::Range { min: 20, max: 30 }),
    relics: [Some(RelicRoll::Name(RelicName::OddMushroom)), None],
};

// Eat: heal 25% of the max HP when chosen, not at the open, and become Cursed w/ Parasite
const OPTION_EAT: &[EffectTemplate] = &[
    EffectTemplate {
        effect_kind: EffectKind::HealthDelta {
            sign: DeltaSign::Gain,
            amount: Amount::Relative {
                numerator: 1,
                denominator: 4,
                rounding: Rounding::Truncate,
                read_at: ReadAt::Now,
            },
        },
        target_rule: Some(TARGET_CHARACTER),
    },
    EffectTemplate {
        effect_kind: EffectKind::CardAdd {
            card_name: CardName::Parasite,
            card_pile: CardPile::Deck,
            count: 1,
            upgraded: false,
        },
        target_rule: None,
    },
    EFFECT_EVENT_CONSUME,
];

pub static EOTS_BASE: &[EventOptionTemplate] = &[
    make_event_option_template(OPTION_STOMP),
    make_event_option_template(OPTION_EAT),
];

pub fn catalog(_ascension: u8) -> &'static [EventOptionTemplate] {
    EOTS_BASE
}

pub fn spawn(state: &mut GameState) -> Vec<usize> {
    bake_options(state, catalog(state.ascension))
}

pub fn option_available(_state: &GameState, _idx: usize) -> bool {
    true
}
