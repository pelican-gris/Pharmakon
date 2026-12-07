use iced::Color;
use iced::advanced::image::{Handle};
use serde::{Deserialize, Serialize, de, Serializer};



use crate::corpus::champ_modele::ChampModele;
use crate::corpus::corpus::{IdNom, Nomable};
use crate::corpus::donnee::ddate::DDate;
use crate::corpus::donnee::unite::BibliothequeUnite;
use crate::corpus::formule::Formule;
use crate::corpus::registre::{Registrable, Registre};
use crate::message::message::ModeleMessage;

#[derive(Debug, Clone,Deserialize, Serialize, PartialEq)]
pub enum TypeModele {
    Lien,
    Entite,
}

impl std::fmt::Display for TypeModele {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            TypeModele::Lien => f.write_str("lien"),
            TypeModele::Entite => f.write_str("entite"),
        }
        
    }
}

#[derive(Clone,Deserialize, Serialize)]
pub struct ModeleGenerateur{
    id:usize,
    couleur_r:f32,
    couleur_g:f32,
    couleur_b:f32,
    champ_principal:Option<String>,
    champ_secondaire:Option<String>,
    #[serde(default)]
    debut:Option<String>,
    #[serde(default)]
    fin:Option<String>,
    chemin_icone:Option<String>,
    nom:String,
    type_modele:TypeModele,
    champs:Registre<ChampModele>,
    formules:Vec<Formule>,
    #[serde(default)]
    // un lien qui combine deux types particuliers de données
    filtres_liens : Vec<(usize,usize)>,
    /*#[serde(default)]
    attributs:HashMap<usize, ChampModele>,
    #[serde(default)]
    compte_id:usize,*/
}

#[derive(Clone)]
pub struct Modele{
    id:usize,
    couleur:Color,
    champ_principal:Option<String>,
    champ_secondaire:Option<String>,
    debut:Option<String>,
    fin:Option<String>,
    icone:Option<Handle>,
    nom:String,
    type_modele:TypeModele,
    champs:Registre<ChampModele>,
    formules:Vec<Formule>,
    filtres_liens : Vec<(usize,usize)>,
    //attributs:HashMap<usize, ChampModele>,
    //compte_id:usize,
}

impl Serialize for Modele {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error> where S: Serializer{    
        self.generateur().serialize(serializer)
    }
}

impl<'de> de::Deserialize<'de> for Modele {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error> where D: de::Deserializer<'de> {
        let generateur = ModeleGenerateur::deserialize(deserializer)?;
        Ok(Modele::creer_de_generateur(generateur))
    }
}

impl Nomable for Modele {
    fn nomable(&self) -> IdNom {
        IdNom{id:self.id, nom:self.nom.clone()}
    }
}
impl Modele {
    pub fn creer_base() -> Self {
        Self {
            id: 0,
            couleur: Color::BLACK,
            champ_principal: None,
            champ_secondaire: None,
            debut: None,
            fin: None,
            icone: None,
            nom: String::new(),
            type_modele: TypeModele::Entite,
            champs: Registre::creer(),
            formules: Vec::new(),
            filtres_liens : Vec::new(),
            //attributs: HashMap::new(),
            //compte_id: 0,
        }
    }
    pub fn creer(nom:String, couleur:Color, champ_principal:Option<String>, champ_secondaire:Option<String>, chemin_icone:Option<String>, type_modele:TypeModele) -> Self{
        let icone = match chemin_icone {
            None => None,
            Some(c) => Some(Handle::from_path(c))
        };
        Modele{id:0, nom, couleur, champ_principal, champ_secondaire, 
            icone, type_modele,champs:Registre::creer(), 
            debut:Some(String::new()), fin:Some(String::new()),
            filtres_liens : Vec::new(),
            formules:Vec::new()/* , attributs:HashMap::new(), compte_id:0*/}
    }

    pub fn actualiser(&mut self, message:ModeleMessage, bibliotheque:&BibliothequeUnite, date_actuelle:DDate) {
        match message {
            ModeleMessage::ChangerNom { nouveau_nom } => {self.nom = nouveau_nom;},
            ModeleMessage::ChangerChampPrincipal { nom_clef } => {self.champ_principal = Some(nom_clef);},
            ModeleMessage::ChangerChampSecondaire { nom_clef } => {self.champ_secondaire = Some(nom_clef);},
            ModeleMessage::ChangerChampDebut { nom_clef } => {self.debut = Some(nom_clef);},
            ModeleMessage::ChangerChampFin { nom_clef } => {self.fin = Some(nom_clef);},
            ModeleMessage::ChangerCouleur { canal, valeur } => {
                match canal {
                0 => {self.couleur.r = valeur;},
                1 => {self.couleur.g = valeur;},
                2 => {self.couleur.b = valeur;},
                _ => {}
            }},
            ModeleMessage::ChangerType(type_modele) => {self.type_modele = type_modele},
            ModeleMessage::RegistreMessage(registre_message) => {self.champs.actualiser(registre_message, bibliotheque, date_actuelle);},
            ModeleMessage::ChangerFormule(id_f, nouvelle_formule) => {
                if let Some(f) = self.formules.get_mut(id_f) {
                    f.changer_formule(nouvelle_formule);
                }
            },
            ModeleMessage::AjouterFormule => {
                self.formules.push(Formule::creer());
            },
            ModeleMessage::SupprimerFormule(id_f) => {
                self.formules.remove(id_f);
            },
        }
    }

    pub fn modifier_id(&mut self, id:usize) {
        self.id = id;
    }

    pub fn generateur(&self) -> ModeleGenerateur {
        ModeleGenerateur{
            id:self.id,
            couleur_r:self.couleur.r,
            couleur_g:self.couleur.g,
            couleur_b:self.couleur.b,
            champ_principal:self.champ_principal.clone(),
            champ_secondaire:self.champ_secondaire.clone(),
            nom:self.nom.clone(),
            chemin_icone:match &self.icone {Some(Handle::Path(_,pb)) => {
                match pb.as_path().to_str() {
                    Some(t) => Some(t.to_string()),
                    _ => None
                }
            }, _=>{None}},
            type_modele:self.type_modele.clone(),
            champs:self.champs.clone(), 
            debut:self.debut.clone(), 
            fin:self.fin.clone(),
            formules:self.formules.clone(),
            filtres_liens:self.filtres_liens.clone(),
            //attributs:self.attributs.clone(),
            //compte_id:self.compte_id,
        }
    }

    pub fn creer_de_generateur(generateur:ModeleGenerateur) -> Self {
        Modele{
            id:generateur.id,
            nom:generateur.nom, 
            couleur:Color::from_rgb(generateur.couleur_r,generateur.couleur_g,generateur.couleur_b), 
            champ_principal:generateur.champ_principal, 
            champ_secondaire:generateur.champ_secondaire, 
            debut:generateur.debut,
            fin:generateur.fin,
            champs:generateur.champs,
            icone:match generateur.chemin_icone {
                Some(s) => {Some(Handle::from_path(s))},
                _ => {None}
            },
            type_modele:generateur.type_modele,
            formules:generateur.formules,
            filtres_liens:generateur.filtres_liens,
            //attributs:generateur.attributs,
            //compte_id:generateur.compte_id,
            }
    }

    pub fn id(&self) -> usize {
        self.id
    }

    pub fn type_modele(&self) -> TypeModele {
        self.type_modele.clone()
    }

    pub fn nom(&self) -> &String {
        &self.nom
    }

    pub fn champs(&self) -> &Registre<ChampModele> {
        &self.champs
    }

    pub fn formules(&self) -> &Vec<Formule> {
        &self.formules
    }

    pub fn nom_champ_principal(&self) -> Option<String> {
        self.champ_principal.clone()
    }

    pub fn nom_champ_secondaire(&self) -> Option<String> {
        self.champ_secondaire.clone()
    }

    pub fn nom_debut(&self) -> Option<String> {
        self.debut.clone()
    }

    pub fn nom_fin(&self) -> Option<String> {
        self.fin.clone()
    }

    pub fn rouge(&self) -> f32 {
        self.couleur.r
    }

    pub fn vert(&self) -> f32 {
        self.couleur.g
    }

    pub fn bleu(&self) -> f32 {
        self.couleur.b
    }

    /*pub fn champ_principal(&self, e:&Entite) -> String {
        let mut texte_principal = "".to_string();

        if let Some(champ_principal) = &self.champ_principal {
            //texte_principal = e.acceder_attribut_texte_ou(e.id_attribut(champ_principal),"".to_string());
            texte_principal = e.acceder_attribut(LAttributSelection::ParClef(champ_principal.clone())).unwrap_or(&ChampEntite::creer(0, String::new())).valeur().texte();
            if texte_principal.len() > 50 {
                texte_principal = texte_principal[..47].to_string()+&"...";
            }
        }

        texte_principal
    }*/

    /*pub fn champ_secondaire(&self, e:&Entite) -> String {
        let mut texte_secondaire = "".to_string();

        if let Some(champ_secondaire) = &self.champ_secondaire {
            //texte_secondaire = e.acceder_attribut_texte_ou(e.id_attribut(champ_secondaire),"".to_string());
            texte_secondaire = e.acceder_attribut(LAttributSelection::ParClef(champ_secondaire.clone())).unwrap_or(&ChampEntite::creer(0, String::new())).valeur().texte();

            if texte_secondaire.len() > 50 {
                texte_secondaire = texte_secondaire[..47].to_string()+&"...";
            }
        }

        texte_secondaire
    }*/



    /*pub fn en_texte(&self, e:&Entite) -> String {
        let cp = self.champ_principal(e);
        let cs = self.champ_secondaire(e);

        let mut r = cp.clone();

        if cp.len() > 0 && cs.len()>0 {
            r+=" ";
        }

        r+= &cs;
        r
    }*/

    pub fn couleur(&self) -> Color {
        self.couleur
    }

    pub fn icone(&self) -> Option<Handle> {
        self.icone.clone()
    }
}
