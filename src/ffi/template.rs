use pyo3::prelude::*;
use strum::EnumCount;
use strum::IntoEnumIterator;

use crate::cards::CardTemplate;
use crate::cards::get_card_template;
use crate::cards::instance_card_from_template;
use crate::events::options_catalog;
use crate::monsters::MonsterMoveTemplate;
use crate::monsters::monster_template;
use crate::monsters::tier_at;
use crate::potions::PotionTemplate;
use crate::potions::get_potion_template;
use crate::potions::instance_potion_from_template;
use crate::relics::relic_template;
use crate::types::CardName;
use crate::types::EventName;
use crate::types::MonsterName;
use crate::types::PotionName;
use crate::types::RelicName;
use crate::utils::entity_requires_target;

use super::card::PyCardColor;
use super::card::PyCardCostKind;
use super::card::PyCardKind;
use super::card::PyCardName;
use super::card::PyCardRarity;
use super::card::PyPlayRestriction;
use super::effect::PyEffectTemplate;
use super::effect::snapshot_effect_template;
use super::event::PyEventName;
use super::modifier::PyModifierKind;
use super::monster::PyIntentKind;
use super::monster::PyMonsterKind;
use super::monster::PyMonsterName;
use super::monster::attack_hit;
use super::potion::PyPotionName;
use super::potion::PyPotionRarity;
use super::relic::PyRelicName;
use super::relic::PyRelicTier;

#[pyclass(
    eq,
    hash,
    frozen,
    get_all,
    name = "CardTemplate",
    module = "slai._slai"
)]
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct PyCardTemplate {
    pub name: PyCardName,
    pub cost_base: u8,
    pub cost_kind: PyCardCostKind,

    // Categorical fields
    pub kind: PyCardKind,
    pub color: PyCardColor,
    pub rarity: PyCardRarity,
    pub play_restriction: PyPlayRestriction,

    // Boolean fields
    pub upgraded: bool,
    pub exhaust: bool,
    pub ethereal: bool,
    pub innate: bool,
    pub requires_target: bool,

    // Effects
    pub effect_templates_play: Vec<PyEffectTemplate>,
    pub effect_templates_discard: Vec<PyEffectTemplate>, // When discarded from the hand
    pub effect_templates_draw: Vec<PyEffectTemplate>,    // When drawn
}

#[pyclass(
    eq,
    hash,
    frozen,
    get_all,
    name = "RelicTemplate",
    module = "slai._slai"
)]
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct PyRelicTemplate {
    pub name: PyRelicName,
    pub tier: PyRelicTier,
    pub effect_templates_combat_start: Vec<PyEffectTemplate>,
    pub effect_templates_turn_start: Vec<PyEffectTemplate>,
    pub effect_templates_turn_end: Vec<PyEffectTemplate>,
    pub effect_templates_combat_end: Vec<PyEffectTemplate>,
    pub effect_templates_pickup: Vec<PyEffectTemplate>,
    pub effect_templates_rest: Vec<PyEffectTemplate>,
    pub counter_reset: i16,
    pub effect_templates_counter: Vec<PyEffectTemplate>,
}

#[pyclass(
    eq,
    hash,
    frozen,
    get_all,
    name = "PotionTemplate",
    module = "slai._slai"
)]
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct PyPotionTemplate {
    pub name: PyPotionName,
    pub rarity: PyPotionRarity,
    pub requires_target: bool,
    pub combat_only: bool,
    pub doubled: bool,
    pub effect_templates: Vec<PyEffectTemplate>,
}

#[pyclass(
    eq,
    hash,
    frozen,
    get_all,
    name = "ModifierSpawnTemplate",
    module = "slai._slai"
)]
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct PyModifierSpawnTemplate {
    pub kind: PyModifierKind,
    pub stacks_min: i16,
    pub stacks_max: i16,
}

#[pyclass(
    eq,
    hash,
    frozen,
    get_all,
    name = "MonsterMoveTemplate",
    module = "slai._slai"
)]
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct PyMonsterMoveTemplate {
    pub name: String,
    pub intent: PyIntentKind,
    pub damage: Option<u16>, // Raw damage, before Strength / Weak / Vulnerable / etc. scaling
    pub instances: Option<u8>,
    pub effect_templates: Vec<PyEffectTemplate>,
}

#[pyclass(
    eq,
    hash,
    frozen,
    get_all,
    name = "MonsterTemplate",
    module = "slai._slai"
)]
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct PyMonsterTemplate {
    pub name: PyMonsterName,
    pub kind: PyMonsterKind,
    pub hp_range: (u16, u16),
    pub block_start: u16,
    pub movesets: Vec<Vec<PyMonsterMoveTemplate>>, // One move table per spawn roll
    pub modifier_spawns: Vec<PyModifierSpawnTemplate>,
}

#[pyclass(
    eq,
    hash,
    frozen,
    get_all,
    name = "EventOptionTemplate",
    module = "slai._slai"
)]
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct PyEventOptionTemplate {
    pub event: PyEventName,
    pub effect_templates: Vec<PyEffectTemplate>,
}

fn template_card(card: &CardTemplate) -> PyCardTemplate {
    let effect_templates = &card.effect_templates_play[..card.effect_templates_play_len as usize];
    PyCardTemplate {
        name: card.name.into(),
        cost_base: card.cost,
        cost_kind: card.cost_kind.into(),
        kind: card.kind.into(),
        color: card.color.into(),
        rarity: card.rarity.into(),
        play_restriction: card.play_restriction.into(),
        upgraded: card.upgraded,
        exhaust: card.exhaust,
        ethereal: card.ethereal,
        innate: card.innate,
        requires_target: entity_requires_target(&instance_card_from_template(card)),
        effect_templates_play: effect_templates
            .iter()
            .map(snapshot_effect_template)
            .collect(),
        effect_templates_discard: card
            .effect_templates_discard
            .iter()
            .map(snapshot_effect_template)
            .collect(),
        effect_templates_draw: card
            .effect_templates_draw
            .iter()
            .map(snapshot_effect_template)
            .collect(),
    }
}

// Every constructible Card in enum declaration order
#[pyfunction]
pub fn get_card_templates() -> Vec<PyCardTemplate> {
    let mut out = Vec::with_capacity(2 * CardName::COUNT);
    for name in CardName::iter() {
        // Normal
        out.push(template_card(get_card_template(name, false)));

        // Upgraded
        let upgraded = get_card_template(name, true);
        if upgraded.upgraded {
            out.push(template_card(upgraded));
        }
    }
    out
}

// Every Relic in enum declaration order
#[pyfunction]
pub fn get_relic_templates() -> Vec<PyRelicTemplate> {
    RelicName::iter()
        .map(|name| {
            let template = relic_template(name);
            PyRelicTemplate {
                name: template.name.into(),
                tier: template.tier.into(),
                effect_templates_combat_start: template
                    .effect_templates_combat_start
                    .iter()
                    .map(snapshot_effect_template)
                    .collect(),
                effect_templates_turn_start: template
                    .effect_templates_turn_start
                    .iter()
                    .map(snapshot_effect_template)
                    .collect(),
                effect_templates_turn_end: template
                    .effect_templates_turn_end
                    .iter()
                    .map(snapshot_effect_template)
                    .collect(),
                effect_templates_combat_end: template
                    .effect_templates_combat_end
                    .iter()
                    .map(snapshot_effect_template)
                    .collect(),
                effect_templates_pickup: template
                    .effect_templates_pickup
                    .iter()
                    .map(snapshot_effect_template)
                    .collect(),
                effect_templates_rest: template
                    .effect_templates_rest
                    .iter()
                    .map(snapshot_effect_template)
                    .collect(),
                counter_reset: template.counter_reset,
                effect_templates_counter: template
                    .effect_templates_counter
                    .iter()
                    .map(snapshot_effect_template)
                    .collect(),
            }
        })
        .collect()
}

// Every Potion in enum declaration order, each followed by its doubled variant when Sacred Bark changes it
#[pyfunction]
pub fn get_potion_templates() -> Vec<PyPotionTemplate> {
    let mut out = Vec::with_capacity(2 * PotionName::COUNT);
    for name in PotionName::iter() {
        // Normal
        out.push(template_potion(get_potion_template(name, false)));

        // Doubled
        let doubled = get_potion_template(name, true);
        if doubled.doubled {
            out.push(template_potion(doubled));
        }
    }
    out
}

fn template_potion(template: &PotionTemplate) -> PyPotionTemplate {
    let entity = instance_potion_from_template(template);
    PyPotionTemplate {
        name: entity.potion_name.into(),
        rarity: entity.potion_rarity.into(),
        requires_target: entity_requires_target(&entity),
        combat_only: entity.potion_combat_only,
        doubled: template.doubled,
        effect_templates: template
            .effect_templates
            .iter()
            .map(snapshot_effect_template)
            .collect(),
    }
}

fn template_monster_move(monster_move_template: &MonsterMoveTemplate) -> PyMonsterMoveTemplate {
    let effect_templates = &monster_move_template.effect_templates
        [..monster_move_template.effect_templates_len as usize];
    let (damage, instances) = attack_hit(
        effect_templates
            .iter()
            .map(|effect_template| effect_template.effect_kind),
    )
    .unzip();

    PyMonsterMoveTemplate {
        name: monster_move_template.name.to_string(),
        intent: monster_move_template.intent.into(),
        damage,
        instances,
        effect_templates: effect_templates
            .iter()
            .map(snapshot_effect_template)
            .collect(),
    }
}

// Every Monster in enum declaration order
#[pyfunction]
pub fn get_monster_templates(ascension: u8) -> Vec<PyMonsterTemplate> {
    MonsterName::iter()
        .map(|name| {
            let template = monster_template(name);
            let movesets = tier_at(template.move_tiers, ascension)
                .expect("`move_tiers` is never empty")
                .iter()
                .map(|moveset| moveset.iter().map(template_monster_move).collect())
                .collect();
            PyMonsterTemplate {
                name: name.into(),
                kind: template.kind.into(),
                hp_range: tier_at(template.health_tiers, ascension)
                    .expect("health_tiers is never empty"),
                block_start: tier_at(template.block_tiers, ascension).unwrap_or(0),
                movesets,
                modifier_spawns: tier_at(template.modifier_tiers, ascension)
                    .unwrap_or(&[])
                    .iter()
                    .map(|spawn| PyModifierSpawnTemplate {
                        kind: spawn.kind.into(),
                        stacks_min: spawn.stacks_min,
                        stacks_max: spawn.stacks_max,
                    })
                    .collect(),
            }
        })
        .collect()
}

// Every Event Option variant reachable at the passed ascension
#[pyfunction]
pub fn get_event_option_templates(ascension: u8) -> Vec<PyEventOptionTemplate> {
    let mut out = Vec::new();
    for name in EventName::iter() {
        for template in options_catalog(name, ascension) {
            out.push(PyEventOptionTemplate {
                event: name.into(),
                effect_templates: template.effect_templates
                    [..template.effect_templates_len as usize]
                    .iter()
                    .map(snapshot_effect_template)
                    .collect(),
            });
        }
    }
    out
}
