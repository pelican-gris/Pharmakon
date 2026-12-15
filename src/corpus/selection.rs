use serde::{Deserialize, Serialize};

use crate::corpus::corpus::Identifiant;

#[derive(Clone, Serialize, Deserialize, Default)]
pub struct Selection {
    selection:Vec<Identifiant>,
    //#[serde(default)]
    //selection_liens:Vec<(usize, usize)>,
}

impl Selection {
    pub fn creer() -> Self {
        Self{selection:Vec::new()/* , selection_liens:Vec::new()*/}
    }

    pub fn len(&self) -> usize {
        self.selection.len()
    }

    pub fn premier(&self) -> Option<&Identifiant> {
        self.selection.get(0)
    }

    pub fn contient(&self, id:&Identifiant) -> bool {
        self.selection.contains(id)
    }

    pub fn acceder_index(&self, id:usize) -> Option<&Identifiant> {
        self.selection.get(id)
    }

    pub fn tout_deselectionner(&mut self) {
        self.selection = Vec::new();
    }

    pub fn selectionner(&mut self, id:Identifiant) {
        self.selection = vec![id];
    }

    pub fn deselectionner(&mut self, id:Identifiant) {
        self.selection.retain(|k| k != &id);
    }

    pub fn ajouter_selection(&mut self, id:Identifiant) {
        if !self.selection().contains(&id) {
            self.selection.push(id);
        }
    }

    pub fn selection(&self) -> &Vec<Identifiant> {
        &self.selection
    }
}