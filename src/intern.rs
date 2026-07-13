use hashbrown::hash_table::Entry;
use hashbrown::{HashTable, DefaultHashBuilder};
use std::hash::BuildHasher;

#[derive(Hash, PartialEq, Eq, Clone)]
struct Span { start: u32, end: u32 }

struct Interner {
    map: HashTable<(Span, u32)>,
    vec: Vec<Span>,
    buf: String,
}

impl Interner {

    pub fn with_capacity(cap: usize) -> Interner {
        let cap = cap.next_power_of_two();
        Interner {
            map: HashMap::default(),
            vec: Vec::new(),
            buf: String::with_capacity(cap),
        }
    }
    
    pub fn intern(&mut self, name: &str) -> u32 {
        let hasher = DefaultHashBuilder::default();
        let hash = hasher.hash_one(name);

        let eq = |&(span, _)| {
            let lo = span.start as usize;
            let hi = span.end as usize;
            if let Some(substr) = self.buf.get(lo..hi) {
                substr == name
            } else {
                false
            }
        };

        let hash_fun = |&(span, _)| {
            let lo = span.start as usize;
            let hi = span.end as usize;
            if let Some(substr) = self.buf.get(lo..hi) {
                hasher.hash_one(substr)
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
                let idx = self.map.len() as u32;
                self.map.insert(span.clone(), idx);
                self.vec.push(span.clone());
                idx
            }
        }        
    }
    
    pub fn lookup(&self, idx: u32) -> &str {
        let Span { start, end } = self.vec[idx as usize];
        &self.buf[start as usize..end as usize]
    }
}
