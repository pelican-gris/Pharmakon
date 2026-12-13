use serde::{Deserialize, Serialize};
use chrono::{DateTime, Local, NaiveDateTime, TimeDelta, Utc};
use std::ops::{Add, Sub};

use crate::corpus::donnee::TypeDonnee;
use crate::corpus::donnee::Donnee;
use crate::corpus::donnee::ddonnee::DDonnee;
use crate::corpus::donnee::ddonnee::DEditable;
use crate::corpus::donnee::dtexte::DTexte;
use crate::corpus::donnee::unite::BibliothequeUnite;
use crate::corpus::donnee::dnombre::DNombre;
use crate::calculateur::domaine_validite::VDomaine;

// comme date est pas serializable, on doit faire autrement
#[derive(Debug, Clone,Serialize, Deserialize)]
pub struct DDate {
    texte:String,
    timestamp:Option<i64>,
}

/*impl PossedeValidite for DDate {
    fn validité(&self) -> VDomaine {
        if self.timestamp.is_none() {
            VDomaine::Neant
        }
        else {
            VDomaine::Univers
        }
    }
}*/


impl DDonnee for DDate {
    // TODO : a voir si dans en texte, on attend pas la valeur propre
    fn synthese(&self, _bibliotheque:&BibliothequeUnite, _date_actuelle: DDate) -> String {
        self.texte.clone()
    }
    
    fn convertir_type(&self, td: super::TypeDonnee, bibliotheque:&BibliothequeUnite, date_actuelle:DDate) -> Option<super::Donnee> {
        match td {
            TypeDonnee::Texte => {
                Some(Donnee::Texte(DTexte::depuis_texte(self.synthese(bibliotheque, date_actuelle))))

            },
            TypeDonnee::Nombre => {
                match self.en_date() {
                    Some(d) => Some(Donnee::Nombre(DNombre::creer(Some(d.timestamp() as f32), Some(bibliotheque.creer_unite_seconde()), bibliotheque))),
                    None => None,
                }
            },
            TypeDonnee::Date => {
                Some(Donnee::Date(self.clone()))
            },
            _ => None
        }
    }
    
    fn valide(&self) -> bool {
        self.timestamp != None
    }
    
    fn validité(&self) -> VDomaine {
        if self.valide() {VDomaine::Univers} else {VDomaine::Neant}
    }
    
    fn affiner(&mut self, autre:&Donnee, _biblio_u:&BibliothequeUnite) {
        match autre {
            Donnee::Date(d) => {
                self.timestamp = d.timestamp;
                self.texte = d.texte.clone();
            },
            _ => {}
        }
    }
    
    fn add(&self, autre:&Donnee, biblio_u:&BibliothequeUnite, _domaine:&VDomaine) -> Option<Donnee> {
        match autre {
            Donnee::Nombre(rhs) => {
                if let Some(ts_a) = self.en_nombre()
                && let Some(t1) = rhs.convertir(&biblio_u.creer_unite_seconde(), biblio_u)
                && let Some(ts_b) = t1.valeur()
                && let Some(r) = DDate::depuis_nombre(ts_a+*ts_b as i64) {
                    Some(Donnee::Date(r))
                }
                else {
                    None
                }
            },
            _ => None
        }
    }
    
    fn sub(&self, autre:&Donnee, biblio_u:&BibliothequeUnite, _domaine:&VDomaine) -> Option<Donnee> {
        match autre {
            Donnee::Date(rhs) => {
                if let Some(ts_a) = self.en_nombre()
                && let Some(ts_b) = rhs.en_nombre() {
                    Some(Donnee::Nombre(DNombre::creer(Some((ts_a - ts_b) as f32), Some(biblio_u.creer_unite_seconde()), biblio_u)))
                }
                else {
                    None
                }
            },
            _ => None
        }
    }
    
    fn oppose(&self, _biblio_u:&BibliothequeUnite) -> Option<Donnee> {
        None
    }
    
    fn synthese_editable(&self) -> bool {
        true
    }
}

impl DEditable for DDate {
    fn changer_texte(&mut self, nouveau_texte:&String) {
        self.texte = nouveau_texte.clone();
        let t1 = NaiveDateTime::parse_from_str(&self.texte,"%d/%m/%y %H:%M:%S");
        if let Ok(tr1) = t1 {
            self.timestamp = Some(tr1.and_utc().timestamp());
        }
        else{
            let t2 = NaiveDateTime::parse_from_str(&self.texte,"%d/%m/%y %H:%M");
            if let Ok(tr2) = t2 {
                self.timestamp = Some(tr2.and_utc().timestamp());
            }
            else {
                let t3 = NaiveDateTime::parse_from_str(&(self.texte.clone()+" 12:00"),"%d/%m/%y %H:%M");
                if let Ok(tr3) = t3 {
                    self.timestamp = Some(tr3.and_utc().timestamp());
                }
                else {
                    self.timestamp = None;
                }
            }
        }
    }
    
    fn texte(&self) -> &String {
        &self.texte
    }

}

impl DDate {
    pub fn texte_brut(&self) -> String {
        self.texte.clone()
    }

    pub fn aujourdhui() -> Self {
        let date = Local::now();
        DDate{texte:date.format("%d/%m/%y %H:%M:%S").to_string(), timestamp:Some(date.timestamp())}
    }
    pub fn hier() -> Self {
        let date = Local::now().sub(TimeDelta::days(1));
        DDate{texte:date.format("%d/%m/%y %H:%M:%S").to_string(), timestamp:Some(date.timestamp())}
    }
    pub fn demain() -> Self {
        let date = Local::now().add(TimeDelta::days(1));
        DDate{texte:date.format("%d/%m/%y %H:%M:%S").to_string(), timestamp:Some(date.timestamp())}
    }

    pub fn depuis_nombre(dt : i64) -> Option<Self> {
        if let Some(d) = DateTime::from_timestamp(dt, 0) {
            Some(Self{texte:d.format("%d/%m/%y %H:%M:%S").to_string(), timestamp:Some(dt)})
        }
        else{
            None
        }
    }
    pub fn en_date(&self) -> Option<DateTime<Utc>>{
        /*let t1 = NaiveDateTime::parse_from_str(&self.texte,"%d/%m/%y %H:%M:%S");
        if let Ok(tr1) = t1 {
            return Some(tr1.and_utc());
        }

        let t2 = NaiveDateTime::parse_from_str(&self.texte,"%d/%m/%y %H:%M");
        if let Ok(tr2) = t2 {
            return Some(tr2.and_utc());
        }

        let t3 = NaiveDateTime::parse_from_str(&(self.texte.clone()+" 12:00"),"%d/%m/%y %H:%M");
        if let Ok(tr3) = t3 {
            return Some(tr3.and_utc());
        }

        None*/

        match self.timestamp {
            Some(ts) => DateTime::from_timestamp(ts, 0),
            None => None,
        }
    }



    pub fn en_nombre(&self) -> Option<i64> {
        /*if let Some(d) = self.en_date() {
            return Some(d.timestamp());
        }
        None*/
        self.timestamp
    }
    
    pub(crate) fn est_apres(&self, autre: &DDate) -> bool {
        if let Some(self_nbr) = self.en_nombre()
        && let Some(autre_nbr) = autre.en_nombre()
        && self_nbr > autre_nbr {
            true
        }
        else {false}
    }

    pub(crate) fn est_avant(&self, autre: &DDate) -> bool {
        if let Some(self_nbr) = self.en_nombre()
        && let Some(autre_nbr) = autre.en_nombre()
        && self_nbr < autre_nbr {
            true
        }
        else {false}
    }
    
    /*pub(crate) fn changer_texte(&mut self, nouveau_texte: &String) {
        
        

        
    }
    
    pub(crate) fn texte(&self) -> &String {
        &self.texte
    }*/
    
    pub(crate) fn depuis_texte(s: &String) -> Self {
        let mut r = Self::aujourdhui();
        r.changer_texte(s);
        r
    }
}

impl DDate {

    /*pub fn sub(&self, rhs: &Self, biblio_u : &BibliothequeUnite) -> Option<DNombre> {
        if let Some(ts_a) = self.en_nombre()
        && let Some(ts_b) = rhs.en_nombre() {
            let mut d_r_mut = DNombre::creer(0.0, biblio_u.creer_unite_seconde(), biblio_u);
            d_r_mut.changer_valeur((ts_a - ts_b) as f32);
            d_r_mut.changer_unite(biblio_u.creer_unite_seconde(), biblio_u);

            Some(d_r_mut)
        }
        else {
            None
        }
    }*/
}

impl Default for DDate {
    fn default() -> Self {
        DDate::aujourdhui()
    }
}