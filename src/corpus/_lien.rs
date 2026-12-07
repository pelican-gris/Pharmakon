/*use serde::{Deserialize, Serialize};
use super::entite::Entite;


use crate::message::message::LienMessage;

// en fait un lien contient aussi une entite
#[derive(Clone, Serialize, Deserialize)]
pub struct Lien {
    id:usize,
    id_a:usize,
    id_b:usize,
    entite:Entite,
}

impl Lien {
    pub fn creer(id:usize, id_a:usize, id_b:usize,modele_id:usize) -> Self {
        Lien{id,id_a,id_b,entite:Entite::creer(id, modele_id)}
    }

    pub fn actualiser(&mut self, message:LienMessage) {
        match message {
            LienMessage::SousEntiteMessage(entite_message) => self.entite.actualiser(entite_message),
        }
    }

    pub fn entite(&self) -> &Entite {
        &self.entite
    }

    pub fn entite_a(&self) -> usize {
        self.id_a
    }

    pub fn entite_b(&self) -> usize {
        self.id_b
    }

    pub fn id(&self) -> usize {
        self.id
    }

    pub fn modele_id(&self) -> usize {
        self.entite.modele_id()
    }
}*/
