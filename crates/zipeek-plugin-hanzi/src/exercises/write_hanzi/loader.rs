use std::{cell::Cell, collections::HashMap, rc::Rc};

use wasm_bindgen_futures::spawn_local;
use yew::prelude::*;
use zipeek_core::Word;
use zipeek_hanzi_writing::is_hanzi_character;
use zipeek_pedagogy::writing::WritingCharacterPolicy;

use zipeek_services::practice::PracticeRepository;
use zipeek_plugin_web::practice::repository::use_practice_repository;


#[derive(Clone, PartialEq)]
struct WritingRequest {
    repository: PracticeRepository,
    vocabulary: HashMap<String, String>,
    seed: u64,
    session_seed: u64,
    ordinal: usize,
    retry: u64,
    policy: WritingCharacterPolicy,
}

#[derive(Clone, Copy, PartialEq)]
pub struct WritingTarget {
    pub character: char,
    pub source_index: usize,
}

#[derive(Clone, PartialEq)]
pub struct PreparedWritingWord {
    pub word: Word,
    pub target: WritingTarget,
}

impl PreparedWritingWord {
    fn prepare(word: Word, policy: WritingCharacterPolicy, seed: u64) -> Option<Self> {
        let targets = word
            .simplified
            .chars()
            .enumerate()
            .filter(|(_, character)| is_hanzi_character(*character) && policy.allows(*character))
            .map(|(source_index, character)| WritingTarget {
                character,
                source_index,
            })
            .collect::<Vec<_>>();
        if targets.is_empty() || targets.len() > 160 {
            None
        } else {
            let target = targets[(seed % targets.len() as u64) as usize];
            Some(Self { word, target })
        }
    }
}

#[derive(Clone)]
pub enum WordPreparation {
    Loading,
    Empty,
    Ready(Rc<PreparedWritingWord>),
    Failed(String),
}

pub struct WritingWord {
    pub identity: u64,
    pub preparation: WordPreparation,
    pub retry: Callback<MouseEvent>,
}

#[hook]
pub fn use_writing_word(
    vocabulary: &HashMap<String, String>,
    seed: u64,
    session_seed: u64,
    ordinal: usize,
    policy: WritingCharacterPolicy,
) -> WritingWord {
    let repository = use_practice_repository();
    let retry = use_state(|| 0_u64);
    let sequence = use_mut_ref(|| 0_u64);
    let request = WritingRequest {
        repository,
        vocabulary: vocabulary.clone(),
        seed,
        session_seed,
        ordinal,
        retry: *retry,
        policy,
    };
    let identity = use_memo(request.clone(), move |_| {
        let mut revision = sequence.borrow_mut();
        *revision = revision.wrapping_add(1);
        *revision
    });
    let loaded = use_state(|| None::<(u64, WordPreparation)>);
    {
        let loaded = loaded.clone();
        use_effect_with((request, *identity), move |(request, identity)| {
            let request = request.clone();
            let identity = *identity;
            let active = Rc::new(Cell::new(true));
            let live = active.clone();
            spawn_local(async move {
                let preparation = match request.repository.load_words(&request.vocabulary, false, Some(request.session_seed))
                    .await
                {
                    Ok(words) => {
                        let mut words = words
                            .into_iter()
                            .filter_map(|word| PreparedWritingWord::prepare(word, request.policy, request.seed))
                            .collect::<Vec<_>>();
                        if words.is_empty() {
                            WordPreparation::Empty
                        } else {
                            words.sort_by_key(|prepared| prepared.word.id);
                            let offset = (request.session_seed % words.len() as u64) as usize;
                            let index = (offset + request.ordinal % words.len()) % words.len();
                            WordPreparation::Ready(Rc::new(words[index].clone()))
                        }
                    }
                    Err(error) => WordPreparation::Failed(error.to_string()),
                };
                if live.get() {
                    loaded.set(Some((identity, preparation)));
                }
            });
            move || active.set(false)
        });
    }
    let preparation = (*loaded)
        .as_ref()
        .filter(|(current, _)| *current == *identity)
        .map(|(_, preparation)| preparation.clone())
        .unwrap_or(WordPreparation::Loading);
    let retry = Callback::from(move |_: MouseEvent| retry.set((*retry).wrapping_add(1)));
    WritingWord {
        identity: *identity,
        preparation,
        retry,
    }
}
