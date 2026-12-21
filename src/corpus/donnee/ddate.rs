use serde::{Deserialize, Serialize};
use chrono::{DateTime, Local, NaiveDateTime, TimeDelta, Utc};
use std::ops::{Add, Sub};

use crate::corpus::donnee::TypeDonnee;
use crate::corpus::donnee::DonneeBrut;
use crate::corpus::donnee::ddonnee::DDonneeBrut;
use crate::corpus::donnee::ddonnee::DEditable;
use crate::corpus::donnee::dtexte::DTexte;

use crate::corpus::donnee::unite::BibliothequeUnite;
use crate::corpus::donnee::dnombre::DNombre;
use crate::calculateur::domaine_validite::VDomaine;

// comme date est pas serializable, on doit faire autrement
#[derive(Debug, Clone,Serialize, Deserialize)]
pub struct DDate {
    //texte:String,
    timestamp:i64,
}



impl DDonneeBrut for DDate {
    // TODO : a voir si dans en texte, on attend pas la valeur propre
    fn synthese(&self,  _: Option<DDate>) -> String {
        self.en_texte()
    }
    
    fn convertir_type(&self, td: super::TypeDonnee, date_actuelle:Option<DDate>) -> Option<super::DonneeBrut> {
        match td {
            TypeDonnee::Texte => {
                Some(DonneeBrut::Texte(DTexte::depuis_texte(self.synthese(date_actuelle))))

            },
            TypeDonnee::Nombre => {
                match self.en_date() {
                    Some(d) => Some(DonneeBrut::Nombre(DNombre::creer(d.timestamp() as f32))),
                    None => None,
                }
            },
            TypeDonnee::Date => {
                Some(DonneeBrut::Date(self.clone()))
            },
            _ => None
        }
    }

    
    fn validité(&self) -> VDomaine {
        VDomaine::Univers
    }
    
    // on ne peut pas mieux affiner car on connait deja partout
    fn affiner(&self, a:&DonneeBrut) -> Option<DonneeBrut>{
        Some(DonneeBrut::Date(self.clone()))
    }
    
    fn add(&self, autre:&DonneeBrut, _:&VDomaine) -> Option<DonneeBrut> {
        match autre {
            DonneeBrut::Nombre(rhs) => {
                Some(DonneeBrut::Date(DDate::depuis_nombre(self.en_nombre()+rhs.valeur() as i64)))
            },
            _ => None
        }
    }
    
    fn sub(&self, autre:&DonneeBrut, _domaine:&VDomaine) -> Option<DonneeBrut> {
        match autre {
            DonneeBrut::Date(rhs) => {
                println!("RAS {}",self.en_nombre() - rhs.en_nombre());
                Some(DonneeBrut::Nombre(DNombre::creer((self.en_nombre() - rhs.en_nombre()) as f32)))
            },
            _ => None
        }
    }
    
    fn oppose(&self) -> Option<DonneeBrut> {
        None
    }
    
    fn synthese_editable(&self) -> bool {
        true
    }
    
    fn convertir(&self, facteur:f32) -> Option<DonneeBrut> {
        None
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
        if facteur == 1.0 {
            Some(DonneeBrut::Date(self.clone()))
        }
        else {None}
    }
}

impl DDate {
    pub fn aujourdhui() -> Self {
        let date = Local::now();
        DDate{timestamp:date.timestamp()}
    }
    pub fn hier() -> Self {
        let date = Local::now().sub(TimeDelta::days(1));
        DDate{timestamp:date.timestamp()}
    }
    pub fn demain() -> Self {
        let date = Local::now().add(TimeDelta::days(1));
        DDate{timestamp:date.timestamp()}
    }

    pub fn depuis_nombre(dt : i64) -> Self {
        Self{timestamp:dt}
    }

    pub fn en_date(&self) -> Option<DateTime<Utc>>{
        DateTime::from_timestamp(self.timestamp, 0)
    }

    pub fn en_texte(&self) -> String{
        if let Some(d) = DateTime::from_timestamp(self.timestamp, 0) {
            d.format("%d/%m/%y %H:%M").to_string()
        }
        else {
            String::new()
        }
        
    }

    pub fn en_nombre(&self) -> i64 {
        self.timestamp
    }
    
    pub(crate) fn est_apres(&self, autre: &DDate) -> bool {
        self.en_nombre() > autre.en_nombre()
    }

    pub(crate) fn est_avant(&self, autre: &DDate) -> bool {
        self.en_nombre() < autre.en_nombre()
    }
    
}
impl DDate{
    pub fn depuis_texte(s: &String) -> Option<Self> {
        let mut r = Self::aujourdhui();

        let t1 = NaiveDateTime::parse_from_str(s,"%d/%m/%y %H:%M:%S");
        if let Ok(tr1) = t1 {
            r.timestamp = tr1.and_utc().timestamp();
        }
        else{
            let t2 = NaiveDateTime::parse_from_str(s,"%d/%m/%y %H:%M");
            if let Ok(tr2) = t2 {
                r.timestamp = tr2.and_utc().timestamp();
            }
            else {
                let t3 = NaiveDateTime::parse_from_str(&(s.clone()+" 12:00"),"%d/%m/%y %H:%M");
                if let Ok(tr3) = t3 {
                    r.timestamp = tr3.and_utc().timestamp();
                }
                else {
                    return None;
                }
            }
        }
        Some(r)
    }
}

impl Default for DDate {
    fn default() -> Self {
        DDate::aujourdhui()
    }
}