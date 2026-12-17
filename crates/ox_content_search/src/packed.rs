//! Versioned wire format. Pairs are document gaps and (frequency - 1) * 4 + field.
//! One posting per term per document makes list length / 2 the exact df.
use crate::{Field, Posting, SearchDocument, SearchIndex};
use rustc_hash::FxHashMap;
use serde::{
    Deserialize, Serialize, Serializer,
    ser::{SerializeMap, SerializeSeq},
};
use serde_json::Error;

struct Pairs<'a>(&'a [Posting]);
impl Serialize for Pairs<'_> {
    fn serialize<S: Serializer>(&self, s: S) -> Result<S::Ok, S::Error> {
        let mut seq = s.serialize_seq(Some(self.0.len() * 2))?;
        let mut previous = 0;
        for (i, p) in self.0.iter().enumerate() {
            if p.tf == 0 || (i != 0 && p.doc_idx <= previous) {
                return Err(serde::ser::Error::custom("invalid posting order or frequency"));
            }
            let field = match p.field {
                Field::Body => 0,
                Field::Title => 1,
                Field::Heading => 2,
                Field::Code => 3,
            };
            seq.serialize_element(&(p.doc_idx - previous))?;
            seq.serialize_element(&(u64::from(p.tf - 1) * 4 + field))?;
            previous = p.doc_idx;
        }
        seq.end()
    }
}

struct Lists<'a>(&'a SearchIndex);
impl Serialize for Lists<'_> {
    fn serialize<S: Serializer>(&self, s: S) -> Result<S::Ok, S::Error> {
        let mut map = s.serialize_map(Some(self.0.index.len()))?;
        for (term, list) in &self.0.index {
            map.serialize_entry(term, &Pairs(list))?;
        }
        map.end()
    }
}

#[derive(Serialize)]
struct Encoded<'a> {
    packed: u8,
    documents: &'a [SearchDocument],
    index: Lists<'a>,
    avg_dl: f64,
    doc_count: usize,
}
#[derive(Deserialize)]
struct Input {
    packed: u8,
    documents: Vec<SearchDocument>,
    index: FxHashMap<String, Vec<u64>>,
    avg_dl: f64,
    doc_count: usize,
}

impl SearchIndex {
    /// Serialize builder output without duplicating vocabulary or allocating posting objects.
    pub fn to_packed_json(&self) -> Result<String, Error> {
        serde_json::to_string(&Encoded {
            packed: 1,
            documents: &self.documents,
            index: Lists(self),
            avg_dl: self.avg_dl,
            doc_count: self.doc_count,
        })
    }

    pub(crate) fn decode_packed(json: &str) -> Result<Self, Error> {
        let input: Input = serde_json::from_str(json)?;
        let invalid = || <Error as serde::de::Error>::custom("invalid packed search index");
        if input.packed != 1 || input.doc_count != input.documents.len() {
            return Err(invalid());
        }
        let mut index = FxHashMap::default();
        let mut df = FxHashMap::default();
        for (term, list) in input.index {
            if list.len() % 2 != 0 {
                return Err(invalid());
            }
            let mut postings = Vec::with_capacity(list.len() / 2);
            let mut doc_idx = 0usize;
            for pair in list.as_chunks::<2>().0 {
                let delta = usize::try_from(pair[0]).map_err(|_| invalid())?;
                if delta == 0 && !postings.is_empty() {
                    return Err(invalid());
                }
                doc_idx = doc_idx
                    .checked_add(delta)
                    .filter(|&i| i < input.doc_count)
                    .ok_or_else(invalid)?;
                let tf = u32::try_from(pair[1] / 4 + 1).map_err(|_| invalid())?;
                let field = [Field::Body, Field::Title, Field::Heading, Field::Code]
                    [(pair[1] % 4) as usize];
                postings.push(Posting { doc_idx, tf, field });
            }
            df.insert(term.clone(), postings.len());
            index.insert(term, postings);
        }
        Ok(Self {
            index,
            df,
            documents: input.documents,
            doc_count: input.doc_count,
            avg_dl: input.avg_dl,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn packed_round_trip_and_validation() {
        let mut builder = crate::SearchIndexBuilder::new();
        for i in 0..20 {
            builder.add_simple(&i.to_string(), "Title", "/", "test repeated repeated 検索");
        }
        let index = builder.build();
        let text = index.to_packed_json().unwrap();
        assert!(text.len() < index.to_json().len());
        let restored = SearchIndex::from_json(&text).unwrap();
        assert_eq!(serde_json::to_value(&index).unwrap(), serde_json::to_value(restored).unwrap());
        for bad in ["[1]", "[20,0]", "[0,2,0,1]", "[0,18446744073709551615]"] {
            let mut value = serde_json::from_str::<serde_json::Value>(&text).unwrap();
            value["index"]["test"] = serde_json::from_str(bad).unwrap();
            assert!(SearchIndex::from_json(&value.to_string()).is_err());
        }
    }
}
