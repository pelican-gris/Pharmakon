use serde::{Deserialize, Serialize};
use std::collections::HashMap;

use crate::corpus::donnee::ddate::DDate;
use crate::corpus::donnee::unite::BibliothequeUnite;
use crate::message::message::AttributMessage;
use crate::message::message::RegistreMessage;
use crate::message::message::LAttributSelection;



pub trait Registrable {
    fn creer(id:usize, clef:String) -> Self;
    fn clef(&self) -> &String;
    fn actualiser(&mut self, message:AttributMessage, bibliotheque:&BibliothequeUnite, date_actuelle:Option<DDate>);
    fn id(&self) -> usize;
    fn initialiser_reference_calculateur(&mut self);
}

#[derive(Clone, Serialize, Deserialize, Debug, Default)]
pub struct Registre<A:Registrable> {
    attributs:HashMap<usize, A>,
    // passer d'un String à une liste d'id
    traduction:HashMap<String, Vec<usize>>,
    // maintenir de l'ordre juste dans ce pays
    ordre_attributs:Vec<usize>,
    //maintenir le compte
    compte_id:usize,
}

impl<A:Registrable> Registre<A> {
    pub fn creer() -> Self {
        Registre{attributs:HashMap::new(), traduction:HashMap::new(),ordre_attributs:Vec::new(),compte_id:0}
    }

    pub fn ordre_attributs(&self) -> &Vec<usize> {
        &self.ordre_attributs
    }

    pub fn actualiser(&mut self, message:RegistreMessage, bibliotheque:&BibliothequeUnite, date_actuelle:Option<DDate>) {
        match message {
            RegistreMessage::AttributMessage(id, message) => {
                match message.clone() {
                    crate::message::message::AttributMessage::ChangerClef(nouvelle_clef) => {
                        self.modifier_traduction(id, nouvelle_clef);
                    },
                    _ => {},
                }
                
                if let Some(m) = self.attributs.get_mut(&id) {
                    m.actualiser(message, bibliotheque, date_actuelle);
                }
            },
            RegistreMessage::AjouterAttribut(s) => {
                //self.ajouter_attribut(String::new(), Donnee::Texte(String::new()), true);
                self.ajouter_attribut(s);
            }
            RegistreMessage::SupprimerAttribut { id_attribut } => {
                self.supprimer_attribut(id_attribut);
            },
        }
    }

    pub fn acceder_attribut(&self, lmessage:LAttributSelection) -> Option<&A> {
        match lmessage {
            LAttributSelection::ParID(id) => {
                self.attribut_par_id(id) 
            },
            LAttributSelection::ParClef(clef) => {
                self.attribut_par_clef(clef)
            }
        }
    }

    pub fn acceder_attribut_mut(&mut self, lmessage:LAttributSelection) -> Option<&mut A> {
        match lmessage {
            LAttributSelection::ParID(id) => {
                self.attribut_par_id_mut(id) 
            },
            LAttributSelection::ParClef(clef) => {
                self.attribut_par_clef_mut(clef)
            }
        }
    }

    //fn ajouter_attribut(&mut self, clef:String, valeur:Donnee, visible:bool) {
    fn ajouter_attribut(&mut self, clef:String) {
        self.compte_id+= 1;
        // enregistement de l'attribut
        self.attributs.insert(self.compte_id,A::creer(self.compte_id, clef.clone()));
        // ajout de l'enregistrement dans le pont clef - usize
        if let Some(t) = self.traduction.get_mut(&clef) {
            t.push(self.compte_id);
        }
        else{
            self.traduction.insert(clef, vec![self.compte_id]);
        }
        // ajout de l'enregistrement dans l'ordre des enregistrements
        self.ordre_attributs.push(self.compte_id);
    }

    pub fn modifier_traduction(&mut self, id:usize, nouvelle_clef:String) {
        debug_assert!(self.attributs.contains_key(&id));
        
        if let Some(a) = self.attributs.get(&id) {

            let ancienne_clef = a.clef().clone();

            //println!("{} devient {}", ancienne_clef, nouvelle_clef);

            
            if let Some(t) = self.traduction.get_mut(&ancienne_clef) {
                t.retain(|v| *v != id);
                //println!("{} contient {:#?}", ancienne_clef, t);
            }

            if let Some(t) = self.traduction.get(&ancienne_clef) && t.len() == 0 {
                self.traduction.remove(&ancienne_clef);
            }
            
        }

        if let Some(t) = self.traduction.get_mut(&nouvelle_clef) {
            t.push(id);
        }
        else{
            self.traduction.insert(nouvelle_clef.clone(),vec![id]);
        }
        //println!("{} contient {:#?}", nouvelle_clef, self.traduction[&nouvelle_clef]);
    }

    fn supprimer_attribut(&mut self, id:usize) {
        debug_assert!(self.attributs.contains_key(&id));

        if let Some(a) = self.attributs.get(&id) {
            let clef = a.clef().clone();

            if let Some(t) = self.traduction.get_mut(&clef) {
                t.retain(|v| *v != id);
            }

            if let Some(t) = self.traduction.get(&clef) && t.len() == 0 {
                self.traduction.remove(&clef);
            }
        }

        // on nettoie les enregistrements
        self.attributs.remove(&id);
        // on nettoie l'ordre, un peu d'ordre juste dans ce pays !
        self.ordre_attributs.retain(|v| *v != id);
    }

    fn attribut_par_id(&self, id:usize) -> Option<&A> {
        //println!("{} demandé dans {:#?} - {:#?}", id, self.attributs.keys(), self.ordre_attributs);
        self.attributs.get(&id)
    }

    fn attribut_par_id_mut(&mut self, id:usize) -> Option<&mut A> {
        self.attributs.get_mut(&id)
    }

    fn attribut_par_clef(&self, clef:String) -> Option<&A> {
        if self.traduction.contains_key(&clef) && self.traduction[&clef].len() > 0{
            self.attributs.get(&self.traduction[&clef][0])
        }
        else {
            None
        }
    }

    fn attribut_par_clef_mut(&mut self, clef:String) -> Option<&mut A> {
        if self.traduction.contains_key(&clef) && self.traduction[&clef].len() > 0{
            self.attributs.get_mut(&self.traduction[&clef][0])
        }
        else {
            None
        }
    }

    pub(crate) fn initialiser_reference_calculateur(&mut self) {
        for (_,a) in &mut self.attributs {
            a.initialiser_reference_calculateur();
        }
    }
}