use std::{cmp::Ordering, collections::{BTreeMap, BTreeSet}};

use serde::{Deserialize, Serialize};

#[derive(Clone, Serialize, Deserialize)]
pub struct ListeOrdonneeFloat {
    contenu : BTreeSet<F32>,
}

impl ListeOrdonneeFloat {
    pub fn insert(&mut self, v:f32) {
        self.contenu.insert(F32(v));
    }

    pub fn valeurs(&self) -> Vec<f32> {
        self.contenu.iter().map(|F32(v)| *v).collect()
    }
    
    pub(crate) fn from_iter(iter: std::slice::Iter<'_, &f32>) -> ListeOrdonneeFloat {
        let contenu = BTreeSet::from_iter(iter.map(|v| F32(**v)));
        Self{contenu}
    }
    
    pub(crate) fn creer() -> ListeOrdonneeFloat {
        Self{contenu:BTreeSet::new()}
    }
    
    pub(crate) fn append(&mut self, valeurs: ListeOrdonneeFloat) {
        self.contenu.append(&mut valeurs.contenu.clone());
    }
}

pub struct EnsembleOrdonneeFloat<A:Clone> {
    contenu : BTreeMap<F32, A>,
}

impl<A:Clone> EnsembleOrdonneeFloat<A> {
    pub fn insert(&mut self, k:f32, v:A) {
        self.contenu.insert(F32(k),v);
    }

    pub fn valeurs(&self) -> Vec<(f32, A)> {
        self.contenu.iter().map(|(F32(k),v)| (*k,v.clone())).collect()
    }
    
    pub(crate) fn creer() -> Self {
        Self{contenu:BTreeMap::new()}
    }
    
    pub(crate) fn append(&mut self, valeurs: EnsembleOrdonneeFloat<A>) {
        self.contenu.append(&mut valeurs.contenu.clone());
    }
    
    pub(crate) fn from_iter(iter: std::slice::Iter<'_, (&f32, A)>) -> EnsembleOrdonneeFloat<A> {
        let contenu = BTreeMap::from_iter(iter.map(|(k,v)| (F32(**k),v.clone())));
        Self{contenu}
    }
    
    pub(crate) fn map<B:Clone>(&self, mut f: impl FnMut((&A)) -> B) -> EnsembleOrdonneeFloat<B> {
        let contenu: BTreeMap<F32, B> = self.contenu.iter().map(|(k,v)| (k.clone(), f(v))).collect();
        EnsembleOrdonneeFloat{contenu}
    }
    
}

#[derive(Clone, Serialize, Deserialize)]
pub struct F32(f32);

impl PartialEq for F32 {
    fn eq(&self, other: &Self) -> bool {
        self.cmp(other) == Ordering::Equal
    }
}

impl Eq for F32 {}

impl PartialOrd for F32 {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

impl Ord for F32 {
    fn cmp(&self, other: &Self) -> Ordering {
        self.0.total_cmp(&other.0)
    }
}