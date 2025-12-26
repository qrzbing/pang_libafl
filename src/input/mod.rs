//! Input type for Pang, compatible with LibAFL

use std::{
    fmt::Debug,
    hash::{Hash, Hasher},
    sync::Arc,
};

use libafl::inputs::{HasTargetBytes, Input};
use libafl_bolts::{HasLen, ownedref::OwnedSlice};
use serde::{Deserialize, Serialize};

use pang::tree::DerivationTree;

/// Trait for inputs that have a Pang DerivationTree structure
pub trait HasPangStruct {
    /// Get an immutable reference to the structure
    fn structure(&self) -> &Arc<DerivationTree>;

    /// Get a mutable reference to the structure
    fn structure_mut(&mut self) -> &mut Arc<DerivationTree>;
}

/// PangInput has a [`DerivationTree`] structure that can be use for grammar fuzzing.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PangInput {
    /// `structure` is a [`DerivationTree`] that is generated from parsing.
    // #[serde(skip)] // The tree is runtime state, not part of serialization
    structure: Arc<DerivationTree>,
    // /// If [`PangInput`] can be parsed, `has_structure` is true.
    // #[serde(skip)]
    // pub has_structure: bool,
    // /// If [`PangInput`] can not be fully parsed, `regions` contains the partially parsed regions.
    // #[serde(skip)]
    // pub regions: Option<HashMap<String, HashSet<Region>>>,
    // /// If [`PangInput`] has regions, `has_regions` is true.
    // #[serde(skip)]
    // pub has_regions: bool,
}

impl Hash for PangInput {
    fn hash<H: Hasher>(&self, state: &mut H) {
        self.structure.to_bytes().hash(state);
    }
}

impl PartialEq for PangInput {
    fn eq(&self, other: &Self) -> bool {
        self.structure == other.structure
    }
}

impl Eq for PangInput {}

impl Input for PangInput {}

impl HasLen for PangInput {
    fn len(&self) -> usize {
        self.structure.to_bytes().len()
    }
}

impl HasPangStruct for PangInput {
    fn structure(&self) -> &Arc<DerivationTree> {
        &self.structure
    }

    fn structure_mut(&mut self) -> &mut Arc<DerivationTree> {
        &mut self.structure
    }
}

impl PangInput {
    /// Create PangInput from a DerivationTree.
    pub fn from_tree(tree: &Arc<DerivationTree>) -> Self {
        Self {
            // bytes: tree.to_bytes(),
            structure: tree.clone(),
            // has_structure: true,
            // regions: None,
            // has_regions: false,
        }
    }
}

impl HasTargetBytes for PangInput {
    fn target_bytes(&self) -> OwnedSlice<'_, u8> {
        self.structure.to_bytes().into()
    }
}
