use std::collections::BTreeMap;

use iced::Task;
use serde::{Deserialize, Serialize};

use crate::calculateur::contexte::Contexte;
use crate::corpus::champ_entite::ChampEntite;
use crate::corpus::donnee::ddate::DDate;
use crate::corpus::donnee::ddonnee::DDonneeBrut;
use crate::corpus::donnee::ddonnee::DEditable;
use crate::corpus::donnee::dnombre::DNombre;
use crate::corpus::donnee::donneebrut::DonneeBrut;
use crate::corpus::donnee::parametre::Parametre;
use crate::corpus::donnee::typedonnee::TypeDonnee;
use crate::corpus::donnee::unite::BibliothequeUnite;
use crate::corpus::formule::Formule;
use crate::corpus::modele::*;
use crate::corpus::donnee::*;
use crate::corpus::source::Source;
use crate::message::message::*;
use super::selection::*;
use super::entite::Entite;
use super::carte::Carte;
use super::registre::Registrable;
use super::relation::Relation;

#[derive(Clone, Serialize, Deserialize, PartialEq, Debug)]
pub enum Identifiant {
    Entite(usize),
    Lien(usize, usize),
    EntiteDeLien(usize, usize, usize),
    Modele(usize),
    Carte(usize),
    Attribut(Box<Identifiant>, usize),
    NA,
    Source(usize),
}

// utile pour les combos box & co : forme legere des infos minimales
#[derive(Clone, Debug)]
pub struct IdNom {
    pub id:usize,
    pub nom:String,
}

impl std::fmt::Display for IdNom {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.nom)
    }
}

pub trait Nomable {
    fn nomable(&self) -> IdNom;
}

pub trait ONomable {
    fn nomable(&self) -> Option<IdNom>;
}

// promouvoir ce genre de mécanisme pour mieux gérer les options
impl<A:Nomable> ONomable for Option<A> {
    fn nomable(&self) -> Option<IdNom> {
        match self {
            Some(a) => Some(a.nomable()),
            None => None,
        }
    }
}

/// contient toutes les données renseignées par l'utilisateur. Ne se modifie qu'à travers des messages.
#[derive(Clone, Serialize, Deserialize)]
pub struct Corpus {
    modeles:BTreeMap<usize,Modele>,
    #[serde(alias = "entites")]
    briques:BTreeMap<usize, Entite>,
    id_maitre:usize,
    modele_base_entite:Option<usize>,
    modele_base_lien:Option<usize>,
    #[serde(default)]
    pub selection:Selection,
    #[serde(default)]
    cartes:BTreeMap<usize, Carte>,
    #[serde(default)]
    pub date_actuelle:Parametre<DDate>,
    #[serde(default)]
    pub date_debut:Parametre<DDate>,
    #[serde(default)]
    pub date_fin:Parametre<DDate>,
    relation_carte:Relation<(f32,f32)>,
    relations_entre_entites:Relation<BTreeMap<usize, Entite>>,
    #[serde(default)]
    pub bibliotheque_unite : BibliothequeUnite,
    #[serde(default)]
    // en seconde
    pub pas_de_temps :Parametre<DNombre>,
    //#[serde(default)]
    //pub compte_maillage :usize,
    #[serde(default)]
    pub sources:BTreeMap<usize, Source>
}


impl Corpus {
    pub fn creer() -> Self {
        let biblio = BibliothequeUnite::generer_base();

        Corpus { 
            selection:Selection::creer(), 
            briques:BTreeMap::new(), 
            id_maitre:0, 
            modeles:BTreeMap::new(), 
            modele_base_entite:None, 
            modele_base_lien:None, 
            cartes:BTreeMap::new(),
            date_actuelle:Parametre::creer(DDate::aujourdhui().en_texte(), DDate::aujourdhui()),
            date_debut:Parametre::creer(DDate::hier().en_texte(), DDate::hier()),
            date_fin:Parametre::creer(DDate::demain().en_texte(), DDate::demain()),
            relation_carte:Relation::creer(),
            relations_entre_entites:Relation::creer(),
            bibliotheque_unite:biblio.clone(),
            // exprimé en seconde
            pas_de_temps: Parametre::creer(String::from("10"),DNombre::creer(10.0)),
            //compte_maillage:0,
            sources:BTreeMap::new(),
        }
    }

    pub fn actualiser(&mut self, message:CorpusMessage) -> iced::Task<Message>{
        match message {
            CorpusMessage::ModeleMessage(id, modele_message) => {
                if let Some(m) = self.modeles.get_mut(&id) {
                    m.actualiser(modele_message.clone(), &self.bibliotheque_unite, self.date_actuelle.contenu().clone());
                    match modele_message {
                        ModeleMessage::ChangerType(type_modele) => {
                            if self.modele_base_entite == None && type_modele == TypeModele::Entite {
                                self.modele_base_entite = Some(id);
                            }
                            if self.modele_base_lien == None && type_modele == TypeModele::Lien {
                                self.modele_base_lien = Some(id);
                            }
                        }
                        _ => {}
                    }
                }
            },
            CorpusMessage::EntiteMessage(id, entite_message) => {
                if let Some(e) = self.briques.get_mut(&id) {
                    e.actualiser(entite_message.clone(), &self.bibliotheque_unite, self.date_actuelle.contenu().clone());
                    /*match entite_message {
                        EntiteMessage::RegistreMessage(RegistreMessage::AttributMessage(_, AttributMessage::ChangerType(TypeDonnee::Probabilité(_)))) => {
                            self.compte_maillage+=1;
                        },
                        _ => {}
                    }*/
                }
            },
            CorpusMessage::CarteMessage(id, carte_message) => {
                if let Some(c) = self.cartes.get_mut(&id) {
                    c.actualiser(carte_message);
                }
            }
            CorpusMessage::SourceMessage(id, source_message) => {
                if let Some(c) = self.sources.get_mut(&id) {
                    return c.actualiser(source_message, &self.briques, &self.selection, &self.bibliotheque_unite, self.date_actuelle.contenu().clone());
                }
            }
            CorpusMessage::CreerBriqueEtAjouterACarte{x,y, id_carte} => {
                // TODO : a modifier une fois que l'on a créé la notion de carte
                if let Some(mbe) = self.modele_base_entite {
                    let id = self.ajouter_entite(mbe);

                    self.relation_carte.connecter(id, id_carte, (x, y));
                    self.selection.selectionner(Identifiant::Entite(id));
                    
                    //else{panic!("corpus/message/creerbrique");}
                }
            },
            CorpusMessage::CreerBrique => {
                if let Some(mbe) = self.modele_base_entite{
                    self.ajouter_entite(mbe);
                }
            },
            CorpusMessage::ImporterBrique(entite) => {
                
                let id = self.importer_entite(entite);
                self.selection.ajouter_selection(Identifiant::Entite(id));
            },
            CorpusMessage::CreerCarte => {
                self.ajouter_carte();
            },
            CorpusMessage::SupprimerSelection => {
                for s in self.selection.selection().clone() {
                    self.supprimer(s);
                }
                self.selection.tout_deselectionner();
            },
            CorpusMessage::CreerLienEntreBriquesSelectionnees => {
                if self.selection.len() == 2 {
                    if let Some(modele_base) = self.modele_base_lien {
                        if let Some(Identifiant::Entite(id_a)) = self.selection.premier() {
                            if let Some(Identifiant::Entite(id_b)) = self.selection.acceder_index(1) {
                                if self.briques.contains_key(id_a) && self.briques.contains_key(id_b){
                                    self.ajouter_lien(*id_a, *id_b, modele_base.clone());
                                }
                            }
                        }
                    }
                }
            },
            CorpusMessage::RelierBriqueEtDerniereBrique { id_brique_source, id_lien } => {
                if let Some(derniere_brique) = self.entite(self.id_maitre) {
                    self.ajouter_lien(id_brique_source, self.id_maitre, id_lien);
                }
            }
            CorpusMessage::CreerModele => {
                let modele = Modele::creer_base();
                self.ajouter_modele(modele);
            },
            /*CorpusMessage::ImporterModele(modele) => {
                self.ajouter_modele(modele);
            },*/
            CorpusMessage::CreerSource => {
                self.ajouter_source();
            },
            CorpusMessage::Selectionner(id) => {self.selection.selectionner(id)},
            CorpusMessage::Deselectionner(id) => {self.selection.deselectionner(id)},
            //CorpusMessage::SelectionnerLien(id_a, id_b) => {self.selection.selectionner_lien(id_a, id_b)},
            CorpusMessage::AjouterSelectionOuDeselectionner(id) => {
                if self.selection.contient(&id) {
                    self.selection.deselectionner(id);
                }
                else {
                    self.selection.ajouter_selection(id);
                }
            },
            CorpusMessage::AjouterSelection(id) => {self.selection.ajouter_selection(id);}
            CorpusMessage::ToutDeselectionner => {self.selection.tout_deselectionner()},
            CorpusMessage::ToutSelectionner => {
                for (id, _) in &self.briques {
                    self.selection.ajouter_selection(Identifiant::Entite(*id));
                } 
                for (id_a, id_b) in &self.relations_entre_entites.connexions() {
                    self.selection.ajouter_selection(Identifiant::Lien(*id_a, *id_b));
                } 
            },
            CorpusMessage::DeplacerDansCarte { id_entite,id_carte,  x, y } => {
                self.relation_carte.modifier_attribut(id_entite, id_carte, (x,y));
            },
            CorpusMessage::ChangerDateActuelle(s) =>{ self.date_actuelle = Parametre::creer_option(s.clone(), DDate::depuis_texte(&s)); },
            CorpusMessage::ChangerDateDebut(s) =>{ self.date_debut = Parametre::creer_option(s.clone(), DDate::depuis_texte(&s));},
            CorpusMessage::ChangerDateFin(s) =>{ self.date_fin = Parametre::creer_option(s.clone(), DDate::depuis_texte(&s));},
            CorpusMessage::LienMessage((id_a, id_b), id_e, entite_message) => {
                if let Some(btm) = self.relations_entre_entites.attribut_mut(id_a, id_b)
                && let Some(e) = btm.get_mut(&id_e) {
                    e.actualiser(entite_message, &self.bibliotheque_unite, self.date_actuelle.contenu().clone());
                }
            },
            CorpusMessage::ChangerValeurPas(s) => {
                self.pas_de_temps = Parametre::creer_option(s.clone(), DNombre::depuis_texte(&s));
            },
            CorpusMessage::ChangerUnitePas(s) => {
                todo!()
                //self.pas_de_temps.changer_texte_unite(&s, &self.bibliotheque_unite);
            },
            CorpusMessage::AjouterSelectionACarte { id_carte } => {
                for id in self.selection.selection() {
                    match id {
                        Identifiant::Entite(id_e) => {
                            let (mut x,mut y) = (0.0,0.0);
                            /*let mut max_x = 0.0;

                            // un petit code rapide pour eviter que les objets tombent les uns sur les autres
                            let mut retry = true;
                            while retry {
                                retry = false;
                                for (id_a, id_b) in self.relation_carte.connexions() {
                                    // on recupere la positio,n d'une carte, on regarde si ça empiete sur l'emplacement visé
                                    if let Some((lx,ly)) = self.relation_carte.attribut(id_a, id_b) {
                                        if *lx >= x -150.0 && *lx <= x+150.0
                                        && *ly >= y -150.0 && *ly <= y+150.0 {
                                            retry = true;
                                            break;
                                        }
                                    }
                                }

                                if retry {
                                    x -= 300.0;
                                    y += 300.0;
                                    if x< 0.0 {
                                        max_x +=300.0;
                                        x = max_x;
                                        y = 0.0;
                                    }
                                }
                            }*/
                            self.relation_carte.connecter(*id_e, id_carte, (x, y));
                        },
                        _ => {}
                    }
                }
            },
            CorpusMessage::EnleverSelectionDeLaCarte { id_carte } => {
                for id in self.selection.selection() {
                    match id {
                        Identifiant::Entite(id_e) => {
                            self.relation_carte.supprimer_connexion(*id_e, id_carte);
                        },
                        _=>{}
                    }
                }
            },
            
        }

        Task::none()
    }

    pub fn selection(&self) -> &Selection {
        &self.selection
    }

    fn ajouter_entite(&mut self, modele_id:usize) -> usize {
        self.id_maitre+=1;
        self.briques.insert(self.id_maitre, Entite::creer(self.id_maitre, modele_id));
        self.id_maitre
    }

    fn importer_entite(&mut self, mut entite:Entite) -> usize {
        self.id_maitre+=1;
        entite.force_changer_id(self.id_maitre);
        self.briques.insert(self.id_maitre, entite);
        self.id_maitre
    }

    fn ajouter_lien(&mut self, id_a:usize, id_b:usize, modele_id:usize) -> usize {
        self.id_maitre+=1;
        //self.liens.insert(self.id_maitre, Lien::creer(self.id_maitre, id_a, id_b, modele_id));
        if let Some(ree) = self.relations_entre_entites.attribut_mut(id_a, id_b) {
            ree.insert(self.id_maitre,Entite::creer(self.id_maitre, modele_id));
        }
        else {
            let mut btm = BTreeMap::new();
            btm.insert(self.id_maitre, Entite::creer(self.id_maitre, modele_id));
            self.relations_entre_entites.connecter(id_a, id_b, btm);
        }

        self.id_maitre
    }

    fn ajouter_carte(&mut self) -> usize {
        self.id_maitre+=1;
        self.cartes.insert(self.id_maitre, Carte::creer(self.id_maitre));
        self.id_maitre
    }

    fn ajouter_source(&mut self) -> usize {
        self.id_maitre+=1;
        self.sources.insert(self.id_maitre, Source::creer(self.id_maitre));
        self.id_maitre
    }


    fn supprimer(&mut self, id:Identifiant) {
        match id {
            Identifiant::Entite(id) => {
                // si c'est une entite, on supprime tous les liens s'y référents
                self.relations_entre_entites.supprimer_connexion_avec(id);
                self.relation_carte.supprimer_connexion_avec(id);
                self.briques.remove(&id);
            },
            Identifiant::Lien(id_a, id_b) => {
                self.relations_entre_entites.supprimer_connexion(id_a, id_b);
            },
            Identifiant::Modele(id) => {
                self.modeles.remove(&id);
            },
            Identifiant::Carte(_id) => {/*TODO!*/},
            Identifiant::NA => {/*TODO!*/},
            Identifiant::Attribut(_identifiant, _) => {/*TODO!*/},
            Identifiant::EntiteDeLien(_, _, _) => {/*TODO!*/},
            Identifiant::Source(id) => {
                self.sources.remove(&id);
            }
        }
    }

    pub fn entites(& self) -> &BTreeMap<usize, Entite> {
        &self.briques
    }

    pub fn entite(& self, id:usize) -> Option<&Entite> {
        self.briques.get(&id)
    }

    pub fn entite_mut(&mut self, id:usize) -> Option<&mut Entite> {
        self.briques.get_mut(&id)
    }

    pub fn liens(&self) -> Vec<(usize, usize)> {
        self.relations_entre_entites.connexions()
    }

    pub fn lien(&self, id_a:usize, id_b:usize) -> Option<& BTreeMap<usize, Entite>> {
        self.relations_entre_entites.attribut(id_a, id_b)
    }

    pub fn position_dans_carte(&self, id_e:usize, id_carte:usize) -> Option<&(f32, f32)> {
        self.relation_carte.attribut(id_e, id_carte)
    }

    pub fn cartes(& self) -> &BTreeMap<usize, Carte> {
        &self.cartes
    }

    pub fn sources(& self) -> &BTreeMap<usize, Source> {
        &self.sources
    }

    pub fn relation_carte(&self) -> &Relation<(f32,f32)> {
        &self.relation_carte
    }

    pub fn relations_entre_entites(&self) -> &Relation<BTreeMap<usize, Entite>> {
        &self.relations_entre_entites
    }

    pub fn relations_entre_entites_mut(&mut self) -> &mut Relation<BTreeMap<usize, Entite>> {
        &mut self.relations_entre_entites
    }

    pub fn modeles(&self) -> &BTreeMap<usize, Modele> {
        &self.modeles
    }

    pub fn modele(&self, id_modele:usize) -> Option<&Modele> {
        self.modeles.get(&id_modele)
    }

    fn ajouter_modele(&mut self, mut modele:Modele) {
        // /!\ on modifie l'id
        self.id_maitre+=1;
        modele.modifier_id(self.id_maitre);

        if self.modele_base_entite == None && modele.type_modele() == TypeModele::Entite {
            self.modele_base_entite = Some(modele.id());
        }
        if self.modele_base_lien == None && modele.type_modele() == TypeModele::Lien {
            self.modele_base_lien = Some(modele.id());
        }

        self.modeles.insert(modele.id(), modele);
    }

    pub fn champ_principal_entite(&self, e:&Entite) -> String {
        let mut texte_principal = "".to_string();

        if let Some(m) = self.modele(e.modele_id()) {
            if let Some(champ_principal) = &m.nom_champ_principal() {
                //texte_principal = e.acceder_attribut_texte_ou(e.id_attribut(champ_principal),"".to_string());
                texte_principal = e.acceder_attribut(LAttributSelection::ParClef(champ_principal.clone()))
                .unwrap_or(&ChampEntite::creer(0, String::new())).valeur().synthese(&self.bibliotheque_unite, self.date_actuelle.contenu().clone());
                /*if texte_principal.len() > 50 {
                    texte_principal = texte_principal[..47].to_string()+&"...";
                }*/
            }
        }

        texte_principal
    }

    pub fn champ_secondaire_entite(&self, e:&Entite) -> String {
        let mut texte_secondaire = "".to_string();

        if let Some(m) = self.modele(e.modele_id()) {
            if let Some(champ_secondaire) = &m.nom_champ_secondaire() {
                //texte_principal = e.acceder_attribut_texte_ou(e.id_attribut(champ_principal),"".to_string());
                texte_secondaire = e.acceder_attribut(LAttributSelection::ParClef(champ_secondaire.clone()))
                .unwrap_or(&ChampEntite::creer(0, String::new())).valeur().synthese(&self.bibliotheque_unite, self.date_actuelle.contenu().clone());
                /*if texte_secondaire.len() > 50 {
                    texte_secondaire = texte_secondaire[..47].to_string()+&"...";
                }*/
            }
        }

        texte_secondaire
    }

    pub fn entite_en_texte(&self, e:&Entite) -> String {
        let cp = self.champ_principal_entite(e);
        let cs = self.champ_secondaire_entite(e);

        let mut r = cp.clone();

        if cp.len() > 0 && cs.len()>0 {
            r+=" ";
        }

        r+= &cs;
        r
    }

    pub fn debut_entite(&self, e:&Entite) -> Option<DDate> {
        if let Some(m) = self.modele(e.modele_id()) {

            if let Some(champ) = &m.nom_debut() {
                if let Some(d) = e.acceder_attribut(LAttributSelection::ParClef(champ.clone())){
                    match d.valeur().contenu() {
                        Some(DonneeBrut::Date(date)) => {return Some(date.clone());},
                        _ => {}
                    }
                }
            }
        }
        None
    }

    pub fn fin_entite(&self, e:&Entite) -> Option<DDate> {
        if let Some(m) = self.modele(e.modele_id()) {
            if let Some(champ) = &m.nom_fin() {
                if let Some(d) = e.acceder_attribut(LAttributSelection::ParClef(champ.clone())){
                    match d.valeur().contenu() {
                        Some(DonneeBrut::Date(date)) => {return Some(date.clone());},
                        _ => {}
                    }
                }
            }
        }
        None
    }
    
    pub fn vivant_a_linstant(&self, e: &Entite, date_actuelle_o: &Option<DDate>) -> bool {
        if let Some(date_debut) = self.debut_entite(e)
        && let Some(date_fin) = self.fin_entite(e) 
        && let Some(date_actuelle) = date_actuelle_o
        && (date_debut.est_apres(date_actuelle) || date_fin.est_avant(date_actuelle)) {
            false
        }
        else {
            true
        }
    }
    
    pub(crate) fn formules(&self) -> Vec<(Formule, Contexte)> {
        let mut r = Vec::new();

        for (id_e,e) in &self.briques {
            for f in e.formules() {
                r.push((f.clone(), Contexte::Entite(*id_e)));
            }
            if let Some(m) = self.modele(e.modele_id()) {
                for f in m.formules() {
                    r.push((f.clone(), Contexte::Entite(*id_e)));
                }
            }
        }

        for (id_a, id_b) in self.relations_entre_entites.connexions() {
            if let Some(entites) = self.relations_entre_entites.attribut(id_a, id_b) {
                for (id_e, e) in entites {
                    for f in e.formules() {
                        r.push((f.clone(), Contexte::EntiteLien(id_a, id_b, *id_e)));
                    }
                }
            }
        }
        r
    }
    
    pub(crate) fn initialiser_reference_calculateur(&mut self) {
        for (_id_e,e) in &mut self.briques {
            e.initialiser_reference_calculateur();
        }

        for (id_a, id_b) in self.relations_entre_entites.connexions() {
            if let Some(entites) = self.relations_entre_entites.attribut_mut(id_a, id_b) {
                for (_id_e, e) in entites {
                    e.initialiser_reference_calculateur();
                }
            }
        }
    }
    
    pub(crate) fn pas(&self) -> Option<i64> {
        Some(self.pas_de_temps.contenu().clone()?.valeur() as i64)
    }
}