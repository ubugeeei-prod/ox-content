use super::rich::MatchKind;
use crate::index::Field;

const FIELDS: [Field; 4] = [Field::Title, Field::Heading, Field::Body, Field::Code];
const KINDS: [MatchKind; 4] =
    [MatchKind::Term, MatchKind::Prefix, MatchKind::Fuzzy, MatchKind::Phrase];

#[derive(Debug, Clone, Copy)]
struct TermFacts<'a> {
    term: &'a str,
    mask: u16,
}

#[derive(Debug, Default)]
enum Facts<'a> {
    #[default]
    Empty,
    One(TermFacts<'a>),
    Many(Vec<TermFacts<'a>>),
}

impl<'a> Facts<'a> {
    fn iter(&self) -> std::slice::Iter<'_, TermFacts<'a>> {
        match self {
            Self::Empty => [].iter(),
            Self::One(fact) => std::slice::from_ref(fact).iter(),
            Self::Many(facts) => facts.iter(),
        }
    }

    fn add(&mut self, term: &'a str, mask: u16) {
        match self {
            Self::Empty => *self = Self::One(TermFacts { term, mask }),
            Self::One(fact) if fact.term == term => fact.mask |= mask,
            Self::Many(facts) => {
                if let Some(fact) = facts.iter_mut().find(|fact| fact.term == term) {
                    fact.mask |= mask;
                } else {
                    facts.push(TermFacts { term, mask });
                }
            }
            Self::One(first) => {
                let mut facts = Vec::with_capacity(4);
                facts.push(*first);
                facts.push(TermFacts { term, mask });
                *self = Self::Many(facts);
            }
        }
    }
}

fn fact_bit(field: Field, kind: MatchKind) -> u16 {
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
    1 << (field * 4 + kind)
}

// The usual single-term candidate keeps all 16 field/kind facts inline.
// Larger queries spill to a vector without imposing any query-size limit.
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
        self.facts.iter().map(|fact| usize::try_from(fact.mask.count_ones()).unwrap_or(16)).sum()
    }

    pub(super) fn facts(&self) -> impl Iterator<Item = (&'a str, Field, MatchKind)> + '_ {
        self.facts.iter().flat_map(|fact| {
            FIELDS.into_iter().flat_map(move |field| {
                KINDS.into_iter().filter_map(move |kind| {
                    (fact.mask & fact_bit(field, kind) != 0).then_some((fact.term, field, kind))
                })
            })
        })
    }
}

#[cfg(test)]
#[path = "facts_tests.rs"]
mod tests;
