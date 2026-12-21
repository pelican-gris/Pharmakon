use serde::{Deserialize, Serialize};

use crate::corpus::donnee::{dcourbe::Interpolation, ddate::DDate, ddonnee::DDonneeBrut, dnombre::DNombre, dtexte::DTexte, parametre::Parametre};


#[derive(Debug, Clone,Serialize, Deserialize)]
pub struct PointCourbe{
    pub date:Parametre<DDate>,
    pub valeur:Parametre<DNombre>,
    pub pente:f32,
    pub interpolation:Interpolation,
}

impl PointCourbe {
    pub fn creer(date:DDate, valeur:DNombre, interpolation:Interpolation) -> Self {
        Self { 
            //timestamp: date.en_nombre(), 
            date: Parametre::creer(date.synthese(None), date), 
            valeur : Parametre::creer(valeur.synthese(None), valeur), 
            pente: 0.0, 
            interpolation, 
        }
    }

    pub fn texte_date(&self) -> &String{
        self.date.texte()
    }

    pub fn texte_valeur(&self) -> &String{
        self.valeur.texte()
    }

    
    pub fn changer_texte_date(&mut self, sd: String)  {
        self.date = Parametre::creer_option(sd.clone(), DDate::depuis_texte(&sd));
    }
    
    pub fn changer_texte_valeur(&mut self, sv: String) {
        self.valeur = Parametre::creer_option(sv.clone(), DNombre::depuis_texte(&sv));
    }
    
    fn timestamp(&self) -> Option<i64> {
        Some(self.date.contenu().clone()?.en_nombre())
    }

    fn changer_date(&mut self, date: DDate) {
        self.date = Parametre::creer(date.synthese(None), date);
    }
    
    pub fn changer_interpolation(&mut self, interpolation: Interpolation)  {
        self.interpolation = interpolation;
    }
    
    pub(crate) fn changer_pente(&mut self, pb: f32)  {
        self.pente = pb;
    }
    
    pub(crate) fn pente(&self) -> f32 {
        self.pente
    }
}
