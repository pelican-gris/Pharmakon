#![allow(warnings)]

use iced::widget::{Container, pane_grid::Pane};
use serde::{Deserialize, Serialize};

use crate::application::supervisor::Manager;
use crate::interface::vue_carte_relations::*;
use crate::interface::outliner::*;
use crate::interface::vue_element::*;
use crate::interface::vue_chrono::*;
use crate::interface::vue_grapheur::MoteurVueGraphe;
//use crate::interface::vue_proba::MoteurVueProba;
use crate::message::message::*;

// voir si on peut pas mieux refactorer à coup de box and co.
// identifiant des vues
#[derive(Clone, Serialize, Deserialize, Debug)]
pub enum VueType {
    CarteRelation,
    DetailElement,
    Outliner,
    Chrono,
    Grapheur,
    //Proba,
}

impl VueType {
    pub fn defaut() -> Self {
        VueType::CarteRelation
    }

    pub fn tous() -> Vec<VueType> {
        vec![VueType::CarteRelation, VueType::DetailElement, VueType::Outliner, VueType::Chrono, VueType::Grapheur/*, VueType::Proba*/]
    }
}

// ce qui peut etre reellement enregistré comme info
/// un EVDS encapsule un Etat Durable c'est à dire l'Etat d'un widget qui a voction à être enregistré
#[derive(Clone, Serialize, Deserialize)]
pub enum EVDS {
    EtatDurableCarteRelation(EtatDurableCarteRelation),
    EtatDurableVide(EtatDurableVide),
}


impl std::fmt::Display for VueType {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            VueType::CarteRelation => f.write_str("Relations"),
            VueType::DetailElement => f.write_str("Detail"),
            VueType::Outliner => f.write_str("Objets"),
            VueType::Chrono => f.write_str("Chrono"),
            VueType::Grapheur => f.write_str("Grapheur"),
            //VueType::Proba => f.write_str("Probabilité"),
        }
    }
}

// les différentes vues possibles (on peut pas croiser tout avec tout)
pub enum Vue {
    CarteRelation(VueLocale<MoteurCarteRelation, EtatCarteRelation, EtatDurableCarteRelation>),
    Outliner(VueLocale<MoteurOutliner, EtatOutliner, EtatDurableVide>),
    DetailElement(VueLocale<MoteurVueElement, EtatVueElement, EtatDurableVide>),
    Chrono(VueLocale<MoteurVueChrono, EtatVide, EtatDurableVide>),
    Graphe(VueLocale<MoteurVueGraphe, EtatVide, EtatDurableVide>),
    //Proba(VueLocale<MoteurVueProba, EtatVide, EtatDurableVide>),
}

// Vue renvoie tout vers le tres discret VueLocaleTrait
impl Vue {
    fn vue_locale_mut<'de>(&mut self) -> Box<&mut dyn VueLocaleTrait> {
        match self {
            Vue::Outliner(vue_locale) => {Box::new(vue_locale)},
            Vue::CarteRelation(vue_locale) => {Box::new(vue_locale)},
            Vue::DetailElement(vue_locale) => {Box::new(vue_locale)},
            Vue::Chrono(vue_locale) => {Box::new(vue_locale)},
            Vue::Graphe(vue_locale) => {Box::new(vue_locale)},
            //Vue::Proba(vue_locale) => {Box::new(vue_locale)},
        }
    }
    fn vue_locale<'de>(&self) -> Box<&dyn VueLocaleTrait> {
        match self {
            Vue::Outliner(vue_locale) => {Box::new(vue_locale)},
            Vue::CarteRelation(vue_locale) => {Box::new(vue_locale)},
            Vue::DetailElement(vue_locale) => {Box::new(vue_locale)},
            Vue::Chrono(vue_locale) => {Box::new(vue_locale)},
            Vue::Graphe(vue_locale) => {Box::new(vue_locale)},
            //Vue::Proba(vue_locale) => {Box::new(vue_locale)},
        }
    }
    pub fn maj(&mut self, manager:&Manager) {
        self.vue_locale_mut().maj(manager);
    }

    pub fn actualiser(&mut self, message:VLMessage) {
        self.vue_locale_mut().actualiser(message);
    }

    pub fn afficher_corps<'a>(&'a self, pane:Pane, manager:&'a Manager) -> Container<'a, Message>{
        self.vue_locale().afficher_corps(pane, manager)
    }

    pub fn afficher_tete<'a>(&'a self, pane:Pane, manager:&'a Manager) -> Container<'a, Message>{
        self.vue_locale().afficher_tete(pane, manager)
    }
    
    pub fn creer(vt: VueType) -> Vue {
        match vt {
            VueType::Outliner => Vue::Outliner(VueLocale::creer()),
            VueType::CarteRelation => Vue::CarteRelation(VueLocale::creer()),
            VueType::DetailElement => Vue::DetailElement(VueLocale::creer()),
            VueType::Chrono => Vue::Chrono(VueLocale::creer()),
            VueType::Grapheur => Vue::Graphe(VueLocale::creer()),
            //VueType::Proba => Vue::Proba(VueLocale::creer()),
        }
    }

    pub fn creer_avec_etat_durable(vt: VueType, evds:EVDS) -> Vue {
        match vt {
            VueType::Outliner => Vue::Outliner(VueLocale::creer_avec_etat_durable(evds)),
            VueType::CarteRelation => Vue::CarteRelation(VueLocale::creer_avec_etat_durable(evds)),
            VueType::DetailElement => Vue::DetailElement(VueLocale::creer_avec_etat_durable(evds)),
            VueType::Chrono => Vue::Chrono(VueLocale::creer_avec_etat_durable(evds)),
            VueType::Grapheur => Vue::Graphe(VueLocale::creer_avec_etat_durable(evds)),
            //VueType::Proba => Vue::Proba(VueLocale::creer_avec_etat_durable(evds)),
        }
    }
    
    pub(crate) fn vue_type(&self) -> VueType {
        self.vue_locale().vue_type()
    }

    pub fn evds(&self) -> EVDS {
       self.vue_locale().evds()
    }
}



// les trois traits à implementer dans une vue
// Etat vue sont les éléments necessaires à la continuité de la vue
// Etat durable sera enregitré dans les sauvegardes, il doit etre serializable
// Moteur VL produit la vue sur la base du manager et des deux autres etat
// VueLocale et VueLocaleTrait sont là pour encapsuler le bordel
pub trait EtatVueLocale {
    fn creer() -> Self;
    fn maj(&mut self, manager:&Manager);
    fn actualiser(&mut self, message:VLMessage);
}

pub trait EtatDurableVueLocale<'de>:Serialize+Deserialize<'de> {
    fn creer() -> Self;
    fn maj(&mut self, manager:&Manager);
    fn actualiser(&mut self, message:VLMessage);
    fn evds(&self) -> EVDS;
    fn depuis_evds(evds:EVDS) -> Self;
}


// deux struct de base car beaucoup d'entites n'ont pas besoin d'etat/d'etat durable
#[derive(Serialize,Deserialize)]
pub struct EtatVide {}

impl EtatVueLocale for EtatVide {
    fn creer() -> Self {Self{}}
    fn maj(&mut self, manager:&Manager) {}
    fn actualiser(&mut self, message:VLMessage) {}
}
#[derive(Clone, Serialize,Deserialize)]
pub struct EtatDurableVide {}

impl<'de> EtatDurableVueLocale<'de> for EtatDurableVide {
    fn creer() -> Self {Self{}}
    fn maj(&mut self, manager:&Manager) {}
    fn actualiser(&mut self, message:VLMessage) {}
    fn evds(&self) -> EVDS {EVDS::EtatDurableVide(self.clone())}
    fn depuis_evds(evds:EVDS) -> Self {Self{}}
}
pub trait MoteurVL<'de,E:EtatVueLocale, ED:EtatDurableVueLocale<'de>> {
    fn afficher_tete<'a>(&self, pane:Pane, manager:&'a Manager, etat:&'a E, etat_durable:&'a ED) -> Container<'a, Message>;
    fn afficher_corps<'a>(&self, pane:Pane, manager:&'a Manager, etat:&'a E, etat_durable:&'a ED) -> Container<'a, Message>;
    fn creer() -> Self;
    fn vue_type(&self) -> VueType;
}


struct VueLocale<MVL: for<'de> MoteurVL<'de,E,ED>,E:EtatVueLocale, ED: for<'de> EtatDurableVueLocale<'de>> {
    etat:E,
    etat_durable:ED,
    moteur_vl:MVL,
}

impl<'a, MVL: for<'de> MoteurVL<'de,E,ED>,E:EtatVueLocale, ED: for<'de> EtatDurableVueLocale<'de>> VueLocale<MVL, E, ED> {
    pub fn creer() -> VueLocale<MVL, E, ED> {
        Self { etat: E::creer(), etat_durable: ED::creer(), moteur_vl: MVL::creer() }
    }
    
    fn creer_avec_etat_durable(evds: EVDS) -> VueLocale<MVL, E, ED> {
        Self { etat: E::creer(), etat_durable: ED::depuis_evds(evds), moteur_vl: MVL::creer() }
    }
}

// ici on met toutes les fonctions appelé à l'exterieur qui masquent le bordel sous-jacent (pa besoin de passer le type d'objet)
trait VueLocaleTrait {
    fn afficher_corps<'a>(&'a self, pane:Pane, manager:&'a Manager) -> Container<'a, Message>;
    fn afficher_tete<'a>(&'a self, pane:Pane, manager:&'a Manager) -> Container<'a, Message>;
    fn actualiser(&mut self, message:VLMessage);
    fn maj(&mut self, manager:&Manager);
    fn vue_type(&self) -> VueType;
    fn evds(&self) -> EVDS;
}

impl<MVL: for<'de> MoteurVL<'de,E,ED>,E:EtatVueLocale, ED: for<'de> EtatDurableVueLocale<'de>> VueLocaleTrait for VueLocale<MVL,E,ED> {
    fn afficher_corps<'a>(&'a self, pane:Pane, manager:&'a Manager) -> Container<'a, Message> {
        self.moteur_vl.afficher_corps(pane, manager, &self.etat, &self.etat_durable)
    }

    fn afficher_tete<'a>(&'a self, pane:Pane, manager:&'a Manager) -> Container<'a, Message> {
        self.moteur_vl.afficher_tete(pane, manager, &self.etat, &self.etat_durable)
    }

    fn maj(&mut self, manager:&Manager) {
        self.etat.maj(manager);
        self.etat_durable.maj(manager);
    }
    
    fn actualiser(&mut self, message:VLMessage) {
        self.etat.actualiser(message.clone());
        self.etat_durable.actualiser(message);
    }
    
    fn vue_type(&self) -> VueType {
        self.moteur_vl.vue_type()
    }
    
    fn evds(&self) -> EVDS {
        self.etat_durable.evds()
    }
}