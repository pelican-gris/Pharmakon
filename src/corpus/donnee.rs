//pub mod formule;
pub mod ddate;
//pub mod dformule;
pub mod dnombre;
pub mod dtexte;
pub mod unite;
pub mod dcourbe;
//pub mod dproba;
pub mod ddonnee;
pub mod fiabilite;
pub mod parametre;
pub mod donneebrut;
pub mod typedonnee;

use ddate::*;
//use dformule::*;
use dnombre::*;
use dtexte::*;
use dcourbe::*;
//use dproba::*;
use ddonnee::*;
use fiabilite::*;
use parametre::*;
use donneebrut::*;
use typedonnee::*;

use serde::{Deserialize, Serialize};

use crate::corpus::donnee::unite::Unite;
use crate::corpus::donnee::unite::PossedeUnite;
use crate::corpus::donnee::unite::BibliothequeUnite;
use crate::calculateur::domaine_validite::VDomaine;
use crate::message::message::AttributMessage;






#[derive(Debug, Clone,Serialize, Deserialize)]
pub struct BlocDonnee {
    type_donnee : TypeDonnee,
    valeur : Parametre<DonneeBrut>,
    unite : Parametre<Unite>,
    source : Parametre<String>,
    fiabilite : Parametre<Fiabilite>,
}

impl BlocDonnee {
    pub fn creer(db:DonneeBrut, unite_o:Option<Unite>, bibliotheque:&BibliothequeUnite, date_actuelle:DDate) -> Self {
        let mut unite = Parametre::vide();

        if let Some(u) = unite_o {
            unite = Parametre::creer_option(bibliotheque.unite_en_texte(&u), Some(u))
        }

        Self { 
            valeur: Parametre::creer(db.synthese(Some(date_actuelle)), db.clone()), 
            unite, 
            source: Parametre::vide(), fiabilite: Parametre::vide(),
            type_donnee : db.type_donnee(), 
        }
    }

    pub fn creer_vide_type(type_donnee:TypeDonnee) -> Self {
        Self { 
            valeur: Parametre::vide(), 
            unite: Parametre::vide(), 
            source: Parametre::vide(), 
            fiabilite: Parametre::vide(),
            type_donnee : type_donnee, 
        }
    }

    pub fn creer_texte_vide() -> Self {
        Self { 
            valeur: Parametre::creer(String::new(), DonneeBrut::Texte(DTexte::depuis_texte(String::new()))), 
            unite: Parametre::vide(), 
            source: Parametre::vide(), 
            fiabilite: Parametre::vide(),
            type_donnee : TypeDonnee::Texte, 
        }
    }


    pub fn contenu(&self) -> &Option<DonneeBrut> {
        self.valeur.contenu()
    }
    
    pub fn valeur(&self) -> &Parametre<DonneeBrut> {
        &self.valeur
    }

    pub(crate) fn convertir_type(&self, type_donnee: TypeDonnee, bibliotheque:&BibliothequeUnite, date_actuelle:Option<DDate>) -> BlocDonnee {
        let mut r = Parametre::vide();
        if let Some(db) = self.valeur.contenu().clone()
        && let Some(dbc) = db.convertir_type(type_donnee.clone(), date_actuelle.clone()) {
            r = Parametre::creer(dbc.synthese(date_actuelle), dbc);
        }

        Self { type_donnee, 
            valeur: r, 
            unite: self.unite.clone(), 
            source: self.source.clone(), 
            fiabilite: self.fiabilite.clone(),
        }
    }
    
    pub(crate) fn changer_texte_unite(&mut self, texte_unite: String, bibliotheque: &BibliothequeUnite) {
        let u = bibliotheque.unite_depuis_texte(&texte_unite);
        self.unite = Parametre::creer_option(texte_unite, u);
    }

    pub(crate) fn changer_unite(&mut self, unite: Unite, bibliotheque: &BibliothequeUnite) {
        self.unite = Parametre::creer(bibliotheque.unite_en_texte(&unite), unite);
    }
    
    pub(crate) fn unite(&self) -> &Parametre<Unite> {
        &self.unite
    }
    
    pub(crate) fn validité(&self) -> VDomaine {
        if let Some(v) = self.valeur.contenu() {
            v.validité()
        }
        else {
            VDomaine::Neant
        }
    }
    
    pub(crate) fn add(&self, d_b: &BlocDonnee, biblio_u: &BibliothequeUnite, domaine: &VDomaine) -> Option<BlocDonnee> {
        if let Some(a) = self.contenu()
        && let Some(b) = d_b.contenu() 
        && let Some(u_a) = self.unite.contenu()
        && let Some(u_b) = d_b.unite.contenu()
        && let Some(facteur) = biblio_u.essayer_convertir(1.0, u_b, u_a) 
        && let Some(bs) = b.scale(facteur) {
            let v= a.add(&bs, domaine);

            match v {
                Some(vr) => return Some(Self {
                    type_donnee: vr.type_donnee(),
                    valeur: Parametre::creer(vr.synthese(None), vr),
                    unite: self.unite.clone(),
                    source: self.source.clone(),
                    fiabilite: self.fiabilite.clone(),
                }),
                None => return Some(Self {
                    type_donnee: self.type_donnee(),
                    valeur: Parametre::creer_option(String::new(), None),
                    unite: self.unite.clone(),
                    source: self.source.clone(),
                    fiabilite: self.fiabilite.clone(),
                }),
            }

        }
        None
    }
    
    pub(crate) fn affiner(&mut self, d_b:&BlocDonnee , biblio_u: &BibliothequeUnite) {
        /*if let Some(u_a) = self.unite.contenu()
        && let Some(u_b) = d_b.unite.contenu() {
            println!("unites : {:?} - {:?}", u_a, u_b);
        }*/

        if let Some(b) = d_b.contenu() 
        && let Some(u_a) = self.unite.contenu()
        && let Some(u_b) = d_b.unite.contenu()
        && let Some(facteur) = biblio_u.essayer_convertir(1.0, u_b, u_a)
        && let Some(bc) = b.convertir(facteur)
        && biblio_u.grandeur(u_a) == biblio_u.grandeur(u_b) {
            match self.contenu() {
                Some(s) => {self.valeur = Parametre::creer_option(bc.synthese(None), s.affiner(&bc));},
                None => {self.valeur = Parametre::creer(bc.synthese(None), bc);},
            }
        }
    }
    
    pub(crate) fn mul(&self, d_b: &BlocDonnee, biblio_u: &BibliothequeUnite, domaine: &VDomaine) -> Option<BlocDonnee> {
        /*if let Some(u_a) = self.unite.contenu()
        && let Some(u_b) = d_b.unite.contenu() {
            println!("unites : {:?} - {:?}", u_a, u_b);
        }*/
        
        if let Some(a) = self.contenu()
        && let Some(b) = d_b.contenu() 
        && let Some(u_a) = self.unite.contenu()
        && let Some(u_b) = d_b.unite.contenu() {
            
            let (u,f) = u_a.multiplier(u_b, biblio_u);
            let v= a.mul(&b, domaine)?.scale(f);

            match v {
                Some(vr) => return Some(Self {
                    type_donnee: vr.type_donnee(),
                    valeur: Parametre::creer(vr.synthese(None), vr),
                    unite: Parametre::creer(biblio_u.unite_en_texte(&u), u),
                    source: self.source.clone(),
                    fiabilite: self.fiabilite.clone(),
                }),
                None => return Some(Self {
                    type_donnee: self.type_donnee(),
                    valeur: Parametre::creer_option(String::new(), None),
                    unite: Parametre::creer(biblio_u.unite_en_texte(&u), u),
                    source: self.source.clone(),
                    fiabilite: self.fiabilite.clone(),
                }),
            }

        }
        None
    }
    
    pub(crate) fn div(&self, d_b: &BlocDonnee, biblio_u: &BibliothequeUnite, domaine: &VDomaine) -> Option<BlocDonnee> {
        if let Some(a) = self.contenu()
        && let Some(b) = d_b.contenu() 
        && let Some(u_a) = self.unite.contenu()
        && let Some(u_b) = d_b.unite.contenu() {
            
            let (u,f) = u_a.multiplier(&u_b.inverse(), biblio_u);
            let v= a.div(&b, domaine)?.scale(f);

            match v {
                Some(vr) => return Some(Self {
                    type_donnee: vr.type_donnee(),
                    valeur: Parametre::creer(vr.synthese(None), vr),
                    unite: Parametre::creer(biblio_u.unite_en_texte(&u), u),
                    source: self.source.clone(),
                    fiabilite: self.fiabilite.clone(),
                }),
                None => return Some(Self {
                    type_donnee: self.type_donnee(),
                    valeur: Parametre::creer_option(String::new(), None),
                    unite: Parametre::creer(biblio_u.unite_en_texte(&u), u),
                    source: self.source.clone(),
                    fiabilite: self.fiabilite.clone(),
                }),
            }

        }
        None
    }
    
    pub(crate) fn sub(&self, d_b: &BlocDonnee, biblio_u: &BibliothequeUnite, domaine: &VDomaine) -> Option<BlocDonnee> {
        /*if let Some(u_a) = self.unite.contenu()
        && let Some(u_b) = d_b.unite.contenu() {
            println!("unites : {:?} - {:?}", u_a, u_b);
        }
        else {println!("unite ??!");}*/
        
        if let Some(a) = self.contenu()
        && let Some(b) = d_b.contenu() 
        && let Some(u_a) = self.unite.contenu()
        && let Some(u_b) = d_b.unite.contenu()
        && let Some(facteur) = biblio_u.essayer_convertir(1.0, u_b, u_a) 
        && let Some(bs) = b.scale(facteur) {
            let v= a.sub(&bs, domaine);
            println!("v : {:?}", v);
            match v {
                Some(vr) => return Some(Self {
                    type_donnee: vr.type_donnee(),
                    valeur: Parametre::creer(vr.synthese(None), vr),
                    unite: self.unite.clone(),
                    source: self.source.clone(),
                    fiabilite: self.fiabilite.clone(),
                }),
                None => return Some(Self {
                    type_donnee: self.type_donnee(),
                    valeur: Parametre::creer_option(String::new(), None),
                    unite: self.unite.clone(),
                    source: self.source.clone(),
                    fiabilite: self.fiabilite.clone(),
                }),
            }
        }

        None
    }
    
    pub(crate) fn synthese(&self, bibliotheque_unite: &BibliothequeUnite, date_actuelle: Option<DDate>) -> String {
        let mut r = String::new();
        if let Some(v) = self.valeur.contenu() {
            r+= &v.synthese(date_actuelle);
            if let Some(u) = self.unite().contenu() {
                r=r+" "+&bibliotheque_unite.unite_en_texte(&u);
            }
        }

        r
    }

    pub fn defini(&self) -> bool {
        self.valeur.contenu().is_some()
    }
    
    pub(crate) fn type_donnee(&self) -> TypeDonnee {
        self.type_donnee.clone()
    }
    
    pub(crate) fn actualiser(&mut self, message: crate::message::message::AttributMessage, bibliotheque: &BibliothequeUnite, date_actuelle: Option<DDate>) {
        match message { 
            AttributMessage::ChangerTexte (nouvelle_val) => {
                self.valeur = Parametre::creer_option(nouvelle_val.clone(), DonneeBrut::creer_depuis_texte(self.type_donnee(), nouvelle_val));
            },
            //AttributMessage::ChangerSource (nouvelle_source) => self.source = nouvelle_source,
            AttributMessage::ChangerType(type_donnee) =>{
                if let Some(c) = self.valeur.contenu() {
                    if let Some(cr) = c.convertir_type(type_donnee.clone(), date_actuelle.clone()) {
                        self.valeur = Parametre::creer(cr.synthese(date_actuelle), cr);
                        self.type_donnee = type_donnee;
                    }
                    else {
                        self.valeur = Parametre::creer_option(String::new(), None);
                        self.type_donnee = type_donnee;
                    }
                }
                
            },

            AttributMessage::ChangerUnite(texte) => {
                self.unite = Parametre::creer_option(texte.clone(), bibliotheque.unite_depuis_texte(&texte));
            },
            /*AttributMessage::ChangerDateEnregistrement(ts, sd) => {
                if let DonneeBrut::Courbe(mut dc) = self.valeur.clone() {
                    dc.changer_date_enregistrement(ts, sd);
                    self.valeur = DonneeBrut::Courbe(dc);
                }
            },
            AttributMessage::ChangerValeurEnregistrement(ts, sv) => {
                if let DonneeBrut::Courbe(mut dc) = self.valeur.clone() {
                    dc.changer_valeur_enregistrement(ts, sv);
                    self.valeur = DonneeBrut::Courbe(dc);
                }
            },
            AttributMessage::AjouterEnregistrement => {
                if let DonneeBrut::Courbe(mut dc) = self.valeur.clone() {
                    dc.ajouter_enregistrement_vierge();
                    self.valeur = DonneeBrut::Courbe(dc);
                }
            },
            AttributMessage::ChangerInterpolationEnregistrement(ts, interpolation) => {
                if let DonneeBrut::Courbe(mut dc) = self.valeur.clone() {
                    dc.changer_interpolation(ts, interpolation);
                    self.valeur = DonneeBrut::Courbe(dc);
                }
            },*/
            _ => {}
        }
    }
    

}




