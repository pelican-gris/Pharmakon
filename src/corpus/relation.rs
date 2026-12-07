use std::collections::{BTreeMap};

use serde::{Deserialize, Serialize};

#[derive(Clone, PartialEq, Eq, Ord)]
struct Duo {
    pub a:usize,
    pub b:usize,
}

impl Serialize for Duo {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error> where S: serde::Serializer {
        serializer.serialize_str(&(self.a.to_string()+"-"+&self.b.to_string()))
    }
}

impl PartialOrd for Duo {
    fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
        match self.a.partial_cmp(&other.a) {
            Some(core::cmp::Ordering::Equal) => {}
            ord => return ord,
        }
        self.b.partial_cmp(&other.b)
    }
}

impl<'de> Deserialize<'de> for Duo {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error> where D: serde::Deserializer<'de> {
        let s = String::deserialize(deserializer)?;

        let ss:Vec<&str> = s.split("-").collect();

        if ss.len() == 2 && let Ok(a) = ss[0].parse::<usize>() && let Ok(b) = ss[1].parse::<usize>() {
            return Ok(Self{a,b});
        }

        return Ok(Self{a:0,b:0})
    }
}

// lie des id entre eux
// une relation est orientée
#[derive(Clone, Serialize, Deserialize, Default)]
pub struct Relation<A> {
    connexions_directes:BTreeMap<usize,Vec<usize>>,
    connexions_indirectes:BTreeMap<usize,Vec<usize>>,
    attributs:BTreeMap<Duo, A>
}

impl<A> Relation<A> {
    pub fn creer() -> Self {
        Self { connexions_directes: BTreeMap::new(), connexions_indirectes: BTreeMap::new(), attributs:BTreeMap::new() }
    }
    
    pub(crate) fn connecter(&mut self, id_a: usize, id_b: usize, attribut:A) {
        if let Some(c) = self.connexions_directes.get_mut(&id_a) {
            c.push(id_b);
        }
        else {
            self.connexions_directes.insert(id_a, vec![id_b]);
        }
        if let Some(c) = self.connexions_indirectes.get_mut(&id_b) {
            c.push(id_a);
        }
        else {
            self.connexions_indirectes.insert(id_b, vec![id_a]);
        }

        //let k = (id_a.min(id_b), id_a.max(id_b));

        self.attributs.insert(Duo{a:id_a,b:id_b}, attribut);
    }
    
    pub(crate) fn est_connecte(&self, a: usize, b: usize) -> bool {
        //let k = (id_a.min(id_b), id_a.max(id_b));
        return self.attributs.contains_key(&Duo{a,b})
    }

    pub fn attribut_mut(&mut self, a: usize, b: usize) -> Option<&mut A> {
        //let k = (id_a.min(id_b), id_a.max(id_b));
        self.attributs.get_mut(&Duo{a,b})
    }

    pub fn attribut(&self, a: usize, b: usize) -> Option<&A> {
        //let k = (id_a.min(id_b), id_a.max(id_b));
        self.attributs.get(&Duo{a,b})
    }

    pub fn supprimer_connexion(&mut self, a:usize, b:usize) {
        self.attributs.remove(&Duo{a,b});
        if let Some(cd) = self.connexions_directes.get_mut(&a) {
            cd.retain(|v| *v!=b);
        }
        if let Some(cd) = self.connexions_directes.get_mut(&b) {
            cd.retain(|v| *v!=a);
        }
    }
    pub fn supprimer_connexion_avec(&mut self, id:usize) {
        self.connexions_directes.remove(&id);
        for (_,v) in &mut self.connexions_directes {
            v.retain(|v| *v!=id);
        }
        self.connexions_directes.retain(|_,v| v.len() > 0);

        self.connexions_indirectes.remove(&id);
        for (_,v) in &mut self.connexions_indirectes {
            v.retain(|v| *v!=id);
        }
        self.connexions_indirectes.retain(|_,v| v.len() > 0);

        self.attributs.retain(|d, _| d.a != id && d.b != id);
    }

    pub fn connexions(&self) -> Vec<(usize, usize)>{
        self.attributs.keys().map(|d| (d.a, d.b)).collect::<Vec<(usize,usize)>>()
    }
    
    pub fn connexions_indirectes_de(&self, id: usize) -> Option<&Vec<usize>> {
        self.connexions_indirectes.get(&id)
    }

    pub fn connexions_directes_de(&self, id: usize) -> Option<&Vec<usize>> {
        self.connexions_directes.get(&id)
    }
    
    pub(crate) fn modifier_attribut(&mut self, a: usize, b: usize, v: A) {
        if self.attributs.contains_key(&Duo{a,b}) {
            self.attributs.insert(Duo{a,b}, v);
        }
    }
}