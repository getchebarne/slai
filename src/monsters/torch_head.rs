use crate::modifier::ModifierKind;
use crate::monsters::MonsterMoveTemplate;
use crate::monsters::MonsterTemplate;
use crate::monsters::modifier_fixed;
use crate::monsters::move_attack;
use crate::types::MonsterKind;
use crate::types::MonsterName;

static MOVES: [MonsterMoveTemplate; 1] = [move_attack("Tackle", 7, 1)];

pub static TORCH_HEAD: MonsterTemplate = MonsterTemplate {
    name: MonsterName::TorchHead,
    kind: MonsterKind::Normal,
    health_tiers: &[(0, (38, 40)), (9, (40, 45))],
    block_tiers: &[],
    move_tiers: &[(0, &[&MOVES])],
    modifier_tiers: &[(0, &[modifier_fixed(ModifierKind::Minion, 1)])],
};

// Deterministic: always uses Tackle
