use std::collections::HashMap;

#[derive(Hash, PartialEq, Eq, Clone)]
struct Span { start: u32, end: u32 }

struct Interner {
    map: HashMap<Span, u32>,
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
    
        for (key, val) in self.map.iter() {
            let lo = key.start as usize;
            let hi = key.end as usize;
            if let Some(substr) = self.buf.get(lo..hi) {
                if substr == name { return *val }
            }
        }
        
        let start = self.buf.len() as u32;
        self.buf.push_str(name);
        let end = self.buf.len() as u32;
        
        let span = Span { start, end };
        
        let idx = self.map.len() as u32;
        self.map.insert(span.clone(), idx);
        self.vec.push(span.clone());
        debug_assert!(self.lookup(idx) == name);
        debug_assert!(self.intern(name) == idx);
        idx
        
    }
    
    pub fn lookup(&self, idx: u32) -> &str {
        let Span { start, end } = self.vec[idx as usize];
        &self.buf[start as usize..end as usize]
    }
}
