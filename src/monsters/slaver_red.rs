use crate::consts::MAX_MONSTER_MOVES;
use crate::entity::IntentKind;
use crate::modifier::ModifierKind;
use crate::monsters::MonsterMoveTemplate;
use crate::monsters::MonsterTemplate;
use crate::monsters::move_attack;
use crate::monsters::move_attack_debuff;
use crate::monsters::move_debuff;
use crate::types::MonsterKind;
use crate::types::MonsterName;
use rand::Rng;

static MOVE_STAB_13: MonsterMoveTemplate = move_attack("Stab", 13, 1);
static MOVE_STAB_14: MonsterMoveTemplate = move_attack("Stab", 14, 1);
static MOVE_ENTANGLE: MonsterMoveTemplate = move_debuff(
    "Entangle",
    ModifierKind::Entangled,
    1,
    IntentKind::DebuffPowerful,
);
static MOVE_SCRAPE_8_VULN_1: MonsterMoveTemplate =
    move_attack_debuff("Scrape", 8, ModifierKind::Vulnerable, 1);
static MOVE_SCRAPE_9_VULN_1: MonsterMoveTemplate =
    move_attack_debuff("Scrape", 9, ModifierKind::Vulnerable, 1);
static MOVE_SCRAPE_9_VULN_2: MonsterMoveTemplate =
    move_attack_debuff("Scrape", 9, ModifierKind::Vulnerable, 2);

static MOVES_ASC0: [MonsterMoveTemplate; 3] = [MOVE_STAB_13, MOVE_ENTANGLE, MOVE_SCRAPE_8_VULN_1];
static MOVES_ASC2: [MonsterMoveTemplate; 3] = [MOVE_STAB_14, MOVE_ENTANGLE, MOVE_SCRAPE_9_VULN_1];
static MOVES_ASC17: [MonsterMoveTemplate; 3] = [MOVE_STAB_14, MOVE_ENTANGLE, MOVE_SCRAPE_9_VULN_2];

const IDX_MOVE_STAB: usize = 0;
pub const IDX_MOVE_ENTANGLE: usize = 1;
const IDX_MOVE_SCRAPE: usize = 2;

pub static SLAVER_RED: MonsterTemplate = MonsterTemplate {
    name: MonsterName::SlaverRed,
    kind: MonsterKind::Normal,
    health_tiers: &[(0, (46, 50)), (7, (48, 52))],
    block_tiers: &[],
    move_tiers: &[
        (0, &[&MOVES_ASC0]),
        (2, &[&MOVES_ASC2]),
        (17, &[&MOVES_ASC17]),
    ],
    modifier_tiers: &[],
};

pub fn get_next_move_slaver_red(
    move_current: Option<usize>,
    move_history: &[u8],
    move_uses: &[u8; MAX_MONSTER_MOVES],
    ascension_level: u8,
    rng: &mut impl Rng,
) -> usize {
    if move_current.is_none() {
        return IDX_MOVE_STAB;
    }
    let used_entangle = move_uses[IDX_MOVE_ENTANGLE] > 0;

    let roll = rng.random_range(0..=99);
    let last_two_stab = move_history.ends_with(&[IDX_MOVE_STAB as u8, IDX_MOVE_STAB as u8]);

    if roll >= 75 && !used_entangle {
        return IDX_MOVE_ENTANGLE;
    }
    if roll >= 55 && used_entangle && !last_two_stab {
        return IDX_MOVE_STAB;
    }
    if ascension_level >= 17 {
        if move_history.last().copied() != Some(IDX_MOVE_SCRAPE as u8) {
            IDX_MOVE_SCRAPE
        } else {
            IDX_MOVE_STAB
        }
    } else if !move_history.ends_with(&[IDX_MOVE_SCRAPE as u8, IDX_MOVE_SCRAPE as u8]) {
        IDX_MOVE_SCRAPE
    } else {
        IDX_MOVE_STAB
    }
}
