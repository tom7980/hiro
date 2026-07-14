use hashbrown::hash_table::Entry;
use hashbrown::{HashTable, DefaultHashBuilder};
use std::hash::BuildHasher;

pub struct StringId(u32);

#[derive(Hash, PartialEq, Eq, Clone, Copy)]
struct Span { start: u32, end: u32 }

pub struct Interner<S = DefaultHashBuilder> {
    map: HashTable<(Span, StringId)>,
    vec: Vec<Span>,
    buf: String,
    hash_builder: S
}

impl Interner<DefaultHashBuilder> {
    pub fn with_capacity(cap: usize) -> Self {
        Self::with_cap_and_hash_builder(cap, DefaultHashBuilder::default())
    }
}

impl<S: BuildHasher> Interner<S> {
    pub fn with_cap_and_hash_builder(cap: usize, hash_builder: S) -> Interner<S> {
        Interner {
            map: HashTable::default(),
            vec: Vec::new(),
            buf: String::with_capacity(cap), // Probably update this to an arena of some sort in the future 
            hash_builder
        }
    }
    
    pub fn intern(&mut self, name: &str) -> StringId {
        let hash = self.hash_builder.hash_one(name);

        let eq = |&(span, _): &(Span, u32)| -> bool {
            let lo = span.start as usize;
            let hi = span.end as usize;
            if let Some(substr) = self.buf.get(lo..hi) {
                substr == name
            } else {
                false
            }
        };

        let hash_fun = |&(span, _): &(Span, u32)| -> u64 {
            let lo = span.start as usize;
            let hi = span.end as usize;
            if let Some(substr) = self.buf.get(lo..hi) {
                self.hash_builder.hash_one(substr)
            } else {
                0
            }
        };

        match self.map.entry(hash, eq, hash_fun){
            Entry::Occupied(v) => v.get().1,
            Entry::Vacant(view) => {
                let start = self.buf.len() as u32;
                self.buf.push_str(name);
                let end = self.buf.len() as u32;
        
                let span = Span { start, end };
                let idx = StringId(self.vec.len() as u32);
                view.insert((span.clone(), idx));
                self.vec.push(span.clone());
                idx
            }
        }        
    }
    
    pub fn lookup(&self, idx: StringId) -> &str {
        let Span { start, end } = self.vec[idx.0 as usize];
        &self.buf[start as usize..end as usize]
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_interned_equality() {
        let mut interner = Interner::with_capacity(256);

        let one = interner.intern("test");
        let two = interner.intern("test");
        assert_eq!(interner.lookup(one), interner.lookup(two));
        assert_eq!(one, two);
    }
}
