use super::rich::MatchKind;
use crate::index::Field;
use std::marker::PhantomData;

const FIELDS: [Field; 4] = [Field::Title, Field::Heading, Field::Body, Field::Code];
const KINDS: [MatchKind; 4] =
    [MatchKind::Term, MatchKind::Prefix, MatchKind::Fuzzy, MatchKind::Phrase];

pub(super) trait FactStore<'a>: Sized {
    fn new() -> Self;
    fn add(&mut self, term: &'a str, field: Field, kind: MatchKind);
    fn matches(&self) -> Vec<String>;
    fn count(&self) -> usize;
    fn iter(&self) -> impl Iterator<Item = (&'a str, Field, MatchKind)> + '_;
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct MatchReason<'a> {
    term: &'a str,
    field: Field,
    kind: MatchKind,
}

// Keep the previous tuple representation for multi-term, phrase and fuzzy work.
#[derive(Debug)]
pub(super) struct LegacyFacts<'a>(Vec<MatchReason<'a>>);

impl<'a> FactStore<'a> for LegacyFacts<'a> {
    #[inline(always)]
    fn new() -> Self {
        Self(Vec::new())
    }
    fn add(&mut self, term: &'a str, field: Field, kind: MatchKind) {
        let reason = MatchReason { term, field, kind };
        #[cfg(all(target_arch = "aarch64", target_vendor = "apple"))]
        let duplicate = self
            .0
            .iter()
            .any(|known| known.field == field && known.kind == kind && known.term == term);
        #[cfg(not(all(target_arch = "aarch64", target_vendor = "apple")))]
        let duplicate = self.0.contains(&reason);
        if !duplicate {
            self.0.push(reason);
        }
    }
    fn matches(&self) -> Vec<String> {
        let mut matches = Vec::new();
        for reason in &self.0 {
            if !matches.iter().any(|term| term == reason.term) {
                matches.push(reason.term.to_owned());
            }
        }
        matches
    }
    fn count(&self) -> usize {
        self.0.len()
    }
    fn iter(&self) -> impl Iterator<Item = (&'a str, Field, MatchKind)> + '_ {
        self.0.iter().map(|reason| (reason.term, reason.field, reason.kind))
    }
}

// The dispatcher proves that one vocabulary term can contribute. Its complete
// 4-field x 4-kind Boolean set fits inline; no per-candidate allocation is needed.
#[derive(Debug)]
pub(super) struct SingleTermFacts<'a> {
    term: Option<&'a str>,
    mask: u16,
}

impl<'a> FactStore<'a> for SingleTermFacts<'a> {
    #[inline(always)]
    fn new() -> Self {
        Self { term: None, mask: 0 }
    }
    #[inline]
    fn add(&mut self, term: &'a str, field: Field, kind: MatchKind) {
        debug_assert!(self.term.is_none_or(|known| known == term));
        self.term = Some(term);
        self.mask |= fact_bit(field, kind);
    }
    fn matches(&self) -> Vec<String> {
        self.term.map_or_else(Vec::new, |term| vec![term.to_owned()])
    }
    fn count(&self) -> usize {
        usize::try_from(self.mask.count_ones()).unwrap_or(16)
    }
    fn iter(&self) -> impl Iterator<Item = (&'a str, Field, MatchKind)> + '_ {
        self.term.into_iter().flat_map(move |term| {
            FIELDS.into_iter().flat_map(move |field| {
                KINDS.into_iter().filter_map(move |kind| {
                    (self.mask & fact_bit(field, kind) != 0).then_some((term, field, kind))
                })
            })
        })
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

#[derive(Debug)]
pub(super) struct SearchCandidate<'a, F = LegacyFacts<'a>> {
    pub(super) score: f64,
    facts: F,
    borrow: PhantomData<&'a str>,
}
impl<'a, F: FactStore<'a>> SearchCandidate<'a, F> {
    #[inline(always)]
    pub(super) fn new() -> Self {
        Self { score: 0.0, facts: F::new(), borrow: PhantomData }
    }
    #[inline]
    pub(super) fn add_term_match(&mut self, term: &'a str, field: Field, kind: MatchKind) {
        self.facts.add(term, field, kind);
    }
    pub(super) fn add_phrase_match(&mut self, phrase: &'a str, field: Field) {
        self.facts.add(phrase, field, MatchKind::Phrase);
    }
    pub(super) fn matches(&self) -> Vec<String> {
        self.facts.matches()
    }
    pub(super) fn fact_count(&self) -> usize {
        self.facts.count()
    }
    pub(super) fn facts(&self) -> impl Iterator<Item = (&'a str, Field, MatchKind)> + '_ {
        self.facts.iter()
    }
}

#[cfg(test)]
#[path = "facts_tests.rs"]
mod tests;
