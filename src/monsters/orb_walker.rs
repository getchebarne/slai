use crate::effect::EffectKind;
use crate::effect::EffectTemplate;
use crate::effect::ScaledAt;
use crate::effect::TARGET_CHARACTER;
use crate::entity::IntentKind;
use crate::modifier::ModifierKind;
use crate::monsters::MonsterMoveTemplate;
use crate::monsters::MonsterTemplate;
use crate::monsters::make_monster_move_template;
use crate::monsters::modifier_fixed;
use crate::monsters::move_attack;
use crate::types::CardName;
use crate::types::CardPile;
use crate::types::MonsterKind;
use crate::types::MonsterName;
use rand::Rng;

// Laser: the hit, then one Burn into the draw pile and one on top of the discard pile
const fn move_laser(damage: u16) -> MonsterMoveTemplate {
    make_monster_move_template(
        "Laser",
        &[
            EffectTemplate {
                effect_kind: EffectKind::DamagePhysical {
                    amount: damage,
                    instances: 1,
                    lifesteal: false,
                    if_poisoned: false,
                    block_from_hit: false,
                    scaled_at: ScaledAt::Now,
                },
                target_rule: Some(TARGET_CHARACTER),
            },
            EffectTemplate {
                effect_kind: EffectKind::CardAdd {
                    card_name: CardName::Burn,
                    card_pile: CardPile::Draw,
                    count: 1,
                    upgraded: false,
                },
                target_rule: None,
            },
            EffectTemplate {
                effect_kind: EffectKind::CardAdd {
                    card_name: CardName::Burn,
                    card_pile: CardPile::Discard,
                    count: 1,
                    upgraded: false,
                },
                target_rule: None,
            },
        ],
        IntentKind::AttackDebuff,
    )
}

static MOVE_LASER_10: MonsterMoveTemplate = move_laser(10);
static MOVE_LASER_11: MonsterMoveTemplate = move_laser(11);
static MOVE_CLAW_15: MonsterMoveTemplate = move_attack("Claw", 15, 1);
static MOVE_CLAW_16: MonsterMoveTemplate = move_attack("Claw", 16, 1);
static MOVES_ASC0: [MonsterMoveTemplate; 2] = [MOVE_LASER_10, MOVE_CLAW_15];
static MOVES_ASC2: [MonsterMoveTemplate; 2] = [MOVE_LASER_11, MOVE_CLAW_16];

const IDX_MOVE_LASER: usize = 0;
const IDX_MOVE_CLAW: usize = 1;

pub static ORB_WALKER: MonsterTemplate = MonsterTemplate {
    name: MonsterName::OrbWalker,
    kind: MonsterKind::Normal,
    health_tiers: &[(0, (90, 96)), (7, (92, 102))],
    block_tiers: &[],
    move_tiers: &[(0, &[&MOVES_ASC0]), (2, &[&MOVES_ASC2])],
    modifier_tiers: &[
        (0, &[modifier_fixed(ModifierKind::StrengthUp, 3)]),
        (17, &[modifier_fixed(ModifierKind::StrengthUp, 5)]),
    ],
};

pub fn get_next_move_orb_walker(move_history: &[u8], rng: &mut impl Rng) -> usize {
    let roll = rng.random_range(0..=99);
    if roll < 40 {
        if move_history.ends_with(&[IDX_MOVE_CLAW as u8, IDX_MOVE_CLAW as u8]) {
            IDX_MOVE_LASER
        } else {
            IDX_MOVE_CLAW
        }
    } else if move_history.ends_with(&[IDX_MOVE_LASER as u8, IDX_MOVE_LASER as u8]) {
        IDX_MOVE_CLAW
    } else {
        IDX_MOVE_LASER
    }
}
