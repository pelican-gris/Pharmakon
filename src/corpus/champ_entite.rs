use serde::{Deserialize, Serialize};



use crate::corpus::donnee::parametre::Parametre;
use crate::message::message::AttributMessage;
use crate::corpus::registre::Registrable;
use crate::corpus::donnee::unite::BibliothequeUnite;
use crate::corpus::donnee::donneebrut::DonneeBrut;
use crate::corpus::donnee::ddonnee::DDonneeBrut;
use crate::corpus::donnee::ddate::DDate;
use crate::corpus::donnee::BlocDonnee;
use crate::calculateur::donnee_calc::DonneeCalc;
use crate::calculateur::domaine_validite::VDomaine;
use crate::calculateur::calculateur::Calculateur;

#[derive(Clone, Serialize, Deserialize, Debug)]
pub struct ChampEntite {
    id:usize,
    //favori:bool,
    //visible:bool,
    clef:String,
    valeur:BlocDonnee,
    /*#[serde(default)]
    source:String,
    #[serde(default)]
    // TODO : Donnee:Date
    date_consultation:String,*/
    #[serde(skip)]
    ref_calc : Option<usize>,
}

// une forme allégée utilisée dans les modeles
#[derive(Serialize, Deserialize,Clone)]
pub struct ModeleChamp {
    id:usize,
    clef:String,
    //type_donnee
}

impl Registrable for ChampEntite {
    fn creer(id:usize, clef:String) -> Self {
        Self {
            id,
            clef,
            /*favori:false,
            visible:true,*/
            valeur:BlocDonnee::creer_texte_vide(),
            ref_calc:None,
            /*source:String::new(),
            date_consultation:String::new(),*/
        }
    }

    fn id(&self) -> usize {
        self.id
    }

    fn clef(&self) -> &String {
        &self.clef
    }

    fn actualiser(&mut self, message:AttributMessage, bibliotheque:&BibliothequeUnite, date_actuelle:Option<DDate>) {
        match message {
            AttributMessage::ChangerClef (nouvelle_clef) => self.clef = nouvelle_clef,
            _ => self.valeur.actualiser(message, bibliotheque, date_actuelle)
        }
    }
    
    fn initialiser_reference_calculateur(&mut self) {
        self.ref_calc = None;
    }
}


impl ChampEntite {
    pub fn ref_calc(&self) -> Option<usize> {
        self.ref_calc
    }

    pub fn definir_ref_calc(&mut self, id_ref:usize) {
        self.ref_calc = Some(id_ref);
    }

    pub fn valeur(&self) -> &BlocDonnee {
        &self.valeur
    }
    
    /*pub(crate) fn editable(&self) -> bool {
        self.valeur.gest_editable().is_some()
    }*/
    
    pub(crate) fn texte(&self, bibliotheque_unite: &BibliothequeUnite, calc:&Calculateur, date_actuelle:Option<DDate>) -> String {
        if self.valeur.defini() {
            self.valeur.synthese(bibliotheque_unite, date_actuelle)
        }
        else if let Some(rc) = self.ref_calc 
        && let Some(DonneeCalc::Simple(_,db)) = calc.acceder(rc) 
        && db.validité() != VDomaine::Neant {
            db.synthese(bibliotheque_unite, date_actuelle)
        }
        else {
            String::new()
        }
    }
    
    pub(crate) fn synthese_editable(&self) -> bool {
        return self.valeur.type_donnee().synthese_editable()
    }
}
