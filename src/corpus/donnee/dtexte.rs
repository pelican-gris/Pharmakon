use serde::{Deserialize, Serialize};

use crate::corpus::donnee::{*, ddonnee::*};

#[derive(Debug, Clone,Serialize, Deserialize)]
pub struct DTexte {
    texte : String,
}
impl DTexte {
    /*pub(crate) fn texte(&self) -> &String {
        &self.texte
    }
    
    pub(crate) fn changer_texte(&mut self, nouveau_texte: &String) {
        self.texte = nouveau_texte.clone();
    }*/
    
    pub(crate) fn depuis_texte(texte: String) -> Self {
        Self{texte}
    }
}

impl DDonnee for DTexte {
    fn synthese(&self, _bibliotheque:&super::unite::BibliothequeUnite, _date_actuelle: super::ddate::DDate) -> String {
        self.texte.clone()
    }
    
    fn convertir_type(&self, td: super::TypeDonnee, bibliotheque:&super::unite::BibliothequeUnite, date_actuelle:super::ddate::DDate) -> Option<super::Donnee> {
        match td {
            TypeDonnee::Texte => {
                Some(Donnee::Texte(self.clone()))
            },
            TypeDonnee::Nombre => {
                match DNombre::depuis_texte(&self.synthese(bibliotheque, date_actuelle), bibliotheque) {
                    Some(dn) => Some(Donnee::Nombre(dn)),
                    None => None,
                }
            },
            TypeDonnee::Date => {
                Some(Donnee::Date(DDate::depuis_texte(&self.synthese(bibliotheque, date_actuelle))))
            },
            _ => None
        }
    }
    
    fn valide(&self) -> bool {
        true
    }
    
    fn validité(&self) -> VDomaine {
        VDomaine::Univers
    }
    
    fn affiner(&mut self, _autre:&super::Donnee, _biblio_u:&super::unite::BibliothequeUnite) {
        todo!()
    }
    
    fn add(&self, _autre:&super::Donnee, _biblio_u:&super::unite::BibliothequeUnite, _domaine:&VDomaine) -> Option<super::Donnee> {
        None
    }
    
    fn sub(&self, _autre:&super::Donnee, _biblio_u:&super::unite::BibliothequeUnite, _domaine:&VDomaine) -> Option<super::Donnee> {
        None
    }
    
    fn oppose(&self, _biblio_u:&super::unite::BibliothequeUnite) -> Option<super::Donnee> {
        None
    }
}

impl DEditable for DTexte {
    fn texte(&self) -> &String {
        &self.texte
    }
    
    fn changer_texte(&mut self, nouveau_texte: &String) {
        self.texte = nouveau_texte.clone();
    }
}