use crate::corpus::{donnee::{TypeDonnee, ddate::DDate, unite::BibliothequeUnite}, registre::Registrable};
use serde::{Deserialize, Serialize};

#[derive(Clone,Deserialize, Serialize, Debug)]
pub struct ChampModele {
    pub id:usize,
    pub clef:String,
    pub type_valeur:TypeDonnee,
}

impl Registrable for ChampModele {
    fn creer(id:usize, clef:String) -> Self {
        Self{id, clef, type_valeur:TypeDonnee::Texte}
    }

    fn clef(&self) -> &String {
        &self.clef
    }

    fn actualiser(&mut self, message:crate::message::message::AttributMessage, _bibliotheque:&BibliothequeUnite, _date_actuelle:DDate) {
        match message {
            crate::message::message::AttributMessage::ChangerClef(clef) => self.clef = clef,
            crate::message::message::AttributMessage::ChangerType(td) => self.type_valeur = td,
            _ => {}
        }
    }

    fn id(&self) -> usize {
        self.id
    }
    
    fn initialiser_reference_calculateur(&mut self) {}
}
