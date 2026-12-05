use crate::consts::MAX_MONSTER_MOVES;
use crate::modifier::ModifierKind;
use crate::monsters::MonsterMoveTemplate;
use crate::monsters::MonsterTemplate;
use crate::monsters::move_attack;
use crate::monsters::move_attack_debuff;
use crate::monsters::move_buff;
use crate::types::MonsterKind;
use crate::types::MonsterName;
use rand::Rng;

static MOVE_BELLOW_2: MonsterMoveTemplate = move_buff("Bellow", ModifierKind::Enrage, 2);
static MOVE_BELLOW_3: MonsterMoveTemplate = move_buff("Bellow", ModifierKind::Enrage, 3);
static MOVE_BULL_RUSH_14: MonsterMoveTemplate = move_attack("Bull Rush", 14, 1);
static MOVE_BULL_RUSH_16: MonsterMoveTemplate = move_attack("Bull Rush", 16, 1);
static MOVE_SKULL_BASH_6: MonsterMoveTemplate =
    move_attack_debuff("Skull Bash", 6, ModifierKind::Vulnerable, 2);
static MOVE_SKULL_BASH_8: MonsterMoveTemplate =
    move_attack_debuff("Skull Bash", 8, ModifierKind::Vulnerable, 2);

static MOVES_ASC0: [MonsterMoveTemplate; 3] = [MOVE_BELLOW_2, MOVE_BULL_RUSH_14, MOVE_SKULL_BASH_6];
static MOVES_ASC3: [MonsterMoveTemplate; 3] = [MOVE_BELLOW_2, MOVE_BULL_RUSH_16, MOVE_SKULL_BASH_8];
static MOVES_ASC18: [MonsterMoveTemplate; 3] =
    [MOVE_BELLOW_3, MOVE_BULL_RUSH_16, MOVE_SKULL_BASH_8];

const IDX_MOVE_BELLOW: usize = 0;
const IDX_MOVE_BULL_RUSH: usize = 1;
const IDX_MOVE_SKULL_BASH: usize = 2;

pub static GREMLIN_NOB: MonsterTemplate = MonsterTemplate {
    name: MonsterName::GremlinNob,
    kind: MonsterKind::Elite,
    health_tiers: &[(0, (82, 86)), (8, (85, 90))],
    block_tiers: &[],
    move_tiers: &[
        (0, &[&MOVES_ASC0]),
        (3, &[&MOVES_ASC3]),
        (18, &[&MOVES_ASC18]),
    ],
    modifier_tiers: &[],
};

pub fn get_next_move_gremlin_nob(
    move_history: &[u8],
    move_uses: &[u8; MAX_MONSTER_MOVES],
    ascension_level: u8,
    rng: &mut impl Rng,
) -> usize {
    // First turn: always Bellow
    if move_uses[IDX_MOVE_BELLOW] == 0 {
        return IDX_MOVE_BELLOW;
    }

    if ascension_level >= 18 {
        // Skull Bash if neither of the last two moves was Skull Bash
        let move_last = move_history.last().copied();
        let last_before = if move_history.len() >= 2 {
            Some(move_history[move_history.len() - 2])
        } else {
            None
        };
        let recent_skull_bash = move_last == Some(IDX_MOVE_SKULL_BASH as u8)
            || last_before == Some(IDX_MOVE_SKULL_BASH as u8);
        if !recent_skull_bash {
            return IDX_MOVE_SKULL_BASH;
        }
        IDX_MOVE_BULL_RUSH
    } else {
        // Asc 0–17: 33% Skull Bash; else Bull Rush with no-3-in-a-row constraint
        let roll = rng.random_range(0..=99);
        if roll < 33 {
            return IDX_MOVE_SKULL_BASH;
        }
        if move_history.ends_with(&[IDX_MOVE_BULL_RUSH as u8, IDX_MOVE_BULL_RUSH as u8]) {
            IDX_MOVE_SKULL_BASH
        } else {
            IDX_MOVE_BULL_RUSH
        }
    }
}
