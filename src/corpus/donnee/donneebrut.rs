use serde::{Deserialize, Serialize};

use crate::corpus::donnee::TypeDonnee;
use crate::corpus::donnee::ddonnee::DDonneeBrut;
use crate::corpus::donnee::dtexte::DTexte;
use crate::corpus::donnee::dnombre::DNombre;
use crate::corpus::donnee::ddate::DDate;
use crate::corpus::donnee::dcourbe::DCourbe;

#[derive(Debug, Clone,Serialize, Deserialize)]
pub enum DonneeBrut {
    Texte(DTexte),
    Nombre(DNombre),
    //Vide,
    Date(DDate),
    //Image(String),
    Courbe(DCourbe),
    //Probabilité(DProba),
}

impl DonneeBrut {
    pub fn contenu(&self) -> Box<&dyn DDonneeBrut> {
        match self {
            DonneeBrut::Texte(s) => Box::new(s),
            DonneeBrut::Nombre(x) => Box::new(x),
            //Donnee::Vide => String::new(),
            DonneeBrut::Date(s) => Box::new(s),
            //Donnee::Image(s) => Box::new(s),
            DonneeBrut::Courbe(c) => Box::new(c),
            //DonneeBrut::Probabilité(p) => Box::new(p),
        }
    }

    pub fn contenu_mut(&mut self) -> Box<&mut dyn DDonneeBrut> {
        match self {
            DonneeBrut::Texte(s) => Box::new(s),
            DonneeBrut::Nombre(x) => Box::new(x),
            //Donnee::Vide => String::new(),
            DonneeBrut::Date(s) => Box::new(s),
            //Donnee::Image(s) => Box::new(s),
            DonneeBrut::Courbe(c) => Box::new(c),
            //DonneeBrut::Probabilité(p) => Box::new(p),
        }
    }

    /*pub fn gest_unite(&self) -> Option<&dyn PossedeUnite> {
        match self {
            DonneeBrut::Texte(_s) => None,
            DonneeBrut::Nombre(x) => Some(x),
            //Donnee::Vide => String::new(),
            DonneeBrut::Date(_s) => None,
            //Donnee::Image(s) => Box::new(s),
            DonneeBrut::Courbe(c) => Some(c),
            //DonneeBrut::Probabilité(p) => Some(p),
        }
    }*/

    /*pub fn gest_maillage(&self) -> Option<&dyn PossedeMaillage> {
        match self {
            DonneeBrut::Texte(_s) => None,
            DonneeBrut::Nombre(_x) => None,
            //Donnee::Vide => String::new(),
            DonneeBrut::Date(_s) => None,
            //Donnee::Image(s) => Box::new(s),
            DonneeBrut::Courbe(_c) => None,
            DonneeBrut::Probabilité(p) => Some(p),
        }
    }*/

    /*pub fn gest_editable_mut(&mut self) -> Option<&mut dyn DEditable> {
        match self {
            DonneeBrut::Texte(s) => Some(s),
            DonneeBrut::Nombre(x) => Some(x),
            //Donnee::Vide => String::new(),
            DonneeBrut::Date(d) => Some(d),
            //Donnee::Image(s) => Box::new(s),
            DonneeBrut::Courbe(_c) => None,
            //DonneeBrut::Probabilité(_p) => None,
        }
    }

    pub fn gest_editable(&self) -> Option<& dyn DEditable> {
        match self {
            DonneeBrut::Texte(s) => Some(s),
            DonneeBrut::Nombre(_x) => None,
            //Donnee::Vide => String::new(),
            DonneeBrut::Date(_s) => None,
            //Donnee::Image(s) => Box::new(s),
            DonneeBrut::Courbe(_c) => None,
            //DonneeBrut::Probabilité(_p) => None,
        }
    }*/


    pub fn synthese(&self, date_actuelle:Option<DDate>) -> String {
        self.contenu().synthese(date_actuelle)
    }

    pub fn type_donnee(&self) -> TypeDonnee {
        match self {
            DonneeBrut::Texte(_) => TypeDonnee::Texte,
            DonneeBrut::Nombre(_dnombre) => TypeDonnee::Nombre,
            //Donnee::Vide => TypeDonnee::Vide,
            DonneeBrut::Date(_ddate) => TypeDonnee::Date,
            //Donnee::Image(_) => TypeDonnee::Image,
            DonneeBrut::Courbe(_dcourbe) => TypeDonnee::Courbe,
            // TODO : retenir le generateur ?
            //DonneeBrut::Probabilité(_dproba) => TypeDonnee::Probabilité(GenerateurTypeDonnee::SansGenerateur),
        }
    }

    // o_id sert à donner un id à la dimension de fond de la probabilité generée
    pub(crate) fn creer(type_donnee: TypeDonnee/*,  bibliotheque:&BibliothequeUnite, unite:Option<Unite>*/) -> DonneeBrut {
        match type_donnee {
            TypeDonnee::Texte => DonneeBrut::Texte(DTexte::depuis_texte(String::new())),
            TypeDonnee::Nombre => DonneeBrut::Nombre(DNombre::creer(0.0)),
            //TypeDonnee::Vide => Donnee::Vide,
            TypeDonnee::Date => DonneeBrut::Date(DDate::aujourdhui()),
            //TypeDonnee::Image => Donnee::Image(String::new()),
            //TypeDonnee::NA => Donnee::Vide,
            TypeDonnee::Courbe => DonneeBrut::Courbe(DCourbe::creer()),
            //TypeDonnee::Probabilité(generateur_type_donnee) => DonneeBrut::Probabilité(DProba::creer(generateur_type_donnee)),
        }
    }
    
    pub(crate) fn creer_depuis_texte(type_donnee: TypeDonnee, nouvelle_val: String) -> Option<DonneeBrut> {
        match type_donnee {
            TypeDonnee::Texte => Some(DonneeBrut::Texte(DTexte::depuis_texte(nouvelle_val))),
            TypeDonnee::Nombre => Some(DonneeBrut::Nombre(DNombre::depuis_texte(&nouvelle_val)?)),
            //TypeDonnee::Vide => Donnee::Vide,
            TypeDonnee::Date => Some(DonneeBrut::Date(DDate::depuis_texte(&nouvelle_val)?)),
            //TypeDonnee::Image => Donnee::Image(String::new()),
            //TypeDonnee::NA => Donnee::Vide,
            TypeDonnee::Courbe => Some(DonneeBrut::Courbe(DCourbe::creer())),
            //TypeDonnee::Probabilité(generateur_type_donnee) => DonneeBrut::Probabilité(DProba::creer(generateur_type_donnee)),
        }
    }
}

impl DDonneeBrut for DonneeBrut {
    fn synthese(&self, date_actuelle: Option<DDate>) -> String {
        self.contenu().synthese(date_actuelle)
    }

    fn synthese_editable(&self) -> bool {
        self.contenu().synthese_editable()
    }

    fn convertir_type(&self, td: TypeDonnee, date_actuelle: Option<DDate>/*, bibliotheque:&BibliothequeUnite, date_actuelle:DDate*/) -> Option<DonneeBrut> {
        self.contenu().convertir_type(td, date_actuelle)
    }

    fn validité(&self) -> crate::calculateur::domaine_validite::VDomaine {
        self.contenu().validité()
    }

    fn affiner(&self, autre:&DonneeBrut) -> Option<DonneeBrut> {
        self.contenu().affiner(autre)
    }

    fn convertir(&self, facteur:f32) -> Option<DonneeBrut> {
        self.contenu().convertir(facteur)
    }

    fn add(&self, autre:&DonneeBrut, domaine:&crate::calculateur::domaine_validite::VDomaine) -> Option<DonneeBrut> {
        // TODO gerer unite
        self.contenu().add(autre, domaine)
    }

    fn sub(&self, autre:&DonneeBrut, domaine:&crate::calculateur::domaine_validite::VDomaine) -> Option<DonneeBrut> {
        // TODO gerer unite
        self.contenu().sub(autre, domaine)
    }

    fn oppose(&self) -> Option<DonneeBrut> {
        self.contenu().oppose()
    }

    fn mul(&self, autre:&DonneeBrut, domaine:&crate::calculateur::domaine_validite::VDomaine) -> Option<DonneeBrut> {
        self.contenu().mul(autre, domaine)
    }

    fn div(&self, autre:&DonneeBrut, domaine:&crate::calculateur::domaine_validite::VDomaine) -> Option<DonneeBrut> {
        self.contenu().div(autre, domaine)
    }

    fn inverse(&self) -> Option<DonneeBrut> {
        self.contenu().inverse()
    }
    
    fn scale(&self, facteur : f32) -> Option<DonneeBrut> {
        self.contenu().scale(facteur)
    }
}

/*impl DDonneeBrut for DonneeBrut {
    fn convertir_type(&self, td: TypeDonnee/*, bibliotheque:&BibliothequeUnite, date_actuelle:DDate*/) -> Option<DonneeBrut> {
        self.contenu().convertir_type(td/*, bibliotheque, date_actuelle*/)
    }

    fn synthese(&self, bibliotheque:&BibliothequeUnite, date_actuelle:DDate) -> String {
        self.contenu().synthese(bibliotheque, date_actuelle)
    }

    fn valide(&self) -> bool{
        self.contenu().valide()
    }

    fn validité(&self) -> VDomaine {
        self.contenu().validité()
    }
    
    fn affiner(&mut self, autre:&DonneeBrut, biblio_u:&BibliothequeUnite) {
        self.contenu_mut().affiner(autre, biblio_u);
    }
    
    fn add(&self, autre:&DonneeBrut, biblio_u:&BibliothequeUnite, domaine:&VDomaine) -> Option<DonneeBrut> {
        self.contenu().add(autre, biblio_u, domaine)
    }

    fn sub(&self, autre:&DonneeBrut, biblio_u:&BibliothequeUnite, domaine:&VDomaine) -> Option<DonneeBrut> {
        self.contenu().sub(autre, biblio_u, domaine)
    }

    fn oppose(&self, biblio_u:&BibliothequeUnite) -> Option<DonneeBrut> {
        self.contenu().oppose(biblio_u)
    }
    
    fn synthese_editable(&self) -> bool {
        self.contenu().synthese_editable()
    }
}*/
/*
impl DDonnee for DonneeBrut {
    fn convertir_type(&self, td: TypeDonnee, bibliotheque:&BibliothequeUnite, date_actuelle:DDate) -> Option<DonneeBrut> {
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
    }

    fn valide(&self) -> bool{
        self.contenu().valide()
    }

    fn validité(&self) -> VDomaine {
        self.contenu().validité()
    }
    
    fn affiner(&mut self, autre:&DonneeBrut, biblio_u:&BibliothequeUnite) {
        self.contenu_mut().affiner(autre, biblio_u);
    }
    
    fn add(&self, autre:&DonneeBrut, biblio_u:&BibliothequeUnite, domaine:&VDomaine) -> Option<DonneeBrut> {
        self.contenu().add(autre, biblio_u, domaine)
    }

    fn sub(&self, autre:&DonneeBrut, biblio_u:&BibliothequeUnite, domaine:&VDomaine) -> Option<DonneeBrut> {
        self.contenu().sub(autre, biblio_u, domaine)
    }

    fn oppose(&self, biblio_u:&BibliothequeUnite) -> Option<DonneeBrut> {
        self.contenu().oppose(biblio_u)
    }
    
    fn synthese_editable(&self) -> bool {
        self.contenu().synthese_editable()
    }
}*/

