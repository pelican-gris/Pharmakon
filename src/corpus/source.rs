use std::collections::BTreeMap;
use std::fmt::Display;
use std::hash::DefaultHasher;
use std::hash::Hash;
use std::hash::Hasher;

use iced::Task;
use iced::theme::Mode;
use serde::{Deserialize, Serialize, de::Error};
use surf::RequestBuilder;

use crate::corpus::corpus::Corpus;
use crate::corpus::corpus::Identifiant;
use crate::corpus::donnee::ddonnee::DEditable;
use crate::corpus::donnee::donneebrut::DonneeBrut;
use crate::corpus::selection::Selection;
use crate::message::message::CorpusMessage;
use crate::message::message::SourceMessage;
use crate::message::message::RegistreMessage;
use crate::message::message::Message;
use crate::message::message::LAttributSelection;
use crate::message::message::EntiteMessage;
use crate::message::message::AttributMessage;
use crate::corpus::registre::{Registrable, Registre};
use crate::corpus::entite::Entite;
use crate::corpus::donnee::unite::BibliothequeUnite;
use crate::corpus::donnee::ddate::DDate;

#[derive(Clone, Serialize, Deserialize, Default, Eq, PartialEq, Debug)]
pub enum ModeAPI {
    POST,
    #[default]
    GET,
}

impl ModeAPI {
    pub fn modes() -> Vec<Self> {
        vec![ModeAPI::GET, ModeAPI::POST]
    }
}

impl Display for ModeAPI {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            ModeAPI::POST => f.write_str("POST"),
            ModeAPI::GET => f.write_str("GET"),
        }
    }
}
#[derive(Clone, Serialize, Deserialize, Default)]
pub struct LigneHeader {
    id:usize,
    clef:String,
    texte:String,
}
impl LigneHeader {
    pub(crate) fn texte(&self) -> &String {
        &self.texte
    }
}

impl Registrable for LigneHeader {
    fn creer(id:usize, clef:String) -> Self {
    LigneHeader { id, clef, texte: String::new() }
    }

    fn clef(&self) -> &String {
        &self.clef
    }

    fn actualiser(&mut self, message:AttributMessage, bibliotheque:&BibliothequeUnite, date_actuelle:Option<DDate>) {
        match message {
            AttributMessage::ChangerTexte(txt) => self.texte = txt,
            AttributMessage::ChangerClef(clef) => self.clef = clef,
            _ => {}
        }
    }

    fn id(&self) -> usize {
        self.id
    }

    fn initialiser_reference_calculateur(&mut self) {}
}

#[derive(Clone, Serialize, Deserialize)]
pub enum ParametreEntree {
    Texte{id:usize, clef:String, texte:String},
    RefChamp{id:usize, clef:String, ref_champ:String}
}

#[derive(Clone, Serialize, Deserialize)]
pub enum ParametreSortie {
    Texte{id:usize, clef:String, texte:String}
}

impl Default for ParametreSortie {
    fn default() -> Self {
        Self::creer(0, String::new())
    }
}

impl Registrable for ParametreEntree {
    fn creer(id:usize, clef:String) -> Self {
        if clef == "RefChamp" {
            ParametreEntree::RefChamp { id, clef:String::new(), ref_champ: String::new() }
        }
        else {
            ParametreEntree::Texte { id, clef:String::new(), texte: String::new() }
        }
    }

    fn clef(&self) -> &String {
        match self {
            ParametreEntree::Texte { id, clef, texte } => clef,
            ParametreEntree::RefChamp { id, clef, ref_champ } => clef,
        }
    }

    fn actualiser(&mut self, message:AttributMessage, bibliotheque:&BibliothequeUnite, date_actuelle:Option<DDate>) {
        match message {
            AttributMessage::ChangerTexte(txt) => {
                match self {
                    ParametreEntree::Texte { id, clef, texte } => *texte = txt,
                    ParametreEntree::RefChamp { id, clef, ref_champ } => *ref_champ = txt,
                }
            },
            AttributMessage::ChangerClef(txt) => {
                match self {
                    ParametreEntree::Texte { id, clef, texte } => *clef = txt,
                    ParametreEntree::RefChamp { id, clef, ref_champ } => *clef = txt,
                }
            },
            _ => {}
        }
    }

    fn id(&self) -> usize {
        match self {
            ParametreEntree::Texte { id, clef, texte } => *id,
            ParametreEntree::RefChamp { id, clef, ref_champ } => *id,
        }
    }

    fn initialiser_reference_calculateur(&mut self) {}
}

impl Registrable for ParametreSortie {
    fn creer(id:usize, clef:String) -> Self {
        ParametreSortie::Texte { id, clef, texte: String::new() }
    }

    fn clef(&self) -> &String {
        match self {
            ParametreSortie::Texte { id, clef, texte } => clef,
        }
    }

    fn actualiser(&mut self, message:AttributMessage, bibliotheque:&BibliothequeUnite, date_actuelle:Option<DDate>) {
        match message {
            AttributMessage::ChangerTexte(txt) => {
                match self {
                    ParametreSortie::Texte { id, clef, texte } => *texte = txt,
                }
            },
            AttributMessage::ChangerClef(txt) => {
                match self {
                    ParametreSortie::Texte { id, clef, texte } => *clef = txt,
                }
            },
            _ => {}
        }
    }

    fn id(&self) -> usize {
        match self {
            ParametreSortie::Texte { id, clef, texte } => *id,
        }
    }

    fn initialiser_reference_calculateur(&mut self) {}
}

impl ParametreSortie {
    pub fn texte(&self) -> &String {
        match self {
            ParametreSortie::Texte { id, clef, texte } => texte,
        }
    }
}

#[derive(Clone, Serialize, Deserialize)]
pub struct Source {
    nom:String,
    id:usize,
    parametres_entrees:Registre<ParametreEntree>,
    #[serde(default)]
    adresse:String,
    #[serde(default)]
    chemin_boucle:String,
    #[serde(default)]
    parametres_sorties:Registre<ParametreSortie>,
    #[serde(default)]
    modele_sortie:Option<usize>,
    #[serde(default)]
    utiliser_modele_entree:bool,
    #[serde(default)]
    relier_entree_sortie:bool,
    //TODO
    #[serde(default)]
    actualiser_entrée:bool,
    #[serde(default)]
    modele_lien_entree_sortie:Option<usize>,
    modele_entree:Option<usize>,
    #[serde(default)]
    parametres_header:Registre<LigneHeader>,
    #[serde(default)]
    modeAPI:ModeAPI,
    #[serde(default)]
    corps_requete:String,
    #[serde(skip)]
    derniere_sortie:String,
}
impl Source {
    pub(crate) fn creer(id: usize) -> Source {
        Source { 
            nom: String::new(), 
            id, 
            parametres_entrees: Registre::creer(), 
            adresse:String::new(),
            chemin_boucle:String::new(),
            parametres_sorties:Registre::creer(),
            modele_sortie:None,
            utiliser_modele_entree:false,
            modele_entree:None,
            relier_entree_sortie:false,
            actualiser_entrée:false,
            modele_lien_entree_sortie:None,
            parametres_header:Registre::creer(),
            modeAPI:ModeAPI::GET,
            corps_requete:String::new(),
            derniere_sortie:String::new(),
        }
    }
    
    pub(crate) fn nom(&self) -> &String {
        &self.nom
    }
    
    pub(crate) fn id(&self) -> usize {
        self.id
    }
    
    pub(crate) fn actualiser(&mut self, message: SourceMessage, entites:&BTreeMap<usize, Entite>, selection:&Selection, bibliotheque:&BibliothequeUnite, date_actuelle:Option<DDate>) -> Task<Message> {
        match message {
            SourceMessage::Renommer(n) => self.nom = n,
            SourceMessage::ChangerAdresseAPI(n) => self.adresse = n,
            SourceMessage::AppelerAPI => {
                println!("A");
                return self.appeler_API(message, entites, selection, bibliotheque, date_actuelle);
                
            },
            SourceMessage::RetourAPI(s, id_entite) => {
                self.derniere_sortie = s.clone();
                let r = MoteurJSON::analyser(s, self.chemin_boucle.clone(), &self.parametres_entrees, &self.parametres_sorties, id_entite, entites);
                println!("retour de l'API");
                return Task::done(match r {
                    Ok(champs) => self.generer_brique(champs,id_entite, entites, bibliotheque, date_actuelle),
                    Err(e) => Message::Erreur(e.to_string()),
                });
                
            },
            SourceMessage::MessageParametreSortie(message) => {
                self.parametres_sorties.actualiser(message, bibliotheque, date_actuelle);
            },
            SourceMessage::ChangerCheminBoucle(txt) => self.chemin_boucle = txt,
            SourceMessage::ChangerModeleSortie(u) => self.modele_sortie = Some(u),
            SourceMessage::ChangerModeleEntree(u) => self.modele_entree = Some(u),
            SourceMessage::UtiliserModeleEntree(b) => self.utiliser_modele_entree = b,
            SourceMessage::MessageParametreEntree(message) => {
                self.parametres_entrees.actualiser(message, bibliotheque, date_actuelle);
            },
            SourceMessage::RelierEntreeSortie(b) => self.relier_entree_sortie = b,
            SourceMessage::ChangerModeleLienEntreeSortie(m) => self.modele_lien_entree_sortie = Some(m),
            SourceMessage::MessageParametreHeader(message) => {
                self.parametres_header.actualiser(message, bibliotheque, date_actuelle);
            },
            SourceMessage::ChangerModeAPI(mapi) => self.modeAPI = mapi,
            SourceMessage::ChangerCorpsRequete(txt) => self.corps_requete = txt,
        }
        return Task::none();
    }
    
    pub(crate) fn adresse(&self) -> &String {
        &self.adresse
    }
    
    pub(crate) fn chemin_boucle(&self) -> &String {
        &self.chemin_boucle
    }
    
    pub(crate) fn parametres_sorties(&self) -> &Registre<ParametreSortie> {
       &self.parametres_sorties
    }
    
    pub(crate) fn parametres_header(&self) -> &Registre<LigneHeader> {
       &self.parametres_header
    }

    pub(crate) fn modele_entree(&self) -> Option<usize> {
        self.modele_entree
    }

    pub(crate) fn modele_sortie(&self) -> Option<usize> {
        self.modele_sortie
    }

    pub fn modeAPI(&self) -> &ModeAPI {
        &self.modeAPI
    }
    pub fn utiliser_modele_entree(&self) -> bool {
        self.utiliser_modele_entree
    }

    pub(crate) fn parametres_entrees(&self) -> &Registre<ParametreEntree> {
       &self.parametres_entrees
    }

    pub fn generer_brique(&self, champs : Vec<Vec<(String, String)>>,id_entite:Option<usize>, entites:&BTreeMap<usize, Entite>, bibliotheque:&BibliothequeUnite, date_actuelle:Option<DDate>) -> Message {
        println!("generation brique ...");
        let mut vec_m = Vec::new();

        let entite_entree = match id_entite {
            Some(id_e) => entites.get(&id_e),
            None => None,
        };

        if let Some(m_sortie) = self.modele_sortie {
            for es in &champs {
                let mut entite = Entite::creer(0, m_sortie);
                for (clef, valeur) in es {
                    entite.actualiser(EntiteMessage::RegistreMessage(RegistreMessage::AjouterAttribut(clef.clone())), bibliotheque, date_actuelle.clone());
                    let ce_o = entite.acceder_attribut(LAttributSelection::ParClef(clef.clone()));

                    if let Some(ce) = ce_o {
                        let id_c = ce.id();

                        entite.actualiser(EntiteMessage::RegistreMessage(RegistreMessage::AttributMessage(id_c, AttributMessage::ChangerTexte(valeur.clone()))), bibliotheque, date_actuelle.clone());
                    }
                }

                // TODO : verifier que le Hash n'existe pas déjà
                vec_m.push(CorpusMessage::ImporterBrique(entite).en_message());

                if self.relier_entree_sortie
                && let Some(entree) = entite_entree 
                && let Some(id_lien) = self.modele_lien_entree_sortie {
                    vec_m.push(CorpusMessage::RelierBriqueEtDerniereBrique{id_brique_source: entree.id(), id_lien}.en_message());
                }
            }
        }
        
        //println!("{} messages en vues", vec_m.len());
        Message::MessagesMultiples(vec_m)
    }
    
    pub(crate) fn relier_entree_sortie(&self) -> bool {
        self.relier_entree_sortie
    }
    
    pub(crate) fn modele_lien_entree_sortie(&self) -> Option<usize> {
        self.modele_lien_entree_sortie
    }
    
    fn appeler_API(&self, message: SourceMessage, entites: &BTreeMap<usize, Entite>, selection: &Selection, bibliotheque: &BibliothequeUnite, date_actuelle: Option<DDate>) -> Task<Message> {
        // clairement ce code est a restructurer
        // on edite l'adresse avec les fonctions d'entrées
        // les champs textes "simple"
        let mut adresse = self.remplacer_champ_general(&self.adresse);
        let mut corps = self.remplacer_champ_general(&self.corps_requete);

        // on complete le header avec ce que l'on a deja
        let mut v_header = Vec::new();
        for id_h in self.parametres_header.ordre_attributs() {
            if let Some(header) = self.parametres_header.acceder_attribut(LAttributSelection::ParID(*id_h)) {
                for id_pe in self.parametres_entrees.ordre_attributs() {
                    if let Some(ParametreEntree::Texte { id, clef, texte }) = self.parametres_entrees.acceder_attribut(LAttributSelection::ParID(*id_pe)) 
                    && &header.texte == clef   { 
                        v_header.push((header.clef.clone(), texte.clone()));
                    }
                }
            }
        }
        let id = self.id;

        if !self.utiliser_modele_entree {
            let mode = self.modeAPI.clone();
            return Task::perform(APISource::fetch(mode, adresse, v_header, corps), move |c|{
                match c {
                    Ok(txt) => {SourceMessage::RetourAPI(txt, None).en_message(id)},
                    Err(e) => {Message::Erreur(e.to_string())},
                }
            });
        }
        else {
            let mut retour = Vec::new();
            

            for identifiant in selection.selection() {
                let mut l_adresse = adresse.clone();
                let mut l_corps = corps.clone();
                if let Identifiant::Entite(id_e) = identifiant {
                    if let Some(e) = entites.get(id_e) {
                        // on modifie l'adresse en fonction des champs de briques nous interessant
                        l_adresse = self.remplacer_champ_sur_entite(&l_adresse, e);
                        l_corps = self.remplacer_champ_sur_entite(&l_corps, e);

                        // on prepare le header
                        // h_clef, h_val x pe_clef, pe_val => h_clef, pe_val ON h_val = pe_clef
                        let mut l_v_header = v_header.clone();
                        for id_h in self.parametres_header.ordre_attributs() {
                            if let Some(header) = self.parametres_header.acceder_attribut(LAttributSelection::ParID(*id_h)) {
                                for id_pe in self.parametres_entrees.ordre_attributs() {
                                    if let Some(ParametreEntree::RefChamp { id, clef, ref_champ }) = self.parametres_entrees.acceder_attribut(LAttributSelection::ParID(*id_pe)) 
                                    && let Some(champ_entite) = e.acceder_attribut(LAttributSelection::ParClef(ref_champ.clone())) 
                                    && let Some(DonneeBrut::Texte(texte)) = champ_entite.valeur().contenu()
                                    && &header.texte == clef   { 
                                        l_v_header.push((header.clef.clone(), texte.texte().clone()));
                                    }
                                }
                            }
                        }

                        let id_e_star = *id_e;
                        // on crée la tache
                        let mode = self.modeAPI.clone();
                        let task = Task::perform( APISource::fetch(mode, l_adresse, l_v_header, l_corps), move |c|{
                            match c {
                                Ok(txt) => {SourceMessage::RetourAPI(txt, Some(id_e_star)).en_message(id)},
                                Err(e) => {Message::Erreur(e.to_string())},
                            }
                        });

                        retour.push(task);
                    }
                }
            }

            return Task::batch(retour);
        }
    }
    
    pub(crate) fn corps_requete(&self) -> &String {
        &self.corps_requete
    }
    
    fn remplacer_champ_general(&self, s: &String) -> String {
        let mut r = s.clone();

        for id_pe in self.parametres_entrees.ordre_attributs() {
            if let Some(ParametreEntree::Texte { id, clef, texte }) = self.parametres_entrees.acceder_attribut(LAttributSelection::ParID(*id_pe)) {
                r = r.replace(format!("{{{}}}", clef).as_str(), texte);
            }
        }
        return r
    }
    
    fn remplacer_champ_sur_entite(&self, s: &String, e: &Entite) -> String {
        let mut r = s.clone();
        for id_pe in self.parametres_entrees.ordre_attributs() {
            if let Some(ParametreEntree::RefChamp { id, clef, ref_champ }) = self.parametres_entrees.acceder_attribut(LAttributSelection::ParID(*id_pe)) 
            && let Some(champ_entite) = e.acceder_attribut(LAttributSelection::ParClef(ref_champ.clone())) 
            && let Some(DonneeBrut::Texte(texte)) = champ_entite.valeur().contenu()   { 
                r = r.replace(format!("{{{}}}", clef).as_str(), texte.texte());
            }
        }
        r
    }
    
    pub(crate) fn derniere_sortie(&self) -> &String {
        &self.derniere_sortie
    }
}

pub trait RecuperateurSource {
    async fn fetch(mode:ModeAPI, adresse:String, header:Vec<(String, String)>, corps:String)-> Result<String, surf::Error>;
}

#[derive(Clone, Serialize, Deserialize)]
pub struct APISource {}


impl RecuperateurSource for APISource {
    async fn fetch(mode:ModeAPI, adresse:String, header:Vec<(String, String)>, corps:String) -> Result<String, surf::Error> {
        
        let mut res_b = surf::get(adresse.clone());
        
        if mode == ModeAPI::POST {
            res_b = surf::post(adresse);
        }

        for (clef, texte) in header {
            res_b = res_b.header(clef.as_str(), texte.as_str());
        }

        if !corps.is_empty() {
            res_b = res_b.body(corps);
        }
        
        let mut res = res_b.await?;
        // Lire le corps de la réponse
        let texte = res.body_string().await?;

        Ok(texte)
    }
}



#[derive(Clone, Serialize, Deserialize)]
pub struct MoteurJSON{}
impl MoteurJSON {
    fn analyser(s: String, chemin_boucle:String, parametres_entrees:&Registre<ParametreEntree>,  parametres_sorties:&Registre<ParametreSortie>,id_entite:Option<usize>, entites:&BTreeMap<usize,Entite>) -> serde_json::Result<Vec<Vec<(String, String)>>>{

        
        let entite_entree = match id_entite {
            Some(id_e) => entites.get(&id_e),
            None => None,
        };
        
        let mut r = Vec::new();

        let mut json_corps:serde_json::Value = serde_json::from_str(&s)?;

        // on recupere l'array qui nou interesse : la chaine texte indique jusqu'où il faut naviguer pour effectuer l'extraction
        for etape in chemin_boucle.split('.') {
            if !etape.is_empty() {
                if let Ok(i) = etape.parse::<usize>() {
                    println!("A");
                    let mut t = None;
                    if let Some(t1) = json_corps.as_array() {
                        println!("B");
                        t = t1.get(i);
                    }
                    
                    match t {
                        Some(jc) => {json_corps = jc.clone();println!("C");},
                        None => {json_corps = json_corps.get(etape)
                    .ok_or(serde_json::Error::custom("Erreur durant l'analyse du JSON (CE1b)"))?.clone();},
                    }
                }
                else{
                    json_corps = json_corps.get(etape)
                    .ok_or(serde_json::Error::custom("Erreur durant l'analyse du JSON (CE1a)"))?.clone();
                }
            }
        }
        
        let mut elements = Vec::new();
        
        if json_corps.is_array() {
            elements = json_corps.as_array().ok_or(serde_json::Error::custom("Erreur durant l'analyse du JSON (CE2)"))?.clone();
        }
        else {
            elements = vec![json_corps];
        }
         


        for e in elements {
            let mut rl = Vec::new();

            let mut hash = DefaultHasher::new();
            e.hash(&mut hash);
            rl.push((String::from("hash"), hash.finish().to_string()));

            for id_s in parametres_sorties.ordre_attributs() {
                if let Some(s) = parametres_sorties.acceder_attribut(crate::message::message::LAttributSelection::ParID(*id_s)) {
                    
                    let mut ec = e.clone();
                    // ici deux possibilités : ou bien l'on donne un chemin d'accès au sein du JSON
                    // où bien l'on renvoie une référence vers un champ d'entrée
                    
                    for etape in s.texte().split('.') {
                        if !etape.is_empty() {
                            if let Ok(i) = etape.parse::<usize>() {
                                println!("A");
                                let mut t = None;
                                if let Some(t1) = ec.as_array() {
                                    println!("B");
                                    t = t1.get(i);
                                }
                                
                                match t {
                                    Some(jc) => {ec = jc.clone();println!("C");},
                                    None => {
                                        if let Some(ecl) = ec.get(etape) {
                                            ec = ecl.clone();
                                        }
                                    },
                                }
                            }
                            else{
                                if let Some(ecl) = ec.get(etape) {
                                    ec = ecl.clone();
                                }
                            }
                        }
                        
                    }

                    

                    if let Some(txt) = ec.as_str() {
                        rl.push((s.clef().clone(), txt.to_string()));
                    }
                    else {
                        // il se peut que l'on fasse reference à un champ d'entrée ...
                        let mut trouve = false;
                        // potentiellement du texte :
                        for id_pe in parametres_entrees.ordre_attributs() {
                            if let Some(ParametreEntree::Texte { id, clef, texte }) = parametres_entrees.acceder_attribut(LAttributSelection::ParID(*id_pe))
                            && s.clef() == clef {
                                rl.push((clef.clone(), texte.clone()));
                                trouve = true;
                                break;
                            }
                        }
                        if !trouve
                        && let Some(entree) = entite_entree {
                            for id_pe in parametres_entrees.ordre_attributs() {
                                if let Some(ParametreEntree::RefChamp { id, clef, ref_champ }) = parametres_entrees.acceder_attribut(LAttributSelection::ParID(*id_pe))
                                && s.clef() == clef
                                && let Some(champ_entite) = entree.acceder_attribut(LAttributSelection::ParClef(ref_champ.clone()))
                                && let Some(DonneeBrut::Texte(texte)) = champ_entite.valeur().contenu() {
                                    rl.push((clef.clone(), texte.texte().clone()));
                                    trouve = true;
                                    break;
                                }
                            }
                        }
                        if !trouve {
                            rl.push((s.clef().clone(), String::new()));
                        }
                    }
                }
            }
            r.push(rl);
        }

        Ok(r)
    }
}