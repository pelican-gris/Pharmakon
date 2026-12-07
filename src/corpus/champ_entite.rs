use serde::{Deserialize, Serialize};

use super::donnee::Donnee;

use crate::{calculateur::{calculateur::Calculateur, domaine_validite::VDomaine, donnee_calc::DonneeCalc}, corpus::{donnee::{ddate::DDate, ddonnee::DDonnee, dtexte::DTexte, unite::{BibliothequeUnite, PossedeUnite}}, registre::Registrable}, message::message::AttributMessage};

#[derive(Clone, Serialize, Deserialize)]
pub struct ChampEntite {
    id:usize,
    //favori:bool,
    //visible:bool,
    clef:String,
    valeur:Donnee,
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
            valeur:Donnee::Texte(DTexte::depuis_texte(String::new())),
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

    fn actualiser(&mut self, message:AttributMessage, bibliotheque:&BibliothequeUnite, date_actuelle:DDate) {
        match message {
            AttributMessage::ChangerClef (nouvelle_clef) => self.clef = nouvelle_clef,
            AttributMessage::ChangerTexte (nouvelle_val) => {
                if let Some(mut ge) = self.valeur.gest_editable_mut() {
                    ge.changer_texte(&nouvelle_val);
                }
            },
            //AttributMessage::ChangerSource (nouvelle_source) => self.source = nouvelle_source,
            AttributMessage::ChangerType(type_donnee) =>{
                match self.valeur.convertir_type(type_donnee.clone(), bibliotheque, date_actuelle) {
                    Some(v) => self.valeur = v,
                    None => self.valeur = Donnee::creer(type_donnee, bibliotheque),
                }
            },
            AttributMessage::ChangerUnite(texte) => {
                if let Donnee::Nombre(mut n) = self.valeur.clone() {
                    n.changer_texte_unite(&texte, bibliotheque);
                    self.valeur = Donnee::Nombre(n);
                }
                if let Donnee::Courbe(mut dc) = self.valeur.clone() {
                    dc.changer_texte_unite(&texte, bibliotheque);
                    self.valeur = Donnee::Courbe(dc);
                }
            },
            AttributMessage::ChangerDateEnregistrement(ts, sd) => {
                if let Donnee::Courbe(mut dc) = self.valeur.clone() {
                    dc.changer_date_enregistrement(ts, sd);
                    self.valeur = Donnee::Courbe(dc);
                }
            },
            AttributMessage::ChangerValeurEnregistrement(ts, sv) => {
                if let Donnee::Courbe(mut dc) = self.valeur.clone() {
                    dc.changer_valeur_enregistrement(ts, sv);
                    self.valeur = Donnee::Courbe(dc);
                }
            },
            AttributMessage::AjouterEnregistrement => {
                if let Donnee::Courbe(mut dc) = self.valeur.clone() {
                    dc.ajouter_enregistrement_vierge();
                    self.valeur = Donnee::Courbe(dc);
                }
            },
            AttributMessage::ChangerInterpolationEnregistrement(ts, interpolation) => {
                if let Donnee::Courbe(mut dc) = self.valeur.clone() {
                    dc.changer_interpolation(ts, interpolation);
                    self.valeur = Donnee::Courbe(dc);
                }
            },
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

    /*pub fn visible(&self) -> bool {
        self.visible
    }
    pub fn favori(&self) -> bool {
        self.favori
    }*/
    pub fn valeur(&self) -> &Donnee {
        &self.valeur
    }
    
    pub(crate) fn editable(&self) -> bool {
        /*match &self.valeur {
            Donnee::Texte(_) => true,
            Donnee::Nombre(_) => false,
            //Donnee::Vide => false,
            Donnee::Date(_) => true,
            //Donnee::Image(_) => false,
            Donnee::Courbe(_) => false,
            Donnee::Probabilité(_) => false,
        }*/
        self.valeur.gest_editable().is_some()
    }
    
    pub(crate) fn texte(&self, bibliotheque_unite: &BibliothequeUnite, calc:&Calculateur, date_actuelle:DDate) -> String {
        match &self.valeur {
            Donnee::Nombre(dnombre) => {
                if dnombre.valide() {
                    dnombre.synthese(bibliotheque_unite, date_actuelle)
                }
                else {
                    if let Some(rc) = self.ref_calc 
                    && let Some(DonneeCalc::Simple(md,Donnee::Nombre(dn) )) = calc.acceder(rc) 
                    && dn.validité() != VDomaine::Neant {
                        if let Some(unite) = dnombre.unite() 
                        && let Some(conversion) = dn.convertir(unite, bibliotheque_unite) {
                            conversion.synthese(bibliotheque_unite, date_actuelle)
                        }
                        else{
                            dn.synthese(bibliotheque_unite, date_actuelle)
                        }
                    }
                    else {
                        dnombre.synthese(bibliotheque_unite, date_actuelle)
                    }
                }
            },
            Donnee::Courbe(dcourbe) => {
                if dcourbe.enregistrement().len() > 0 {
                    dcourbe.synthese(bibliotheque_unite, date_actuelle)
                }
                else {
                    if let Some(rc) = self.ref_calc 
                    && let Some(DonneeCalc::Simple(md,Donnee::Courbe(dc) )) = calc.acceder(rc) 
                    && dc.validité() != VDomaine::Neant {
                        if let Some(unite) = dcourbe.unite() 
                        && let Some(conversion) = dc.convertir(unite, bibliotheque_unite) {
                            conversion.synthese(bibliotheque_unite, date_actuelle)
                        }
                        else{
                            dc.synthese(bibliotheque_unite, date_actuelle)
                        }
                    }
                    else {
                        dcourbe.synthese(bibliotheque_unite, date_actuelle)
                    }
                }
            },
            _ => self.valeur.synthese(bibliotheque_unite, date_actuelle)
        }
    }
    /*pub fn source(&self) -> &String {
        &self.source
    }*/
}
