//! Duplicate Key Mutator.

use std::borrow::Cow;

use libafl::{
    Error,
    corpus::CorpusId,
    mutators::{MutationResult, Mutator},
    state::HasRand,
};
use libafl_bolts::{Named, rands::Rand};
use pang::{new_node, nt};

use crate::input::HasPangStruct;

/// # DupKeyMutator
///
/// A Mutator that duplicate select key.
#[derive(Debug)]
pub struct DupKeyMutator {
    key_name: String,
}

impl DupKeyMutator {
    /// Create a new DupKeyMutator with a given metadata name.
    /// # Arguments
    /// * `key_name` - Name of the key.
    #[must_use]
    pub fn new(key_name: &str) -> Self {
        Self {
            key_name: key_name.to_string(),
        }
    }
}

impl<I, S> Mutator<I, S> for DupKeyMutator
where
    S: HasRand,
    I: HasPangStruct,
{
    fn mutate(&mut self, state: &mut S, input: &mut I) -> Result<MutationResult, Error> {
        let tree = input.structure();
        let key_paths = tree.find_all_paths(&nt(&self.key_name));
        if key_paths.is_empty() {
            return Ok(MutationResult::Skipped);
        }
        let key_path_idx = state.rand_mut().below_or_zero(key_paths.len());
        let key_path = &key_paths[key_path_idx];

        let parent_path = &key_path[..key_path.len() - 1];
        let parent_node = tree.at(parent_path).expect("Can not locate parent node!");

        let child_idx = *key_path.last().expect("No child index found!");
        let children_vec = parent_node.children.as_ref().expect("No children found!");
        let child_node = tree.at(&key_path).expect("Can not locate node!");

        let mut new_children_vec = Vec::with_capacity(children_vec.len() + 1);
        new_children_vec.extend_from_slice(&children_vec[..child_idx]);
        new_children_vec.push(child_node.clone());
        new_children_vec.extend_from_slice(&children_vec[child_idx..]);

        let new_parent_node = new_node(parent_node.symbol.clone(), Some(new_children_vec));

        let new_tree = tree
            .replace_by_path(parent_path, new_parent_node)
            .expect("Replace tree failed!");

        *input.structure_mut() = new_tree;
        return Ok(MutationResult::Mutated);
    }

    fn post_exec(&mut self, _state: &mut S, _new_corpus_id: Option<CorpusId>) -> Result<(), Error> {
        Ok(())
    }
}

impl Named for DupKeyMutator {
    fn name(&self) -> &Cow<'static, str> {
        static NAME: Cow<'static, str> = Cow::Borrowed("DupKeyMutator");
        &NAME
    }
}

#[cfg(test)]
mod tests {
    use libafl::{mutators::HavocScheduledMutator, state::NopState};
    use libafl_bolts::tuples::tuple_list;
    use pang::language::expr_lang;

    use crate::input::PangInput;

    use super::*;

    #[test]
    fn test_dup_key_mutator() {
        let lang = expr_lang();
        let msg = b"(1+2)*3/4-5";
        let tree = lang.parse(msg).expect("Parsed failed!");
        assert_eq!(tree.to_bytes(), msg);

        let mut state = NopState::<PangInput>::new();

        let mut mutator =
            HavocScheduledMutator::with_max_stack_pow(tuple_list!(DupKeyMutator::new("digit")), 0);
        let mut input = PangInput::from_tree(&tree);

        let old_input = tree.to_bytes();
        let old_digit_nums = tree.find_all_paths(&nt("digit")).len();
        assert_eq!(old_digit_nums, 5);

        let res = mutator
            .mutate(&mut state, &mut input)
            .expect("Mutate failed!");
        assert_eq!(res, MutationResult::Mutated);
        assert_ne!(input.structure().to_bytes(), old_input);

        let new_digit_nums = input.structure().find_all_paths(&nt("digit")).len();
        assert_eq!(new_digit_nums, old_digit_nums + 2);
    }
}
