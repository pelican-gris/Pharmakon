use std::collections::{BTreeMap, HashMap};
use serde::{Deserialize, Serialize};

pub trait PossedeUnite {
    fn unite(&self) -> &Option<Unite>;
    fn changer_unite(&mut self, u:Unite, biblio_u:&BibliothequeUnite);
}

#[derive(Debug, Clone,Serialize, Deserialize, Default)]
pub struct BibliothequeUnite {
    #[serde(alias = "grandeurs")]
    grandeurs_elementaires : HashMap<usize, GrandeurElementaire>,
    unites_elementaires : HashMap<usize, UniteElementaire>,
    id_maitre : usize,
    id_ue_seconde : usize,
}

impl BibliothequeUnite {
    pub fn creer() -> Self {
        Self { grandeurs_elementaires: HashMap::new(), unites_elementaires: HashMap::new(), id_maitre: 0, id_ue_seconde: 0 }
    }

    pub fn generer_base() -> Self {
        let mut bibliotheque = Self::creer();

        let id_g_temps = bibliotheque.ajouter_grandeur("temps".to_string(),"T".to_string());
        let id_g_euro = bibliotheque.ajouter_grandeur("euro".to_string(),"€".to_string());
        let id_g_masse = bibliotheque.ajouter_grandeur("masse".to_string(),"M".to_string());
        let id_g_longueur = bibliotheque.ajouter_grandeur("longueur".to_string(),"L".to_string());
        let id_g_quantite_matiere = bibliotheque.ajouter_grandeur("quantite de matiere".to_string(),"N".to_string());


        let _id_ue_an = bibliotheque.ajouter_unite_elementaire("ans".to_string(), "ans".to_string(), id_g_temps, 365.25*24.0*3600.0);
        let _id_ue_jour = bibliotheque.ajouter_unite_elementaire("jour".to_string(), "j".to_string(), id_g_temps, 24.0*3600.0);
        let _id_ue_heure = bibliotheque.ajouter_unite_elementaire("heure".to_string(), "h".to_string(), id_g_temps, 3600.0);
        let _id_ue_minute: usize = bibliotheque.ajouter_unite_elementaire("minute".to_string(), "min".to_string(), id_g_temps, 60.0);
        bibliotheque.id_ue_seconde = bibliotheque.ajouter_unite_elementaire("seconde".to_string(), "s".to_string(), id_g_temps, 1.0);

        let _id_ue_euro = bibliotheque.ajouter_unite_elementaire("euro".to_string(), "€".to_string(), id_g_euro, 1.0);

        let _id_ue_kg = bibliotheque.ajouter_unite_elementaire("kilogramme".to_string(), "kg".to_string(), id_g_masse, 1.0);
        let _id_ue_g = bibliotheque.ajouter_unite_elementaire("gramme".to_string(), "g".to_string(), id_g_masse, 0.001);
        let _id_ue_tonne = bibliotheque.ajouter_unite_elementaire("tonne".to_string(), "T".to_string(), id_g_masse, 1000.0);
        let _id_ue_mega_tonne = bibliotheque.ajouter_unite_elementaire("megatonne".to_string(), "MT".to_string(), id_g_masse, 1000000000.0);

        let _id_ue_metre = bibliotheque.ajouter_unite_elementaire("metre".to_string(), "m".to_string(), id_g_longueur, 1.0);
        let _id_ue_kilometre = bibliotheque.ajouter_unite_elementaire("kilometre".to_string(), "km".to_string(), id_g_longueur, 1000.0);

        let _id_ue_mol = bibliotheque.ajouter_unite_elementaire("mole".to_string(), "mol".to_string(), id_g_quantite_matiere, 1.0);


        bibliotheque
    }
    
    fn ajouter_grandeur(&mut self, nom: String, forme_reduite: String) -> usize {
        self.id_maitre+=1;
        let grandeur = GrandeurElementaire{id:self.id_maitre, nom, forme_reduite};
        self.grandeurs_elementaires.insert(self.id_maitre, grandeur);
        self.id_maitre
    }
    
    fn ajouter_unite_elementaire(&mut self, nom: String, forme_reduite: String, id_grandeur: usize, echelle : f32) -> usize {
        //println!("ajout de {}", forme_reduite);
        self.id_maitre+=1;
        let unite_elementaire = UniteElementaire{id:self.id_maitre, nom, forme_reduite, id_grandeur, echelle};
        self.unites_elementaires.insert(self.id_maitre, unite_elementaire);
        self.id_maitre
    }

    pub(crate) fn unite_en_texte(&self, unite:&Unite) -> String {
        let mut r = String::new();

        for (u_id, exp) in &unite.composition {
            if let Some(ue) = self.unites_elementaires.get(u_id) {
                if *exp == -1 {r+="/"}
                if *exp == 1 && r.len() > 0 {r+="*"}
                if *exp != 0 {r+=&ue.forme_reduite};
                if *exp < -1 || *exp > 1 {r+=&("(".to_string()+&exp.to_string()+")")}
            }
        }
        r
    }

    // hard codé car utile pour convertir des dates en nombre etc...
    pub fn creer_unite_seconde(&self) -> Unite {
        Unite { composition: vec![(self.id_ue_seconde, 1)] }
    }
    
    pub(crate) fn unite_depuis_texte(&self, texte:&String) -> Option<Unite> {
        if texte == "auto" {return None::<Unite>;}
        // si un / devant on inverse
        let mut positif = true;
        let mut texte_unite_elementaire = String::new();
        let mut texte_exposant = String::new();

        // 0 = lecture du texte_unite, 1 = lecture du texte exposant
        let mut etape = 0;
        let mut composantes:Vec<(usize, isize)> = Vec::new();

        let mut erreur = false;
        // on rajoute un dernier caractere pour eviter d'avoir a gerer une fin de boucle
        for c in (texte.clone()+"*").chars() {
            if ['/','*'].contains(&c) {
                if texte_unite_elementaire.len() > 0 {
                    if let Some(ue) = self.unite_elementaire_depuis_texte(&texte_unite_elementaire) {
                        // on enleve les parentheses au besoin
                        if texte_exposant.starts_with("(") && texte_exposant.ends_with(")") {
                            texte_exposant = (&texte_exposant[1..(texte_exposant.len()-1)]).to_string();
                        }
                        if let Ok(exp) = texte_exposant.parse::<isize>() {
                            composantes.push((ue.id, if positif {exp} else {-exp}));
                        }
                        else{
                            if texte_exposant.len() == 0 {
                                composantes.push((ue.id, if positif {1} else {-1}));
                            }
                            else {erreur = true; break;}
                        }
                        texte_exposant = String::new();
                        texte_unite_elementaire = String::new();
                        positif = true;
                    }
                    else {
                        //erreur = true; println!("erreur en parsant {}", texte_unite_elementaire); 
                        break;
                    }
                }
                // si on a deux signes d'affilées ou si ça commence par un isgne (sauf le cas vide car l'on a rajouté un * artificiel à la fin)
                else if texte.len() > 0 {erreur = true; break;}
                if c=='/' {positif=false} else {positif=true}
                etape = 0;
            }
            else {
                if ['(',')','-','+','0','1','2','3','4','5','6','7','8','9'].contains(&c) {etape = 1;}
                if etape == 0 {
                    texte_unite_elementaire.push(c);
                }
                if etape == 1 {
                    texte_exposant.push(c);
                }
            }

        }

        if erreur {
            None
        }
        else {
            Some(Unite::depuis_composantes(composantes))
        }
    }
    
    fn unite_elementaire_depuis_texte(&self, texte_unite_elementaire: &String) -> Option<&UniteElementaire> {
        //println!("parsing unite : {}", texte_unite_elementaire);
        for (_id, ue) in &self.unites_elementaires {
            //println!("'{}' vs '{}'", ue.forme_reduite, texte_unite_elementaire);
            if &ue.forme_reduite == texte_unite_elementaire || &ue.nom == texte_unite_elementaire {
                return Some(ue);
            }
        }
        //println!("echec !");
        None
    }

    fn unite_elementaire(&self, id_unite_elementaire: usize) -> Option<&UniteElementaire> {
        self.unites_elementaires.get(&id_unite_elementaire)
    }
    
    pub(crate) fn essayer_convertir(&self, valeur: f32, u_depart: &Unite, u_arrivee: &Unite) -> Option<f32> {
        //println!("tentative covnersion {:?} {:?}", u_depart.grandeur(), u_arrivee.grandeur());
        if self.grandeur(u_depart) == self.grandeur(u_arrivee) {
            if let Some(ed) = self.echelle(u_depart)
            && let Some(ea) = self.echelle(u_arrivee) {
                //println!("reussite covnersion");
                return Some(valeur*ed/ea)
            }
        }
        None
    }

    pub fn echelle(&self, u:&Unite) -> Option<f32> {
        let mut e = 1.0;
        for (id,exp) in &u.composition {
            if let Some(ue) = self.unites_elementaires.get(id) {
                e*=ue.echelle.powf(*exp as f32);
            }
            else{
                println!("erreur pour {}",id);
                return None
            }
            
        }

        Some(e)
    }

    
    pub fn grandeur(&self, u:&Unite) -> Option<Grandeur> {
        let mut grandeur = Grandeur::creer();

        for (id,exp) in &u.composition {
            if let Some(ue) = self.unites_elementaires.get(id) {
                grandeur.ajouter_grandeur_elementaire(ue.id_grandeur, *exp);
            }
            else{return None}
            
        }
        
        Some(grandeur)
    }

}
// premierement on a les grandeurs (genre temps, etc...)
#[derive(Debug, Clone,Serialize, Deserialize)]
pub struct GrandeurElementaire {
    id:usize,
    // ex : "temps"
    nom : String,
    // ex : "T" pour pouvoir utiliser [T]
    forme_reduite : String,
}

#[derive(Debug, Clone,Serialize, Deserialize)]
// ensuite on a les unités elementaires (ex : cm, m, etc..) ratachée à une graudeur et pouvant être convertis entre eux au sein d'une même grandeur
pub struct UniteElementaire {
    id:usize,
    // ex : "centimetre"
    pub nom : String,
    // ex : cm
    pub forme_reduite:String,
    pub id_grandeur : usize,
    // ex : 0.01 pour pouvoir convertir en distance (par ex si ici cm et unité à 1.0 est le metre)
    pub echelle:f32,
}



#[derive(Debug, Clone,Serialize, Deserialize, Eq, PartialEq)]
// enfin les unités qui ont une combinaison d'eunité elementaire
pub struct Unite {
    // ex [(km_id,1), (h_id,-1)] pour des km/h
    pub composition : Vec<(usize,isize)>,
}
impl Unite {
    pub(crate) fn creer() -> Unite {
        Self{composition:Vec::new()}
    }
    
    fn depuis_composantes(composition: Vec<(usize, isize)>) -> Unite {
        Self{composition}
    }
    
    // TODO : gerer la suppression auto des unités qui se compensent
    pub(crate) fn multiplier(&self, a: &Unite, biblio_u:&BibliothequeUnite) -> (Unite, f32) {
        let mut facteur = 1.0;
        let mut composition_propre = self.composition.clone();
        let mut composition_autre = a.composition.clone();
        
        // puis on regarde les unites qui se compensent
        for i in 0..composition_autre.len() {
            let id_ue_nouv = composition_autre[i].0;
            if let Some(ue_nouv) = biblio_u.unite_elementaire(id_ue_nouv) {
                for j in 0..composition_propre.len() {
                    let id_ue_anc = composition_propre[j].0;
                    if let Some(ue_anc) = biblio_u.unite_elementaire(id_ue_anc) {
                        if ue_nouv.id_grandeur == ue_anc.id_grandeur
                        // si un exposant est strictement negatif et l'autre strictement positif
                        &&  composition_autre[i].1 * composition_propre[j].1 < 0{
                            let diff = ( composition_propre[j].1 - composition_autre[i].1)/2;
                            //if composition_autre[i].1 > 0 {
                                composition_autre[i].1 += diff;
                                composition_propre[j].1 -= diff;
                                facteur *= (ue_nouv.echelle/ue_anc.echelle).powf(-diff as f32);
                            //}
                            /*else {
                                composition_autre[i].1 += diff;
                                composition_propre[j].1 -= diff;
                                facteur *= (ue_anc.echelle/ue_nouv.echelle).powf(-diff as f32);
                            }*/
                        }
                    }
                }
            }
        }

        let mut composition = Vec::new();

        for (id, exp) in composition_propre {
            if exp != 0 { composition.push((id, exp));}
        }

        for (id, exp) in composition_autre {
            if exp != 0 { composition.push((id, exp));}
        }
        (Unite{composition}, facteur)
    }
    
    pub(crate) fn inverse(&self) -> Unite {
        let mut r = self.clone();

        for i in 0..r.composition.len() {
            if let Some((_,exp)) = r.composition.get_mut(i) {
                *exp = -*exp;
            }
        }

        r
    }
    
    pub(crate) fn est_vide(&self) -> bool {
        self.composition.len() == 0
    }
}

#[derive(Debug, Clone,Serialize, Deserialize, Eq, PartialEq)]
// enfin les grandeurs qui ont une combinaison de grandeur elementaire
pub struct Grandeur {
    // ex [(L_id,1), (T_id,-1)] pour une vitesse
    pub composition : BTreeMap<usize,isize>
}
impl Grandeur {
    pub(crate) fn creer() -> Grandeur {
        Self{composition:BTreeMap::new()}
    }
    
    fn ajouter_grandeur_elementaire(&mut self, id: usize, exp: isize) {
        if let Some(o) = self.composition.get(&id) {
            self.composition.insert(id, o+exp);
        }
        else {
            self.composition.insert(id, exp);
        }
    }

}
