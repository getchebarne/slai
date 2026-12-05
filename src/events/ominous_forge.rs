use crate::effect::EffectKind;
use crate::effect::EffectTemplate;
use crate::events::EFFECT_DECK_UPGRADE_SELECT_1;
use crate::events::EFFECT_EVENT_CONSUME;
use crate::events::EOT_LEAVE;
use crate::events::EventOptionTemplate;
use crate::events::bake_options;
use crate::events::deck_has_upgradable;
use crate::events::make_event_option_template;
use crate::game::GameState;
use crate::types::CardName;
use crate::types::CardPile;
use crate::types::RelicName;

// Forge; consume first, so the selection lands over the spent event
const OPTION_FORGE: &[EffectTemplate] = &[EFFECT_EVENT_CONSUME, EFFECT_DECK_UPGRADE_SELECT_1];

// Rummage
const OPTION_RUMMAGE: &[EffectTemplate] = &[
    EffectTemplate {
        effect_kind: EffectKind::RelicGrantSpecific {
            name: RelicName::WarpedTongs,
        },
        target_rule: None,
    },
    EffectTemplate {
        effect_kind: EffectKind::CardAdd {
            card_name: CardName::Pain,
            card_pile: CardPile::Deck,
            count: 1,
            upgraded: false,
        },
        target_rule: None,
    },
    EFFECT_EVENT_CONSUME,
];

// Leave
pub static EOTS_BASE: &[EventOptionTemplate] = &[
    make_event_option_template(OPTION_FORGE),
    make_event_option_template(OPTION_RUMMAGE),
    EOT_LEAVE,
];

pub fn option_available(state: &GameState, idx: usize) -> bool {
    match idx {
        0 => deck_has_upgradable(state),
        1 | 2 => true,
        _ => unreachable!("Ominous forge option out of range: {idx}"),
    }
}

pub fn catalog(_ascension: u8) -> &'static [EventOptionTemplate] {
    EOTS_BASE
}

pub fn spawn(state: &mut GameState) -> Vec<usize> {
    bake_options(state, catalog(state.ascension))
}
