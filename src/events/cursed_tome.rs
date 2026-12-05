use crate::effect::EffectKind;
use crate::effect::EffectTemplate;
use crate::effect::RelicExclusion;
use crate::effect::RelicRoll;
use crate::events::EFFECT_EVENT_ADVANCE_STAGE;
use crate::events::EFFECT_EVENT_CONSUME;
use crate::events::EOT_LEAVE;
use crate::events::EventOptionTemplate;
use crate::events::bake_options;
use crate::events::health_delta;
use crate::events::make_event_option_template;
use crate::game::GameState;
use crate::types::RelicName;

// The three book Relics; the take-option rolls uniformly among the unowned ones
const BOOK_POOL: &[RelicName] = &[
    RelicName::Necronomicon,
    RelicName::Enchiridion,
    RelicName::NilrysCodex,
];

// Read: open the book and start turning pages
const OPTION_READ: [EffectTemplate; 1] = [EFFECT_EVENT_ADVANCE_STAGE];

// Page 1: 1 HP
const OPTION_PAGE_1: [EffectTemplate; 2] = [health_delta(1), EFFECT_EVENT_ADVANCE_STAGE];

// Page 2: 2 HP
const OPTION_PAGE_2: [EffectTemplate; 2] = [health_delta(2), EFFECT_EVENT_ADVANCE_STAGE];

// Page 3: 3 HP
const OPTION_PAGE_3: [EffectTemplate; 2] = [health_delta(3), EFFECT_EVENT_ADVANCE_STAGE];

// The book is staged as a reward the player may leave; consume first, so it overlays the event
const fn take_book(damage: u16) -> [EffectTemplate; 3] {
    [
        health_delta(damage),
        EFFECT_EVENT_CONSUME,
        EffectTemplate {
            effect_kind: EffectKind::RewardRollRelic {
                roll: RelicRoll::Pool(BOOK_POOL),
                exclusion: RelicExclusion::Unfiltered,
            },
            target_rule: None,
        },
    ]
}

// Take the book: 10 HP for one of the three tomes
const OPTION_TAKE: [EffectTemplate; 3] = take_book(10);

// Take the book at A15+: 15 HP
const OPTION_TAKE_A15: [EffectTemplate; 3] = take_book(15);

// Stop reading: 3 HP and no book
const OPTION_STOP: [EffectTemplate; 2] = [health_delta(3), EFFECT_EVENT_CONSUME];

// Only the take-option varies with ascension
const fn options_for(effect_templates: &'static [EffectTemplate]) -> [EventOptionTemplate; 7] {
    [
        make_event_option_template(&OPTION_READ),
        make_event_option_template(&OPTION_PAGE_1),
        make_event_option_template(&OPTION_PAGE_2),
        make_event_option_template(&OPTION_PAGE_3),
        make_event_option_template(effect_templates),
        make_event_option_template(&OPTION_STOP),
        EOT_LEAVE,
    ]
}

static EOTS_BASE: &[EventOptionTemplate] = &options_for(&OPTION_TAKE);
static EOTS_A15: &[EventOptionTemplate] = &options_for(&OPTION_TAKE_A15);

pub fn catalog(ascension: u8) -> &'static [EventOptionTemplate] {
    if ascension < 15 { EOTS_BASE } else { EOTS_A15 }
}

// Stages: 0 intro, 1-3 pages, 4 the final choice
pub fn option_available(state: &GameState, idx: usize) -> bool {
    let stage = state.event.stage;
    match stage {
        0 => idx == 0 || idx == 6,
        1..=3 => idx == stage as usize,
        _ => idx == 4 || idx == 5,
    }
}

pub fn spawn(state: &mut GameState) -> Vec<usize> {
    bake_options(state, catalog(state.ascension))
}
