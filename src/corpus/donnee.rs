//pub mod formule;
pub mod ddate;
//pub mod dformule;
pub mod dnombre;
pub mod dtexte;
pub mod unite;
pub mod dcourbe;
pub mod dproba;
pub mod ddonnee;

use ddate::*;
//use dformule::*;
use dnombre::*;
use dtexte::*;
use dcourbe::*;
use dproba::*;
use ddonnee::*;

use serde::{Deserialize, Serialize};

use crate::corpus::donnee::unite::Unite;
use crate::corpus::donnee::unite::PossedeUnite;
use crate::corpus::donnee::unite::BibliothequeUnite;
use crate::calculateur::domaine_validite::VDomaine;

#[derive(Clone,Deserialize, Serialize, Eq, PartialEq)]
pub enum TypeDonnee {
    Texte,
    Nombre,
    //Vide,
    Date,
    //Image,
    Courbe,
    Probabilité(GenerateurTypeDonnee),
    //NA,
}

#[derive(Debug, Clone,Deserialize, Serialize, Eq, PartialEq)]
pub enum GenerateurTypeDonnee {
    SansGenerateur,
    LoiUniforme(usize),
}

pub fn types_donnees(compte_maillage:usize) -> Vec<TypeDonnee> {
    vec![
        TypeDonnee::Texte, 
        TypeDonnee::Nombre, 
        TypeDonnee::Date, 
        TypeDonnee:: Courbe, 
        TypeDonnee::Probabilité(GenerateurTypeDonnee::LoiUniforme(compte_maillage)),
        TypeDonnee::Probabilité(GenerateurTypeDonnee::SansGenerateur)]
}

impl std::fmt::Display for TypeDonnee {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            TypeDonnee::Texte => f.write_str("texte"),
            TypeDonnee::Nombre => f.write_str("nombre"),
            //TypeDonnee::Vide => f.write_str("vide"),
            TypeDonnee::Date => f.write_str("date"),
            //TypeDonnee::Image => f.write_str("image"),
            //TypeDonnee::Formule => f.write_str("formule"),
            //TypeDonnee::NA => f.write_str("NA"),
            TypeDonnee::Courbe => f.write_str("courbe"),
            TypeDonnee::Probabilité(g) => {
                match g {
                    GenerateurTypeDonnee::SansGenerateur => f.write_str("loi uniforme"),
                    GenerateurTypeDonnee::LoiUniforme(_) => f.write_str("probabilité"),
                }
            }
            
        }
    }
}
#[derive(Debug, Clone,Serialize, Deserialize)]
pub enum Donnee {
    Texte(DTexte),
    Nombre(DNombre),
    //Vide,
    Date(DDate),
    //Image(String),
    Courbe(DCourbe),
    Probabilité(DProba),
}

impl Donnee {
    pub fn contenu(&self) -> Box<&dyn DDonnee> {
        match self {
            Donnee::Texte(s) => Box::new(s),
            Donnee::Nombre(x) => Box::new(x),
            //Donnee::Vide => String::new(),
            Donnee::Date(s) => Box::new(s),
            //Donnee::Image(s) => Box::new(s),
            Donnee::Courbe(c) => Box::new(c),
            Donnee::Probabilité(p) => Box::new(p),
        }
    }

    pub fn contenu_mut(&mut self) -> Box<&mut dyn DDonnee> {
        match self {
            Donnee::Texte(s) => Box::new(s),
            Donnee::Nombre(x) => Box::new(x),
            //Donnee::Vide => String::new(),
            Donnee::Date(s) => Box::new(s),
            //Donnee::Image(s) => Box::new(s),
            Donnee::Courbe(c) => Box::new(c),
            Donnee::Probabilité(p) => Box::new(p),
        }
    }

    pub fn gest_unite(&self) -> Option<&dyn PossedeUnite> {
        match self {
            Donnee::Texte(_s) => None,
            Donnee::Nombre(x) => Some(x),
            //Donnee::Vide => String::new(),
            Donnee::Date(_s) => None,
            //Donnee::Image(s) => Box::new(s),
            Donnee::Courbe(c) => Some(c),
            Donnee::Probabilité(p) => Some(p),
        }
    }

    pub fn gest_maillage(&self) -> Option<&dyn PossedeMaillage> {
        match self {
            Donnee::Texte(_s) => None,
            Donnee::Nombre(_x) => None,
            //Donnee::Vide => String::new(),
            Donnee::Date(_s) => None,
            //Donnee::Image(s) => Box::new(s),
            Donnee::Courbe(_c) => None,
            Donnee::Probabilité(p) => Some(p),
        }
    }

    pub fn gest_editable_mut(&mut self) -> Option<&mut dyn DEditable> {
        match self {
            Donnee::Texte(s) => Some(s),
            Donnee::Nombre(_x) => None,
            //Donnee::Vide => String::new(),
            Donnee::Date(_s) => None,
            //Donnee::Image(s) => Box::new(s),
            Donnee::Courbe(_c) => None,
            Donnee::Probabilité(_p) => None,
        }
    }

    pub fn gest_editable(&self) -> Option<& dyn DEditable> {
        match self {
            Donnee::Texte(s) => Some(s),
            Donnee::Nombre(_x) => None,
            //Donnee::Vide => String::new(),
            Donnee::Date(_s) => None,
            //Donnee::Image(s) => Box::new(s),
            Donnee::Courbe(_c) => None,
            Donnee::Probabilité(_p) => None,
        }
    }

    /*fn gest_validité(&self) -> Option<&dyn PossedeValidite> {
        match self {
            Donnee::Texte(s) => None,
            Donnee::Nombre(x) => Some(x),
            //Donnee::Vide => String::new(),
            Donnee::Date(s) => None,
            //Donnee::Image(s) => Box::new(s),
            Donnee::Courbe(c) => Some(c),
            Donnee::Probabilité(p) => Some(p),
        }
    }*/

    pub fn synthese(&self, bibliotheque:&BibliothequeUnite, date_actuelle:DDate) -> String {
        self.contenu().synthese(bibliotheque, date_actuelle)
        /*match self {
            Donnee::Texte(s) => s.texte().clone(),
            Donnee::Nombre(x) => x.texte(bibliotheque).clone(),
            Donnee::Vide => String::new(),
            Donnee::Date(s) => s.texte().clone(),
            Donnee::Image(s) => s.to_string(),
            Donnee::Courbe(c) => c.texte(bibliotheque,date_actuelle),
            Donnee::Probabilité(p) => p.texte(bibliotheque,date_actuelle),
        }*/
    }

    /*pub fn changer_texte(&mut self, nouveau_texte:&String, bibliotheque:&BibliothequeUnite) {
        //self.contenu().changer_texte(nouveau_texte)
        match self {
            Donnee::Texte(s) => s.changer_texte(nouveau_texte),
            Donnee::Nombre(x) => {x.changer_texte_valeur(nouveau_texte, bibliotheque);},
            Donnee::Vide => {},
            Donnee::Date(s) => s.changer_texte(nouveau_texte),
            Donnee::Image(_s) => {},
            //Donnee::Formule(f) => f.changer_formule(nouveau_texte),
            Donnee::Courbe(_dcourbe) => {},
        }
    }*/

    pub fn type_donnee(&self) -> TypeDonnee {
        match self {
            Donnee::Texte(_) => TypeDonnee::Texte,
            Donnee::Nombre(_dnombre) => TypeDonnee::Nombre,
            //Donnee::Vide => TypeDonnee::Vide,
            Donnee::Date(_ddate) => TypeDonnee::Date,
            //Donnee::Image(_) => TypeDonnee::Image,
            Donnee::Courbe(_dcourbe) => TypeDonnee::Courbe,
            // TODO : retenir le generateur ?
            Donnee::Probabilité(_dproba) => TypeDonnee::Probabilité(GenerateurTypeDonnee::SansGenerateur),
        }
    }

    // o_id sert à donner un id à la dimension de fond de la probabilité generée
    pub(crate) fn creer(type_donnee: TypeDonnee,  bibliotheque:&BibliothequeUnite) -> Donnee {
        match type_donnee {
            TypeDonnee::Texte => Donnee::Texte(DTexte::depuis_texte(String::new())),
            TypeDonnee::Nombre => Donnee::Nombre(DNombre::creer(0.0, Unite::creer(), bibliotheque)),
            //TypeDonnee::Vide => Donnee::Vide,
            TypeDonnee::Date => Donnee::Date(DDate::aujourdhui()),
            //TypeDonnee::Image => Donnee::Image(String::new()),
            //TypeDonnee::NA => Donnee::Vide,
            TypeDonnee::Courbe => Donnee::Courbe(DCourbe::creer()),
            TypeDonnee::Probabilité(generateur_type_donnee) => Donnee::Probabilité(DProba::creer(generateur_type_donnee)),
        }
    }

}

impl DDonnee for Donnee {
    fn convertir_type(&self, td: TypeDonnee, bibliotheque:&BibliothequeUnite, date_actuelle:DDate) -> Option<Donnee> {
        self.contenu().convertir_type(td, bibliotheque, date_actuelle)
        /*
        match td {
            TypeDonnee::Texte => {
                match self {
                    Donnee::Texte(_s) => Some(self.clone()),
                    _ => {Some(Donnee::Texte(DTexte::depuis_texte(self.texte(bibliotheque, date_actuelle))))}
                }
            },
            TypeDonnee::Nombre => {
                match self {
                    Donnee::Texte(s) => {
                        match DNombre::depuis_texte(s.synthese(), bibliotheque) {
                            Some(dn) => Some(Donnee::Nombre(dn)),
                            None => None,
                        }
                    },
                    Donnee::Nombre(_x) => Some(self.clone()),
                    Donnee::Date(d) => match d.en_date() {
                        Some(d) => Some(Donnee::Nombre(DNombre::creer(d.timestamp() as f32, bibliotheque.creer_unite_seconde(), bibliotheque))),
                        None => None,
                    }
                    _ => None,
                }
            },
            TypeDonnee::Vide => Some(Donnee::Vide),
            TypeDonnee::Date => {
                match self {
                    Donnee::Date(_) => Some(self.clone()),
                    Donnee::Texte(s) => Some(Donnee::Date(DDate::depuis_texte(s.synthese()))),
                    /*Donnee::Nombre(n) => match n.valeur() {
                        Some(dt) => match DDate::depuis_nombre(*dt as i64) {
                            Some(d) => Some(Donnee::Date(d)),
                            None => None,
                        },
                        None => None,
                    }*/
                    _ => None,
                }
            },
            TypeDonnee::Image => todo!(),
            /*TypeDonnee::Formule => {
                match self {
                    Donnee::Texte(s) => Some(Donnee::Formule(DFormule::depuis_texte(s.texte().clone()))),
                    _ => None,
                }
            },*/
            TypeDonnee::NA => Some(self.clone()),
            TypeDonnee::Courbe => {
                match self {
                    Donnee::Nombre(n) => match n.valeur() {
                        Some(dt) => match DDate::depuis_nombre(*dt as i64) {
                            Some(d) => Some(Donnee::Date(d)),
                            None => None,
                        },
                        None => None,
                    },
                    Donnee::Courbe(_) => {Some(self.clone())},
                    _ => None,
                }
            },
        }
        */
    }
    
    fn synthese(&self, bibliotheque:&BibliothequeUnite, date_actuelle:DDate) -> String {
        self.contenu().synthese(bibliotheque, date_actuelle)
        /*match self {
            Donnee::Texte(s) => s.texte().clone(),
            Donnee::Nombre(x) => x.texte(bibliotheque).clone(),
            Donnee::Vide => String::new(),
            Donnee::Date(s) => s.texte().clone(),
            Donnee::Image(s) => s.to_string(),
            Donnee::Courbe(c) => c.texte(bibliotheque,date_actuelle),
            Donnee::Probabilité(p) => p.texte(bibliotheque,date_actuelle),
        }*/
    }

    fn valide(&self) -> bool{
        self.contenu().valide()
        /*match self {
            Donnee::Texte(_dtexte) => true,
            Donnee::Nombre(dnombre) => dnombre.valide(),
            //Donnee::Vide => true,
            Donnee::Date(ddate) => ddate.valide(),
            //Donnee::Image(_) => true,
            Donnee::Courbe(_dcourbe) => true,
        }*/
    }

    fn validité(&self) -> VDomaine {
        self.contenu().validité()
        /*match self {
            Donnee::Texte(_dtexte) => VDomaine::Univers,
            Donnee::Nombre(dnombre) => if dnombre.valide() {VDomaine::Univers} else {VDomaine::Neant},
            //Donnee::Vide => VDomaine::Univers,
            Donnee::Date(ddate) => if ddate.valide() {VDomaine::Univers} else {VDomaine::Neant},
            //Donnee::Image(_) => VDomaine::Univers,
            Donnee::Courbe(dc) => {
                if let Some(debut) = dc.debut() 
                && let Some(fin) = dc.fin() {
                    VDomaine::Temporel(debut, fin)
                }
                else{
                    VDomaine::Neant
                }
            }
        }*/
    }
    
    fn affiner(&mut self, autre:&Donnee, biblio_u:&BibliothequeUnite) {
        self.contenu_mut().affiner(autre, biblio_u);
    }
    
    fn add(&self, autre:&Donnee, biblio_u:&BibliothequeUnite, domaine:&VDomaine) -> Option<Donnee> {
        self.contenu().add(autre, biblio_u, domaine)
    }

    fn sub(&self, autre:&Donnee, biblio_u:&BibliothequeUnite, domaine:&VDomaine) -> Option<Donnee> {
        self.contenu().sub(autre, biblio_u, domaine)
    }

    fn oppose(&self, biblio_u:&BibliothequeUnite) -> Option<Donnee> {
        self.contenu().oppose(biblio_u)
    }
    /*pub fn date(&self) -> Option<DDate> {
        match self {
            Donnee::Texte(s) => Some(DDate{texte:s.clone()}),
            Donnee::Nombre(x) => None,
            Donnee::Vide => None,
            Donnee::Date(s) => Some(s.clone()),
            Donnee::Image(s) => None,
            Donnee::Formule(f) => None,
        }
    }

    pub fn numerique(&self) -> f32 {
        match self {
            Donnee::Texte(s) => {
                match s.parse::<f32>() {
                    Ok(v) => v,
                    Err(_) => 0.0,
                }
            },
            Donnee::Nombre(x) => x.valeur,
            Donnee::Vide => 0.0,
            Donnee::Date(d) => match d.en_date() {
                Some(d) => d.timestamp() as f32,
                None => 0.0,
            }
            Donnee::Image(_) => 0.0,
            Donnee::Formule(f) => 0.0,
        }
    }*/
}

