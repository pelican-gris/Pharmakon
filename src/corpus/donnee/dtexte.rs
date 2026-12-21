use serde::{Deserialize, Serialize};

use crate::corpus::donnee::{*, ddonnee::*};

#[derive(Debug, Clone,Serialize, Deserialize)]
pub struct DTexte {
    texte : String,
}
impl DTexte {
    pub(crate) fn depuis_texte(texte: String) -> Self {
        Self{texte}
    }
}

impl DDonneeBrut for DTexte {
    fn synthese(&self, _date_actuelle: Option<DDate>) -> String {
        self.texte.clone()
    }
    
    fn convertir_type(&self, td: super::TypeDonnee, date_actuelle:Option<DDate>) -> Option<super::DonneeBrut> {
        match td {
            TypeDonnee::Texte => {
                Some(DonneeBrut::Texte(self.clone()))
            },
            TypeDonnee::Nombre => {
                match DNombre::depuis_texte(&self.synthese(date_actuelle)) {
                    Some(dn) => Some(DonneeBrut::Nombre(dn)),
                    None => None,
                }
            },
            TypeDonnee::Date => {
                Some(DonneeBrut::Date(DDate::depuis_texte(&self.synthese(date_actuelle))?))
            },
            _ => None
        }
    }
    
    fn validité(&self) -> VDomaine {
        VDomaine::Univers
    }
    
    // on ne peut pas mieux affiner car on connait deja partout
    fn affiner(&self, a:&DonneeBrut) -> Option<DonneeBrut>{
        Some(DonneeBrut::Texte(self.clone()))
    }
    
    fn add(&self, _autre:&super::DonneeBrut, _domaine:&VDomaine) -> Option<super::DonneeBrut> {
        None
    }
    
    fn sub(&self, _autre:&super::DonneeBrut, _domaine:&VDomaine) -> Option<super::DonneeBrut> {
        None
    }
    
    fn oppose(&self) -> Option<super::DonneeBrut> {
        None
    }
    
    fn synthese_editable(&self) -> bool {
        true
    }
    
    fn convertir(&self, facteur:f32) -> Option<DonneeBrut> {
        Some(DonneeBrut::Texte(self.clone()))
    }
    
    fn mul(&self, autre:&DonneeBrut, domaine:&VDomaine) -> Option<DonneeBrut> {
        None
    }
    
    fn div(&self, autre:&DonneeBrut, domaine:&VDomaine) -> Option<DonneeBrut> {
        None
    }
    
    fn inverse(&self) -> Option<DonneeBrut> {
        None
    }
    
    fn scale(&self, facteur : f32) -> Option<DonneeBrut> {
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