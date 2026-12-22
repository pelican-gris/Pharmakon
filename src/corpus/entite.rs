use serde::{Deserialize, Serialize};

use super::registre::Registre;

use crate::corpus::champ_entite::ChampEntite;
use crate::corpus::donnee::ddate::DDate;
use crate::corpus::donnee::unite::BibliothequeUnite;
use crate::corpus::formule::Formule;
use crate::message::message::EntiteMessage;
use crate::message::message::LAttributSelection;

#[derive(Clone, Serialize, Deserialize, Debug)]
pub struct Entite {
    id:usize,
    modele_id:usize,
    registre:Registre<ChampEntite>,
    formules:Vec<Formule>,
    #[serde(default)]
    commentaire:String,
    
    // certaines formules peuvent faire reference à des champs ratachés aux modeles et non déployé localement, il faudra créer leur traduction vers le mode "calcul"
    #[serde(default)]
    pub pont_champ_modele_calculateur:Vec<(usize, usize)>,
}

impl Entite {
    pub fn creer(id:usize, modele_id:usize) -> Self {
        Entite{id, modele_id, registre:Registre::creer(), commentaire:String::new(), formules:Vec::new(), pont_champ_modele_calculateur:Vec::new()}
    }

    pub fn actualiser(&mut self, message:EntiteMessage, bibliotheque:&BibliothequeUnite, date_actuelle:Option<DDate>) {
        
        match message {
            EntiteMessage::ChangerModele { id_modele } => self.modele_id = id_modele,
            EntiteMessage::ChangerCommentaire { texte } => self.commentaire = texte,
            EntiteMessage::RegistreMessage(rmessage) => self.registre.actualiser(rmessage, bibliotheque, date_actuelle),
            EntiteMessage::ChangerFormule(id_f, nouvelle_formule) => {
                if let Some(f) = self.formules.get_mut(id_f) {
                    f.changer_formule(nouvelle_formule);
                }
            },
            EntiteMessage::AjouterFormule => {
                self.formules.push(Formule::creer());
            },
            EntiteMessage::SupprimerFormule(id_f) => {
                self.formules.remove(id_f);
            },
        }
    }

    pub fn acceder_attribut(&self, lmessage:LAttributSelection) -> Option<&ChampEntite> {
        self.registre.acceder_attribut(lmessage)
    }

    pub fn acceder_attribut_mut(&mut self, lmessage:LAttributSelection) -> Option<&mut ChampEntite> {
        self.registre.acceder_attribut_mut(lmessage)
    }

    pub fn id(&self) -> usize {
        self.id
    }

    pub fn modele_id(&self) -> usize {
        self.modele_id
    }

    pub fn ordre_attributs(&self) -> &Vec<usize> {
        self.registre.ordre_attributs()
    }

    pub fn commentaire(&self) -> String {
        self.commentaire.clone()
    }
    
    pub(crate) fn formules(&self) -> &Vec<Formule> {
        &self.formules
    }
    
    pub(crate) fn initialiser_reference_calculateur(&mut self)  {
        self.registre.initialiser_reference_calculateur();
    }
    
    pub(crate) fn force_changer_id(&mut self, id: usize)  {
        self.id = id;
    }
}
