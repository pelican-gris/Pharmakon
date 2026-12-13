
use crate::{calculateur::domaine_validite::*, corpus::donnee::{Donnee, TypeDonnee, ddate::DDate, ddonnee::{DDonnee, DEditable}, dtexte::DTexte, unite::{BibliothequeUnite, PossedeUnite}}};

use super::unite::Unite;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone,Serialize, Deserialize)]
pub struct DNombre {
    #[serde(alias = "texte")]
    texte_valeur : String,
    valeur : Option<f32>,
    #[serde(default)]
    texte_unite : String,
    unite : Option<Unite>,
}

impl Default for DNombre {
    fn default() -> Self {
        Self { 
            texte_valeur:  Default::default(), 
            valeur: Default::default(), 
            texte_unite: Default::default(), 
            unite: None }
    }
}

/*impl PossedeValidite for DNombre {
    fn validité(&self) -> VDomaine {
        if !self.valeur.is_none() {
            VDomaine::Univers
        }
        else{
            VDomaine::Neant
        }
    }
}*/

impl PossedeUnite for DNombre {
    fn unite(&self) -> &Option<Unite> {
        &self.unite
    }

    fn changer_unite(&mut self, u:Unite, biblio_u:&BibliothequeUnite) {
        self.unite = Some(u.clone());
        self.texte_unite = biblio_u.unite_en_texte(&u);
    }
}

impl DDonnee for DNombre {
    fn synthese(&self, bibliotheque:&BibliothequeUnite, _date_actuelle: super::ddate::DDate) -> String {
        //self.texte_valeur.clone() +" "+ &self.texte_unite
        let mut r = String::new();
        if let Some(v) = &self.valeur {
            r+=&(v.to_string()+" ");
        }

        if let Some(u) = &self.unite {
            r+=&bibliotheque.unite_en_texte(u);
        }
        r
    }
    
    fn convertir_type(&self, td: super::TypeDonnee, bibliotheque:&BibliothequeUnite, date_actuelle:super::ddate::DDate) -> Option<super::Donnee> {
        match td {
            TypeDonnee::Texte => {
                Some(Donnee::Texte(DTexte::depuis_texte(self.synthese(bibliotheque, date_actuelle))))
            },

            TypeDonnee::Nombre => {
                Some(Donnee::Nombre(self.clone()))
            },
            TypeDonnee::Courbe => {
                match self.valeur {
                    Some(dt) => match DDate::depuis_nombre(dt as i64) {
                        Some(d) => Some(Donnee::Date(d)),
                        None => None,
                    },
                    None => None,
                }
            },
            _ => None
            /*Pour date : ? Donnee::Nombre(n) => match n.valeur() {
                        Some(dt) => match DDate::depuis_nombre(*dt as i64) {
                            Some(d) => Some(Donnee::Date(d)),
                            None => None,
                        },
                        None => None,
                    }*/
        }
    }
    
    fn valide(&self) -> bool {
        self.valeur != None
    }
    
    fn validité(&self) -> VDomaine {
        if self.valide() {VDomaine::Univers} else {VDomaine::Neant}
    }
    
    fn affiner(&mut self, a:&Donnee, biblio_u:&BibliothequeUnite) {
        match a {
            Donnee::Nombre(autre) => {
                if self.valeur.is_none()
                && let Some(u1) = &self.unite
                && let Some(n) = autre.convertir(u1, biblio_u){
                    self.valeur = n.valeur;
                    self.texte_valeur = n.texte_valeur;
                }
            },
            _ => {}
        }
    }
    
    fn add(&self, a:&Donnee, biblio_u:&BibliothequeUnite, domaine:&VDomaine) -> Option<Donnee> {
        println!("somme");
        match a {
            Donnee::Nombre(autre) => {
                if let Some(u_s) = &self.unite()
                && let Some(u_a) = &autre.unite() 
                && biblio_u.grandeur(u_s) == biblio_u.grandeur(u_a) {
                    let mut r = self.clone();
                    if let Some(cb) = autre.convertir(u_s, biblio_u) {
                        if let Some(va) = self.valeur
                        && let Some(vb) = cb.valeur {
                            r.changer_valeur(va+vb);
                        }
                        else {
                            r.changer_texte_valeur(&String::new());
                        }
                        Some(Donnee::Nombre(r))

                    }
                    else {
                        println!("echec de la somme (nombre) {:?} {:?}",self.unite, autre.unite);
                        None
                    }
                }
                else {
                    None
                }
            },
            Donnee::Date(d) => {d.add(&Donnee::Nombre(self.clone()), biblio_u, domaine)},
            Donnee::Courbe(d) => {d.add(&Donnee::Nombre(self.clone()), biblio_u, domaine)},
            _ => None
        }
    }
    
    fn sub(&self, autre:&Donnee, biblio_u:&BibliothequeUnite, domaine:&VDomaine) -> Option<Donnee> {
        match autre.oppose(biblio_u) {
            Some(d) => self.add(&d, biblio_u, domaine),
            None => None,
        }
        
    }
    
    fn oppose(&self, _biblio_u:&BibliothequeUnite) -> Option<Donnee> {
        let mut r = self.clone();
        if let Some(v) = r.valeur {
            r.changer_valeur(-v);
        }
        Some(Donnee::Nombre(r))
    }
    
    fn synthese_editable(&self) -> bool {
        false
    }
}

impl DEditable for DNombre {
    fn changer_texte(&mut self, s:&String) {
        self.changer_texte_valeur(s);
    }
    
    fn texte(&self) -> &String {
        &self.texte_valeur
    }

}
impl DNombre {
    /*pub fn texte(&self, _bibliotheque:&BibliothequeUnite) -> String {
        self.texte_valeur.clone() +" "+ &self.texte_unite
    }*/

    fn texte_val_unite(valeur:f32, _unite:Unite, _bibliotheque:&BibliothequeUnite) -> String {
        valeur.to_string()/*+" "+&bibliotheque.unite_en_texte(&unite)*/
    }
    
    pub(crate) fn creer_vierge() -> Self {
        Self{texte_valeur : String::new(), texte_unite:String::new(), valeur:None, unite:None}
    }

    pub(crate) fn creer(valeur: Option<f32>, unite:Option<Unite>, bibliotheque:&BibliothequeUnite) -> Self {
        // ul n'est utilisé que pour générer les chaines de textes, etc...
        let mut texte_valeur = String::new();
        let mut texte_unite = String::new();

        if let Some(ur) = unite.clone()
        && let Some(v) = valeur.clone() {
            texte_valeur = Self::texte_val_unite(v, ur.clone(), bibliotheque);
            texte_unite = bibliotheque.unite_en_texte(&ur);
        }
        Self{texte_valeur, texte_unite, valeur, unite}
    }

    
    pub(crate) fn depuis_texte(s: &String, bibliotheque:&BibliothequeUnite) -> Option<Self> {
        let mut r = DNombre::creer(None, Some(Unite::creer()), bibliotheque);
        let success = r.changer_texte_valeur(s);

        match success {
            true => Some(r),
            false => None,
        }
    }
    
    pub(crate) fn changer_texte_valeur(&mut self, nouveau_texte: &String) -> bool {
        self.texte_valeur = nouveau_texte.clone();
        match nouveau_texte.parse::<f32>() {
            Ok(v) => {
                self.valeur = Some(v);
                true
            },
            Err(_) => {
                self.valeur = None;
                false
            },
        }
    }

    pub(crate) fn changer_texte_unite(&mut self, nouveau_texte_unite: &String, bibliotheque:&BibliothequeUnite) -> bool {
        self.texte_unite = nouveau_texte_unite.clone();
        self.unite = bibliotheque.unite_depuis_texte(nouveau_texte_unite);
        !self.unite.is_none()
    }
    
    pub fn texte_valeur(&self) -> &String {
        &self.texte_valeur
    }

    pub fn texte_unite(&self) -> &String {
        &self.texte_unite
    }

    pub(crate) fn valeur(&self) -> &Option<f32> {
        &self.valeur
    }

    pub fn changer_valeur(&mut self, v:f32) {
        self.valeur = Some(v);
        self.texte_valeur = v.to_string();
    }
    
    pub fn convertir(&self, u:&Unite, biblio_u:&BibliothequeUnite) -> Option<Self> {
        
        if let Some(v) = self.valeur
        && let Some(u_s) = &self.unite
        && let Some(nv) = biblio_u.essayer_convertir(v, u_s, u) {
            return Some(Self::creer(Some(nv), Some(u.clone()), biblio_u))
        }
        None
    }
    
    pub(crate) fn inverse(&self, biblio_u:&BibliothequeUnite) -> Self {
        if let Some(u_s) = &self.unite {
            match self.valeur {
                Some(v) => DNombre::creer(Some(1.0/v), Some(u_s.inverse()), biblio_u),
                None => {
                    let mut r = DNombre::creer(None, Some(u_s.inverse()), biblio_u);
                    r.valeur = None;

                    r
                },
            }
        }
        else {
            DNombre::creer_vierge()
        }
        
    }
    
    pub(crate) fn affiner(&mut self, autre: DNombre, biblio_u:&BibliothequeUnite) {
        if let Some(u_s) = &self.unite
        && let Some(u_a) = &autre.unite 
        && biblio_u.grandeur(u_s) == biblio_u.grandeur(u_a)
        && let Some(v) = autre.valeur {
            self.valeur = biblio_u.essayer_convertir(v, u_a, u_s)
        }
    }
}

impl DNombre {
    pub fn mul(&self, rhs: &Self, biblio_u:&BibliothequeUnite) -> DNombre {
        let mut d_r_mut = DNombre::creer(None, Some(Unite::creer()), biblio_u);

        if let Some(ua) = self.unite().clone()
        && let Some(ub) = rhs.unite().clone() {

            if let Some(v_a) = self.valeur().clone()
            && let Some(v_b) = rhs.valeur().clone() {
                let (nouvelle_u, facteur) = ua.multiplier(&ub, biblio_u);
                d_r_mut.changer_valeur((v_a * v_b * facteur) as f32);
                d_r_mut.changer_unite(nouvelle_u, biblio_u);

            }
            else {
                d_r_mut.changer_texte_valeur(&String::new());
            }
        }
        
        d_r_mut
    }
}