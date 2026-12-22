use std::hash::DefaultHasher;
use std::hash::Hash;
use std::hash::Hasher;

use iced::Task;
use serde::{Deserialize, Serialize, de::Error};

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

#[derive(Clone, Serialize, Deserialize)]
pub enum ParametreEntree {
    Texte{id:usize, clef:String, texte:String}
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
        ParametreEntree::Texte { id, clef, texte: String::new() }
    }

    fn clef(&self) -> &String {
        match self {
            ParametreEntree::Texte { id, clef, texte } => clef,
        }
    }

    fn actualiser(&mut self, message:AttributMessage, bibliotheque:&BibliothequeUnite, date_actuelle:Option<DDate>) {
        match message {
            AttributMessage::ChangerTexte(txt) => {
                match self {
                    ParametreEntree::Texte { id, clef, texte } => *texte = txt,
                }
            },
            AttributMessage::ChangerClef(txt) => {
                match self {
                    ParametreEntree::Texte { id, clef, texte } => *clef = txt,
                }
            },
            _ => {}
        }
    }

    fn id(&self) -> usize {
        match self {
            ParametreEntree::Texte { id, clef, texte } => *id,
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
}
impl Source {
    pub(crate) fn creer(id: usize) -> Source {
        Source { 
            nom: String::new(), 
            id, 
            parametres_entrees: Registre::creer(), 
            adresse:String::new() ,
            chemin_boucle:String::new(),
            parametres_sorties:Registre::creer(),
            modele_sortie:None}
    }
    
    pub(crate) fn nom(&self) -> &String {
        &self.nom
    }
    
    pub(crate) fn id(&self) -> usize {
        self.id
    }
    
    pub(crate) fn actualiser(&mut self, message: SourceMessage, bibliotheque:&BibliothequeUnite, date_actuelle:Option<DDate>) -> Task<Message> {
        match message {
            SourceMessage::Renommer(n) => self.nom = n,
            SourceMessage::ChangerAdresseAPI(n) => self.adresse = n,
            SourceMessage::AppelerAPI => {
                let adresse = self.adresse.clone();
                let id = self.id;
                return Task::perform(APISource::fetch(adresse), move |c|{
                    match c {
                        Ok(txt) => {SourceMessage::RetourAPI(txt).en_message(id)},
                        Err(e) => {Message::Erreur(e.to_string())},
                    }
                });
            },
            SourceMessage::RetourAPI(s) => {
                
                let r = MoteurJSON::analyser(s, self.chemin_boucle.clone(), &self.parametres_sorties);
                println!("retour de l'API");
                return Task::done(match r {
                    Ok(champs) => self.generer_brique(champs, bibliotheque, date_actuelle),
                    Err(e) => Message::Erreur(e.to_string()),
                });
                
            },
            SourceMessage::MessageParametreSortie(message) => {
                self.parametres_sorties.actualiser(message, bibliotheque, date_actuelle);
            },
            SourceMessage::ChangerCheminBoucle(txt) => self.chemin_boucle = txt,
            SourceMessage::ChangerModele(u) => self.modele_sortie = Some(u),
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
    
    pub(crate) fn modele_sortie(&self) -> Option<usize> {
        self.modele_sortie
    }

    pub fn generer_brique(&self, champs : Vec<Vec<(String, String)>>, bibliotheque:&BibliothequeUnite, date_actuelle:Option<DDate>) -> Message {
        //println!("generation brique ...");
        let mut vec_m = Vec::new();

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
                vec_m.push(CorpusMessage::ImporterBrique(entite).en_message());
            }
        }
        
        //println!("{} messages en vues", vec_m.len());
        Message::MessagesMultiples(vec_m)
    }
}

pub trait RecuperateurSource {
    async fn fetch(adresse:String)-> Result<String, surf::Error>;
}

#[derive(Clone, Serialize, Deserialize)]
pub struct APISource {}


impl RecuperateurSource for APISource {
    async fn fetch(adresse:String) -> Result<String, surf::Error> {
        let mut res = surf::get(adresse).await?;
        // Lire le corps de la réponse
        let texte = res.body_string().await?;

        Ok(texte)
    }
}



#[derive(Clone, Serialize, Deserialize)]
pub struct MoteurJSON{}
impl MoteurJSON {
    fn analyser(s: String, chemin_boucle:String, sorties:&Registre<ParametreSortie>) -> serde_json::Result<Vec<Vec<(String, String)>>>{
        let mut r = Vec::new();

        let mut json_corps:serde_json::Value = serde_json::from_str(&s)?;

        // on recupere l'array qui nou interesse
        for etape in chemin_boucle.split('.') {
            json_corps = json_corps.get(etape)
            .ok_or(serde_json::Error::custom("Erreur durant l'analyse du JSON"))?.clone();
        }
        
        let elements = json_corps.as_array()
        .ok_or(serde_json::Error::custom("Erreur durant l'analyse du JSON"))?;


        for e in elements {
            let mut rl = Vec::new();

            let mut hash = DefaultHasher::new();
            e.hash(&mut hash);
            rl.push((String::from("hash"), hash.finish().to_string()));

            for id_s in sorties.ordre_attributs() {
                if let Some(s) = sorties.acceder_attribut(crate::message::message::LAttributSelection::ParID(*id_s)) {
                    
                    let mut ec = e.clone();
                    for etape in s.texte().split('.') {
                        if let Some(ecl) = ec.get(etape) {
                            ec = ecl.clone();
                        }
                    }

                    

                    if let Some(txt) = ec.as_str() {
                        rl.push((s.clef().clone(), txt.to_string()));
                    }
                    else {
                        rl.push((s.clef().clone(), String::new()));
                    }
                }
            }
            r.push(rl);
        }

        Ok(r)
    }
}