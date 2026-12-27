
use crate::calculateur::calculateur::Calculateur;
use crate::corpus::corpus::{Identifiant, IdNom};

use crate::corpus::donnee::dcourbe::Interpolation;
use crate::corpus::donnee::ddate::DDate;
use crate::corpus::donnee::typedonnee::TypeDonnee;
use crate::corpus::donnee::unite::BibliothequeUnite;
use crate::corpus::entite::Entite;
//use crate::donnee::selection::Selection;
use crate::corpus::modele::{Modele, TypeModele};
use crate::corpus::source::ModeAPI;
use crate::interface::vue_locale::VueType;

use iced::keyboard::Key;
use iced::widget::pane_grid;

pub trait Actualisable<M> {
    fn actualiser(&mut self, message:M, bibliotheque:&BibliothequeUnite, date_actuelle:Option<DDate>);
}
// literralement tous les messages qui se communiquent entre objets
// c'est une logique de boite aux lettres un message peut indiquer un "pool intermediaire" puis un sous message
// on rajoute quelques fonctions "utiles" pour simplifier la redaction sur des combinaisons classiques

// on definit les attributs d'écritures (Message) et ceux de selection/lecture LMessage
/*pub fn mess_cm(id:usize, m:ModeleMessage) -> Message {
    Message::CorpusMessage(CorpusMessage::ModeleMessage(id,m))
}

pub fn mess_ce(id:usize, m:EntiteMessage) -> Message {
    Message::CorpusMessage(CorpusMessage::EntiteMessage(id,m))
}

pub fn mess_cle(id_a:usize, id_b:usize, id_e:usize, m:EntiteMessage) -> Message {
    Message::CorpusMessage(CorpusMessage::LienMessage((id_a, id_b), id_e,m))
}

pub fn mess_cc(id:usize, m:CarteMessage) -> Message {
    Message::CorpusMessage(CorpusMessage::CarteMessage(id,m))
}

/*pub fn mess_cle(id:usize,m:EntiteMessage) -> Message {
    Message::CorpusMessage(CorpusMessage::LienMessage(id,LienMessage::SousEntiteMessage(m)))
}*/
/*pub fn mess_cea(id_entite:usize, id_attribut:usize, m:AttributMessage) -> Message {
    Message::CorpusMessage(CorpusMessage::EntiteMessage(id_entite,EntiteMessage::RegistreMessage(RegistreMessage::AttributMessage(id_attribut, m))))
}*/

pub fn mess_ea(id_attribut:usize, m:AttributMessage) -> EntiteMessage {
    EntiteMessage::RegistreMessage(RegistreMessage::AttributMessage(id_attribut, m))
}

pub fn mess_er(m:RegistreMessage) -> EntiteMessage{
    EntiteMessage::RegistreMessage(m)
}

/*pub fn mess_era(id_attribut:usize, m:AttributMessage) -> EntiteMessage{
    EntiteMessage::RegistreMessage(RegistreMessage::AttributMessage(id_attribut, m))
}*/

pub fn mess_cer(id:usize,m:RegistreMessage) -> Message{
    Message::CorpusMessage(CorpusMessage::EntiteMessage(id,EntiteMessage::RegistreMessage(m)))
}

pub fn mess_cera(id_entite:usize,id_attribut:usize, m:AttributMessage) -> Message{
    Message::CorpusMessage(CorpusMessage::EntiteMessage(id_entite,EntiteMessage::RegistreMessage(RegistreMessage::AttributMessage(id_attribut, m))))
}*/



#[derive(Clone, Debug)]
pub enum Message {
    SansAction,
    Erreur(String),
    Todo,
    MessagesMultiples(Vec<Message>),
    CorpusMessage(CorpusMessage),
    //SelectionMessage(SelectionMessage),
    UIMessage(UIMessage),
    VLMessage(pane_grid::Pane, VLMessage),
    IOMessage(IOMessage),
    ClavierMessage(ClavierMessage),
    ChangerCalc(Calculateur),
    ChangerMessagePiedDePage(Option<String>),
}

#[derive(Clone, Debug)]
pub enum ClavierMessage {
    Presse(Key),
    Relache(Key),
}

impl ClavierMessage {
    pub fn en_message(&self) -> Message {
        Message::ClavierMessage(self.clone())
    }
}
// on modifie la selection
/*#[derive(Clone, Debug)]
pub enum SelectionMessage {
    Selectionner(usize),
    AjouterSelection(usize),
    Deselectionner,
}
*/
// les messages d'import exporet (ouverture, sauvegarde, etc...)
#[derive(Clone, Debug)]
pub enum IOMessage {
    Enregistrer,
    Ouvrir,
}

impl IOMessage {
    pub fn en_message(&self) -> Message {
        Message::IOMessage(self.clone())
    }
}

#[derive(Clone, Debug)]
pub enum VLMessage {
    OutlinerMessage(OutlinerMessage),
    VueElementMessage(VueElementMessage),
    CarteRelationMessage(CarteRelationMessage),
}

impl VLMessage {
    pub fn en_message(&self, pg : pane_grid::Pane) -> Message {
        Message::VLMessage(pg, self.clone())
    }
}
// on modifie la vue outliner
#[derive(Clone, Debug)]
pub enum OutlinerMessage {
    ModifierRecherche(String),
}

impl OutlinerMessage {
    pub fn en_message(&self, pg : pane_grid::Pane) -> Message {
        VLMessage::OutlinerMessage(self.clone()).en_message(pg)
    }
}

// on modifie la vue detaillee
#[derive(Clone, Debug)]
pub enum VueElementMessage {
    AfficherSourceAttribut(Identifiant),
}

impl VueElementMessage {
    pub fn en_message(&self, pg : pane_grid::Pane) -> Message {
        VLMessage::VueElementMessage(self.clone()).en_message(pg)
    }
}

#[derive(Clone, Debug)]
pub enum CarteRelationMessage {
    ChoisirCarte(IdNom),
    ModeFantome(bool),
}

impl CarteRelationMessage {
    pub fn en_message(&self, pg : pane_grid::Pane) -> Message {
        VLMessage::CarteRelationMessage(self.clone()).en_message(pg)
    }
}
// on joue sur l'interface globale
#[derive(Clone, Debug)]
pub enum UIMessage {
    RedimensionnerPanneau(pane_grid::ResizeEvent),
    SeparerPanneauVertical(pane_grid::Pane),
    SeparerPanneauHorizontal(pane_grid::Pane),
    FermerPanneau(pane_grid::Pane),
    ChangerVue(pane_grid::Pane, VueType),
    FocusChamp(String),
    FocusSuivant,
}

impl UIMessage {
    pub fn en_message(&self) -> Message {
        Message::UIMessage(self.clone())
    }
}

//on joue sur le corpus
#[derive(Clone, Debug)]
pub enum CorpusMessage {
    ModeleMessage(usize, ModeleMessage),
    EntiteMessage(usize, EntiteMessage),
    // id_a, id_b, id de l'entite "interne"
    LienMessage((usize, usize), usize, EntiteMessage),
    CarteMessage(usize, CarteMessage),
    SourceMessage(usize, SourceMessage),
    CreerBriqueEtAjouterACarte{id_carte:usize, x:f32, y:f32},
    AjouterSelectionACarte{id_carte:usize},
    EnleverSelectionDeLaCarte{id_carte:usize},
    CreerBrique,
    ImporterBrique(Entite),
    SupprimerSelection,
    CreerLienEntreBriquesSelectionnees,
    CreerModele,
    //ImporterModele(Modele),
    CreerCarte,
    CreerSource,

    Selectionner(Identifiant),
    Deselectionner(Identifiant),
    //SelectionnerLien(usize, usize),
    AjouterSelectionOuDeselectionner(Identifiant),
    AjouterSelection(Identifiant),
    ToutDeselectionner,
    ToutSelectionner,
    DeplacerDansCarte{id_entite:usize, id_carte:usize, x:f32, y:f32},

    ChangerDateActuelle(String),
    ChangerDateDebut(String),
    ChangerDateFin(String),

    ChangerValeurPas(String),
    ChangerUnitePas(String),

    RelierBriqueEtDerniereBrique{id_brique_source:usize, id_lien:usize},
}

impl CorpusMessage {
    pub fn en_message(&self) -> Message {
        Message::CorpusMessage(self.clone())
    }
}

// on joue sur un modele
#[derive(Clone, Debug)]
pub enum ModeleMessage {
    ChangerNom{nouveau_nom:String},
    ChangerChampPrincipal{nom_clef:String},
    ChangerChampSecondaire{nom_clef:String},
    ChangerChampDebut{nom_clef:String},
    ChangerChampFin{nom_clef:String},
    ChangerCouleur{canal:usize,valeur:f32},
    ChangerType(TypeModele),

    RegistreMessage(RegistreMessage),
    ChangerFormule(usize, String),
    AjouterFormule,
    SupprimerFormule(usize),
}

impl ModeleMessage {
    pub fn en_message(&self, id:usize) -> Message {
        CorpusMessage::ModeleMessage(id, self.clone()).en_message()
    }
}

// on joue sur une entite
#[derive(Clone, Debug)]
pub enum EntiteMessage {
    ChangerModele{id_modele:usize},
    ChangerCommentaire{texte:String},
    RegistreMessage(RegistreMessage),
    ChangerFormule(usize, String),
    AjouterFormule,
    SupprimerFormule(usize),
}

impl EntiteMessage {
    pub fn en_message_depuis_brique(&self, id:usize) -> Message {
        CorpusMessage::EntiteMessage(id, self.clone()).en_message()
    }

    pub fn en_message_depuis_lien(&self, id_a:usize, id_b:usize, id_e:usize) -> Message {
        CorpusMessage::LienMessage((id_a, id_b), id_e, self.clone()).en_message()
    }
}


#[derive(Clone, Debug)]
pub enum CarteMessage {
    Renommer(String),
}

impl CarteMessage {
    pub fn en_message(&self, id:usize) -> Message {
        CorpusMessage::CarteMessage(id, self.clone()).en_message()
    }
}

#[derive(Clone, Debug)]
pub enum SourceMessage {
    Renommer(String),
    ChangerAdresseAPI(String),
    AppelerAPI,
    // le texte et l'ID de l'entité ayant généré l'entrée
    RetourAPI(String, Option<usize>),
    ChangerCheminBoucle(String),
    MessageParametreSortie(RegistreMessage),
    ChangerModeleEntree(usize),
    ChangerModeleSortie(usize),
    UtiliserModeleEntree(bool),
    MessageParametreEntree(RegistreMessage),
    MessageParametreHeader(RegistreMessage),
    RelierEntreeSortie(bool),
    ChangerModeleLienEntreeSortie(usize),
    ChangerModeAPI(ModeAPI),
    ChangerCorpsRequete(String),
}

impl SourceMessage {
    pub fn en_message(&self, id:usize) -> Message {
        CorpusMessage::SourceMessage(id, self.clone()).en_message()
    }
}


#[derive(Clone, Debug)]
pub enum RegistreMessage {
    //AjouterAttributVierge,
    //AjouterAttribut{clef:String, valeur:Donnee,visible:bool},
    AjouterAttribut(String),
    SupprimerAttribut{id_attribut:usize},
    AttributMessage(usize, AttributMessage),
}

impl RegistreMessage {
    pub fn en_entite_message(&self) -> EntiteMessage {
        EntiteMessage::RegistreMessage(self.clone())
    }

    pub fn en_message_depuis_modele(&self, id:usize) -> Message {
        ModeleMessage::RegistreMessage(self.clone()).en_message(id)
    }

    pub fn en_message_depuis_brique(&self, id:usize) -> Message {
        EntiteMessage::RegistreMessage(self.clone()).en_message_depuis_brique(id)
    }

    pub fn en_message_depuis_lien(&self, id_a:usize, id_b:usize,id_e:usize) -> Message {
        EntiteMessage::RegistreMessage(self.clone()).en_message_depuis_lien(id_a, id_b, id_e)    
    }
}

#[derive(Clone, Debug)]
pub enum AttributMessage {
    ChangerClef(String),
    ChangerTexte(String),
    ChangerType(TypeDonnee),
    ChangerUnite(String),
    ChangerDateEnregistrement(usize, String),
    ChangerValeurEnregistrement(usize, String),
    ChangerInterpolationEnregistrement(usize, Interpolation),
    AjouterEnregistrement,
    //ChangerSource(String),
}

impl AttributMessage {
    pub fn en_entite_message(&self, id_attr:usize) -> EntiteMessage {
        RegistreMessage::AttributMessage(id_attr, self.clone()).en_entite_message()
    }

    pub fn en_message_depuis_brique(&self, id_attr:usize, id_e:usize) -> Message {
        RegistreMessage::AttributMessage(id_attr, self.clone()).en_message_depuis_brique(id_e)
    }

    pub fn en_message_depuis_modele(&self, id_attr:usize, id_e:usize) -> Message {
        RegistreMessage::AttributMessage(id_attr, self.clone()).en_message_depuis_modele(id_e)
    }

    pub fn en_message_depuis_lien(&self, id_attr:usize, id_a:usize, id_b:usize,id_e:usize) -> Message {
        RegistreMessage::AttributMessage(id_attr, self.clone()).en_message_depuis_lien(id_a, id_b, id_e)
    }
}

// on joue sur un lien
#[derive(Clone, Debug)]
/*pub enum LienMessage {
    SousEntiteMessage(EntiteMessage)
}


impl LienMessage {
    pub fn en_message(&self, id_a:usize, id_b:usize, id_e:usize) -> Message {
        CorpusMessage::LienMessage((id_a, id_b), id_e, self.clone()).en_message()
    }
}*/

// attribut de lecture
pub enum LAttributSelection {
    ParID(usize),
    ParClef(String),
}