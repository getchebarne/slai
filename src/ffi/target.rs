use pyo3::prelude::*;

use crate::effect::CandidateFilter;
use crate::effect::CandidatePool;
use crate::effect::SelectionKind;
use crate::effect::TargetRule;

use super::macros::flat_variants;
use super::macros::mirror_enum;

mirror_enum!(PyCandidatePool from CandidatePool, "CandidatePool", {
    CardPileHand, Character, Monsters, MonsterSelected, Source, CardPileDiscover, CardPileDeck,
    CardPileDraw, CardPileDiscard, CardPileExhaust,
    CardPileEventRoll, RelicEventRoll, PotionEventRoll,
});

mirror_enum!(PyCandidateFilter from CandidateFilter, "CandidateFilter", {
    Upgradeable, CardKindAttack, CardKindSkill, CardKindPower, CardKindCurse, Costed, NotBottled,
    NotBoundCurse, NotSource, NotSourceUnlessAlone, NotIntangible, NotMinion, Starter,
});

flat_variants!(PySelectionKind as "SelectionKind" {
    All => PySelectionKindAll as "SelectionKindAll",
    Single => PySelectionKindSingle as "SelectionKindSingle",
    Random => PySelectionKindRandom as "SelectionKindRandom" { count: u8 },
    Input => PySelectionKindInput as "SelectionKindInput" { count: u16 },
    InputUpTo => PySelectionKindInputUpTo as "SelectionKindInputUpTo" { count: u16 },
});

impl From<SelectionKind> for PySelectionKind {
    fn from(selection_kind: SelectionKind) -> Self {
        match selection_kind {
            SelectionKind::All => Self::All(PySelectionKindAll),
            SelectionKind::Single => Self::Single(PySelectionKindSingle),
            SelectionKind::Random { count } => Self::Random(PySelectionKindRandom { count }),
            SelectionKind::Input { count } => Self::Input(PySelectionKindInput { count }),
            SelectionKind::InputUpTo { count } => {
                Self::InputUpTo(PySelectionKindInputUpTo { count })
            }
        }
    }
}

#[pyclass(eq, hash, frozen, get_all, name = "Target", module = "slai._slai")]
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct PyTarget {
    pub candidate_pool: PyCandidatePool,
    pub filters: Vec<PyCandidateFilter>,
    pub selection_kind: PySelectionKind,
}

impl From<TargetRule> for PyTarget {
    fn from(target_rule: TargetRule) -> Self {
        Self {
            candidate_pool: target_rule.candidate_pool.into(),
            filters: target_rule
                .filters
                .iter()
                .map(|&filter| filter.into())
                .collect(),
            selection_kind: target_rule.selection_kind.into(),
        }
    }
}
