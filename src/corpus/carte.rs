
use serde::{Deserialize, Serialize};

use crate::{corpus::corpus::IdNom, message::message::CarteMessage};

#[derive(Clone, Serialize, Deserialize)]
pub struct Carte {
    id:usize,
    nom:String,
}

impl Carte {
    pub fn creer(id:usize) -> Self {
        Self{id, nom:String::new()/*, affiches:Vec::new()*/}
    }

    pub fn nomable(&self) -> IdNom {
        IdNom{id:self.id, nom:self.nom.clone()}
    }

    pub fn nom(&self) -> &String {
        &self.nom
    }

    pub fn id(&self) -> usize {
        self.id
    }

    pub fn actualiser(&mut self, message:CarteMessage) {
        match message {
            CarteMessage::Renommer(nouveau_nom) => {self.nom = nouveau_nom;}
        }
    }
}

