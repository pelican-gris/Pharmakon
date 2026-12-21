use crate::{calculateur::domaine_validite::VDomaine, corpus::donnee::{DonneeBrut, TypeDonnee, ddate::DDate, unite::BibliothequeUnite}};

pub trait DDonneeBrut {
    fn synthese(&self, date_actuelle: Option<DDate>) -> String;
    fn synthese_editable(&self) -> bool;
    fn convertir_type(&self, td: TypeDonnee, date_actuelle: Option<DDate>/*, bibliotheque:&BibliothequeUnite, date_actuelle:DDate*/) -> Option<DonneeBrut>;
    //fn valide(&self) -> bool;
    fn validité(&self) -> VDomaine;

    fn affiner(&self, autre:&DonneeBrut) -> Option<DonneeBrut>;
    fn convertir(&self, facteur:f32) -> Option<DonneeBrut>;

    fn add(&self, autre:&DonneeBrut, domaine:&VDomaine) -> Option<DonneeBrut>;
    fn sub(&self, autre:&DonneeBrut, domaine:&VDomaine) -> Option<DonneeBrut>;
    fn oppose(&self) -> Option<DonneeBrut>;

    fn mul(&self, autre:&DonneeBrut, domaine:&VDomaine) -> Option<DonneeBrut>;
    fn div(&self, autre:&DonneeBrut, domaine:&VDomaine) -> Option<DonneeBrut>;
    fn inverse(&self) -> Option<DonneeBrut>;

    fn scale(&self, facteur : f32) -> Option<DonneeBrut>;
}

pub trait DEditable {
    fn texte(&self) -> &String;
    fn changer_texte(&mut self, s:&String);
}