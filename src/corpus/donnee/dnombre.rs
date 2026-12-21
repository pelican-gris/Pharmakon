
use crate::{calculateur::domaine_validite::*, corpus::donnee::{BlocDonnee, DonneeBrut, TypeDonnee, ddate::DDate, ddonnee::{DDonneeBrut, DEditable}, dtexte::DTexte, unite::{BibliothequeUnite, PossedeUnite}}};

use super::unite::Unite;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone,Serialize, Deserialize)]
pub struct DNombre {
    valeur : f32,
}

impl Default for DNombre {
    fn default() -> Self {
        Self { 
            valeur: Default::default()
        }
    }
}

impl DDonneeBrut for DNombre {
    fn synthese(&self, date_actuelle: Option<DDate>) -> String {
        self.valeur.to_string()
    }
    
    fn convertir_type(&self, td: super::TypeDonnee, date_actuelle:Option<DDate>) -> Option<super::DonneeBrut> {
        match td {
            TypeDonnee::Texte => {
                Some(DonneeBrut::Texte(DTexte::depuis_texte(self.synthese(date_actuelle))))
            },

            TypeDonnee::Nombre => {
                Some(DonneeBrut::Nombre(self.clone()))
            },
            _ => None
        }
    }
    
    fn validité(&self) -> VDomaine {
        VDomaine::Univers
    }
    
    // on ne peut pas mieux affiner car on connait deja partout
    fn affiner(&self, a:&DonneeBrut) -> Option<DonneeBrut>{
        Some(DonneeBrut::Nombre(self.clone()))
    }
    
    fn add(&self, a:&DonneeBrut, domaine:&VDomaine) -> Option<DonneeBrut> {
        match a {
            DonneeBrut::Nombre(autre) => {
                Some(DonneeBrut::Nombre(self.add_dn(autre)))
            },
            DonneeBrut::Date(d) => {d.add(&DonneeBrut::Nombre(self.clone()), domaine)},
            DonneeBrut::Courbe(d) => {d.add(&DonneeBrut::Nombre(self.clone()), domaine)},
            _ => None
        }
    }
    
    fn sub(&self, autre:&DonneeBrut, domaine:&VDomaine) -> Option<DonneeBrut> {
        match autre.oppose() {
            Some(d) => self.add(&d, domaine),
            None => None,
        }
    }
    
    fn oppose(&self) -> Option<DonneeBrut> {
        Some(DonneeBrut::Nombre(DNombre { valeur: -self.valeur }))
    }
    
    fn synthese_editable(&self) -> bool {
        false
    }
    
    fn convertir(&self, facteur:f32) -> Option<DonneeBrut> {
        Some(DonneeBrut::Nombre(self.scale_dn(facteur)))
    }
    
    fn mul(&self, a:&DonneeBrut, domaine:&VDomaine) -> Option<DonneeBrut> {
        match a {
            DonneeBrut::Nombre(autre) => {
                Some(DonneeBrut::Nombre(self.mul_dn(autre)))
            },
            DonneeBrut::Date(d) => {d.mul(&DonneeBrut::Nombre(self.clone()), domaine)},
            DonneeBrut::Courbe(d) => {d.mul(&DonneeBrut::Nombre(self.clone()), domaine)},
            _ => None
        }
    }
    
    fn div(&self, autre:&DonneeBrut, domaine:&VDomaine) -> Option<DonneeBrut> {
        self.mul(&autre.inverse()?, domaine)
    }
    
    fn inverse(&self) -> Option<DonneeBrut> {
        Some(DonneeBrut::Nombre(self.inverse_dn()?))
    }
    
    fn scale(&self, facteur : f32) -> Option<DonneeBrut> {
        Some(DonneeBrut::Nombre(self.scale_dn(facteur)))
    }
}

impl DNombre {
    pub fn depuis_texte(s: &String/*, bibliotheque:&BibliothequeUnite*/) -> Option<Self> {
        let v= s.parse::<f32>().ok()?;
        Some(DNombre::creer(v))
    }
}
impl DNombre {
    pub fn inverse_dn(&self) -> Option<Self> {
        if self.valeur == 0.0 {
            None
        }
        else {
            Some(Self { valeur: 1.0/self.valeur })
        }
    }


    fn texte_val_unite(valeur:f32, _unite:Unite, _bibliotheque:&BibliothequeUnite) -> String {
        valeur.to_string()/*+" "+&bibliotheque.unite_en_texte(&unite)*/
    }

    pub(crate) fn creer(valeur: f32/*, unite:Option<Unite>, bibliotheque:&BibliothequeUnite*/) -> Self {
        Self{valeur}
    }

    pub(crate) fn valeur(&self) -> f32 {
        self.valeur
    }

    pub fn changer_valeur(&mut self, v:f32) {
        self.valeur = v;
    }
    
    pub fn convertir(&self, facteur:f32) -> Option<DonneeBrut> {
        Some(DonneeBrut::Nombre(DNombre { valeur: self.valeur * facteur }))
    }
    
    pub(crate) fn scale_dn(&self, facteur: f32) -> Self {
        Self { valeur: self.valeur * facteur }
    }
    
    pub(crate) fn add_dn(&self, autre: &DNombre) -> DNombre {
        Self { valeur: self.valeur + autre.valeur }
    }

    pub(crate) fn mul_dn(&self, autre: &DNombre) -> DNombre {
        Self { valeur: self.valeur * autre.valeur }
    }
    
}
