use crate::{calculateur::domaine_validite::VDomaine, corpus::donnee::{Donnee, TypeDonnee, ddate::DDate, unite::BibliothequeUnite}};

pub trait DDonnee {
    fn synthese(&self, bibliotheque:&BibliothequeUnite, date_actuelle: DDate) -> String;
    fn synthese_editable(&self) -> bool;
    fn convertir_type(&self, td: TypeDonnee, bibliotheque:&BibliothequeUnite, date_actuelle:DDate) -> Option<Donnee>;
    fn valide(&self) -> bool;
    fn validité(&self) -> VDomaine;

    fn affiner(&mut self, autre:&Donnee, biblio_u:&BibliothequeUnite);

    fn add(&self, autre:&Donnee, biblio_u:&BibliothequeUnite, domaine:&VDomaine) -> Option<Donnee>;
    fn sub(&self, autre:&Donnee, biblio_u:&BibliothequeUnite, domaine:&VDomaine) -> Option<Donnee>;
    fn oppose(&self, biblio_u:&BibliothequeUnite) -> Option<Donnee>;
}

pub trait DEditable {
    fn texte(&self) -> &String;
    fn changer_texte(&mut self, s:&String);
}