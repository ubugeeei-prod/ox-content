use std::num::NonZeroU32;

use super::rich::MatchKind;
use crate::index::Field;

const FIELDS: [Field; 4] = [Field::Title, Field::Heading, Field::Body, Field::Code];
const KINDS: [MatchKind; 4] =
    [MatchKind::Term, MatchKind::Prefix, MatchKind::Fuzzy, MatchKind::Phrase];

#[derive(Debug, Clone, Copy)]
struct TermFacts<'a> {
    term: &'a str,
    mask: NonZeroU32,
}

// The all-ones marker represents an empty inline slot; real facts use only
// the low 16 bits. NonZero gives the two-variant enum a compiler-managed niche.
const EMPTY_MASK: NonZeroU32 = NonZeroU32::MAX;

#[derive(Debug)]
enum Facts<'a> {
    One(TermFacts<'a>),
    Many(Box<[TermFacts<'a>]>),
}

impl Default for Facts<'_> {
    fn default() -> Self {
        Self::One(TermFacts { term: "", mask: EMPTY_MASK })
    }
}

impl<'a> Facts<'a> {
    fn iter(&self) -> std::slice::Iter<'_, TermFacts<'a>> {
        match self {
            Self::One(fact) if fact.mask == EMPTY_MASK => [].iter(),
            Self::One(fact) => std::slice::from_ref(fact).iter(),
            Self::Many(facts) => {
                let used =
                    facts.iter().position(|fact| fact.mask == EMPTY_MASK).unwrap_or(facts.len());
                facts[..used].iter()
            }
        }
    }

    fn add(&mut self, term: &'a str, mask: NonZeroU32) {
        match self {
            Self::One(fact) if fact.mask == EMPTY_MASK => *fact = TermFacts { term, mask },
            Self::One(fact) if fact.term == term => fact.mask |= mask,
            Self::Many(facts) => {
                if let Some(fact) =
                    facts.iter_mut().find(|fact| fact.mask == EMPTY_MASK || fact.term == term)
                {
                    if fact.mask == EMPTY_MASK {
                        *fact = TermFacts { term, mask };
                    } else {
                        fact.mask |= mask;
                    }
                } else {
                    let capacity = facts.len();
                    let mut grown = std::mem::take(facts).into_vec();
                    grown.reserve_exact(capacity);
                    grown.push(TermFacts { term, mask });
                    grown.resize(capacity * 2, TermFacts { term: "", mask: EMPTY_MASK });
                    *facts = grown.into_boxed_slice();
                }
            }
            Self::One(first) => {
                let empty = TermFacts { term: "", mask: EMPTY_MASK };
                *self = Self::Many(Box::new([*first, TermFacts { term, mask }, empty, empty]));
            }
        }
    }
}

fn fact_bit(field: Field, kind: MatchKind) -> NonZeroU32 {
    let field = match field {
        Field::Title => 0,
        Field::Heading => 1,
        Field::Body => 2,
        Field::Code => 3,
    };
    let kind = match kind {
        MatchKind::Term => 0,
        MatchKind::Prefix => 1,
        MatchKind::Fuzzy => 2,
        MatchKind::Phrase => 3,
    };
    NonZeroU32::new(1 << (field * 4 + kind)).unwrap_or(EMPTY_MASK)
}

// The usual single-term candidate keeps all 16 field/kind facts inline.
// Larger queries spill to geometrically grown slots without a query-size limit.
#[derive(Debug, Default)]
pub(super) struct SearchCandidate<'a> {
    pub(super) score: f64,
    facts: Facts<'a>,
}

impl<'a> SearchCandidate<'a> {
    pub(super) fn add_term_match(&mut self, term: &'a str, field: Field, kind: MatchKind) {
        self.facts.add(term, fact_bit(field, kind));
    }

    pub(super) fn add_phrase_match(&mut self, phrase: &'a str, field: Field) {
        self.add_term_match(phrase, field, MatchKind::Phrase);
    }

    pub(super) fn matches(&self) -> Vec<String> {
        self.facts.iter().map(|fact| fact.term.to_owned()).collect()
    }

    pub(super) fn fact_count(&self) -> usize {
        self.facts
            .iter()
            .map(|fact| usize::try_from(fact.mask.get().count_ones()).unwrap_or(16))
            .sum()
    }

    pub(super) fn facts(&self) -> impl Iterator<Item = (&'a str, Field, MatchKind)> + '_ {
        self.facts.iter().flat_map(|fact| {
            FIELDS.into_iter().flat_map(move |field| {
                KINDS.into_iter().filter_map(move |kind| {
                    (fact.mask.get() & fact_bit(field, kind).get() != 0)
                        .then_some((fact.term, field, kind))
                })
            })
        })
    }
}

#[cfg(test)]
#[path = "facts_tests.rs"]
mod tests;
