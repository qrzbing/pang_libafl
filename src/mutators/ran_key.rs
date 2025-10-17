//! Random Key Mutator.

use std::borrow::Cow;

use libafl::{
    Error, HasNamedMetadata,
    corpus::CorpusId,
    mutators::{MutationResult, Mutator},
    state::HasRand,
};
use libafl_bolts::{Named, rands::Rand};
use pang::{new_node, nt, t_bytes_val};

use crate::{input::HasPangStruct, mutators::helper::get_random_from_tokens};

/// # RanKeyMutator
///
/// A Mutator that replace a NonTerminal node with a random key from named metadata.
#[derive(Debug)]
pub struct RanKeyMutator {
    metadata_name: String,
}

impl RanKeyMutator {
    /// Create a new RanKeyMutator with a given metadata name.
    /// # Arguments
    /// * `metadata_name` - Name of the metadata which contains tokens.
    #[must_use]
    pub fn new(metadata_name: &str) -> Self {
        Self {
            metadata_name: metadata_name.to_string(),
        }
    }
}

impl<I, S> Mutator<I, S> for RanKeyMutator
where
    S: HasRand + HasNamedMetadata,
    I: HasPangStruct,
{
    fn mutate(&mut self, state: &mut S, input: &mut I) -> Result<MutationResult, Error> {
        let tree = input.structure();
        let key_paths = tree.find_all_paths(&nt(&self.metadata_name));
        if key_paths.is_empty() {
            return Ok(MutationResult::Skipped);
        }
        let key_path_idx = state.rand_mut().below_or_zero(key_paths.len());
        let key_path = &key_paths[key_path_idx];

        // We assume that NonTerminal has only one child.
        let mut val_path = vec![];
        val_path.extend_from_slice(key_path);
        val_path.extend_from_slice(&[0]);

        let Some(val_from_tokens) = get_random_from_tokens(state, &self.metadata_name) else {
            return Ok(MutationResult::Skipped);
        };

        let new_val_node = new_node(t_bytes_val(&val_from_tokens), Some(vec![]));
        let new_tree = tree
            .replace_by_path(&val_path, new_val_node)
            .expect("Replace tree failed!");

        *input.structure_mut() = new_tree;
        return Ok(MutationResult::Mutated);
    }

    fn post_exec(&mut self, _state: &mut S, _new_corpus_id: Option<CorpusId>) -> Result<(), Error> {
        Ok(())
    }
}

impl Named for RanKeyMutator {
    fn name(&self) -> &Cow<'static, str> {
        static NAME: Cow<'static, str> = Cow::Borrowed("RanKeyMutator");
        &NAME
    }
}

#[cfg(test)]
mod tests {
    use libafl::{
        mutators::{HavocScheduledMutator, Tokens},
        state::NopState,
    };
    use libafl_bolts::tuples::tuple_list;
    use pang::language::expr_lang;

    use crate::input::PangInput;

    use super::*;

    #[test]
    fn test_ran_key_mutator() {
        let lang = expr_lang();
        let msg = b"(1+2)*3/4-5";
        let tree = lang.parse(msg).expect("Parsed failed!");
        assert_eq!(tree.to_bytes(), msg);

        let mut state = NopState::<PangInput>::new();
        state.add_named_metadata(
            "digit",
            Tokens::from([
                b"IHDR".to_vec(),
                b"IDAT".to_vec(),
                b"PLTE".to_vec(),
                b"IEND".to_vec(),
            ]),
        );

        let mut mutator = HavocScheduledMutator::new(tuple_list!(RanKeyMutator::new("digit")));
        let mut input = PangInput::from_tree(&tree);

        let old_input = tree.to_bytes();

        let res = mutator
            .mutate(&mut state, &mut input)
            .expect("Mutate failed!");
        assert_eq!(res, MutationResult::Mutated);
        assert_ne!(input.structure().to_bytes(), old_input);
    }
}
