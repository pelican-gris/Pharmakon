
use crate::calculateur::fonction;

use super::signe::*;
use super::bibliotheque_calculateur::*;
use super::contexte::Reference;

#[derive(Clone)]
pub enum Atome {
    // 1 - atomisation
    SousStructure(Vec<Atome>),
    Signe(Signe),
    // texte inclut tout le reste, y compris nombre, etc...
    TexteBrut(String),
    NomFonction(String),

    // 2 - referencement (normalement à la fin pas de texte)
    Reference(Reference),
    Liste(Vec<Atome>),
    /*Nombre(f32),
    Texte(String),*/
}
impl Atome {
    pub fn texte(&self) -> String{
        match self {
            Atome::SousStructure(atomes) => String::from("SS( ")+&atomes.iter().map(|a| a.texte()).collect::<Vec<String>>().join(" ")+")",
            Atome::Signe(signe) => signe.symbole.to_string(),
            Atome::TexteBrut(t) => String::from("[")+t+"]",
            Atome::NomFonction(f) => f.clone(),
            Atome::Reference(r) => String::from("{")+&r.texte()+"}",
            /*Atome::Nombre(x) => String::from("<")+&x.to_string()+">",
            Atome::Texte(t) => String::from("[")+t+"]",*/
            Atome::Liste(atomes) => String::from("L( ")+&atomes.iter().map(|a| a.texte()).collect::<Vec<String>>().join(" ")+")",

        }
    }
}

pub enum TypeAtome {
    // mis en place des l'atomatisation
    SousStructure,
    Signe,
    Texte,
    NomFonction,

    // mis en place dans la phase de referencement
    Reference,
    Nombre,
}

pub fn atomiser(formule:&String, bibliotheque : &BibliothequeCalculateur) -> Result<Vec<Atome>, String> {
    // premierement on fait une passe sur les parentheses
    let rp = preparer_sous_structure(&enlever_espace(formule), bibliotheque);

    // a ce stade, on a des champs textes et des champs sous-structures
    match rp {
        Err(e) => Err(e),
        Ok(v) => {
            phase_datomisation(v, bibliotheque)
        },
    }
}

pub fn preparer_sous_structure(formule:&String, bibliotheque : &BibliothequeCalculateur) -> Result<Vec<Atome>, String> {
    let mut r = Vec::new();
    let mut texte_temp = String::new();

    let mut niveau = 0;
    let mut zone_texte = false;
    let mut echappement = false;

    for c in formule.chars() {
        if c == '"' {
            if !echappement && zone_texte {zone_texte = false;}
            if !zone_texte {zone_texte = true;}
        }
        if c=='(' && !zone_texte {
            if niveau == 0 {
                if texte_temp.len() > 0 {
                    r.push(Atome::TexteBrut(texte_temp));texte_temp=String::new();
                }
            }
            niveau += 1;
        }

        texte_temp.push(c);

        if c==')' && !zone_texte {
            niveau -= 1;
            if niveau == 0 {
                if niveau == 0 {
                    if texte_temp.len() > 0 {
                        // on enleve les deux parentheses
                        texte_temp = texte_temp[1..texte_temp.len()-1].to_string();
                        let rss = atomiser(&texte_temp, bibliotheque);

                        match rss {
                            Ok(v) => r.push(Atome::SousStructure(v)),
                            Err(e) => return Err(e),
                        }
                        texte_temp=String::new();
                    }
                }
                if niveau < 0 {
                    return Err(String::from("Erreur de parentheses"));
                }

            }
        }

        echappement = false;
        if c == '\\' {
            echappement = true;
        }
    }

    if texte_temp.len() > 0 {
        r.push(Atome::TexteBrut(texte_temp));texte_temp=String::new();
    }
    /*for c in formule.chars() {
        if bibliotheque.est_signe(c) {
            if texte_temp.len() > 0 {
                r.push(Atome::EnTraitement(texte_temp))
            }
        }
    }*/

    Ok(r)
}

// ici on affine les champs de textes pour séparer les signes, les fonctions etc...
pub fn phase_datomisation(ve:Vec<Atome>, bibliotheque : &BibliothequeCalculateur) -> Result<Vec<Atome>, String> {
    let mut r1 = Vec::new();

    for a in ve {
        match a {
            Atome::SousStructure(atomes) => r1.push(Atome::SousStructure(atomes)),
            Atome::TexteBrut(t) => {
                let mut rt = vec![Atome::TexteBrut(t)];

                // on parcours tous les signes
                for s in &bibliotheque.signes {
                    // on parcours notre liste temporaire, et on ajoute à une seconde liste temporaire chaque modif a apporter
                    let mut rtemp:Vec<Atome> = Vec::new();
                    for a in &rt {
                        match a {
                            Atome::Signe(signe) => {rtemp.push(Atome::Signe(signe.clone()))},
                            Atome::TexteBrut(tt) => {
                                rtemp.append(&mut separer_texte_et_signe(tt, s.symbole));
                            },
                            _ => return Err(String::from("Erreur, ce type d'atome ne peut pas exister à ce moment (2)")),
                        }
                    }
                    // notre liste temporaire prendre la valeur de la seconde lsite temporaire plus complete
                    rt = rtemp;
                }
                // on rajoute à la liste finale
                r1.append(&mut rt);
            },
            _ => return Err(String::from("Erreur, ce type d'atome ne peut pas exister à ce moment (1)")),
        }
    }
    
    // on refait une passe mais pour les fonctions
    let mut r2 = Vec::new();

    for a in &r1 {
        match a {
            Atome::TexteBrut(t) => {
                let mut fonction_trouvee = None;
                for f in &bibliotheque.fonctions {
                    if t.replace(" ", "") == f.nom {
                        fonction_trouvee = Some(f.nom.clone());
                        //r2.push(Atome::NomFonction(f.nom.clone()));
                    }
                    //else {r2.push(Atome::TexteBrut(t.clone()));}
                }

                if let Some(fnom) = fonction_trouvee {
                    r2.push(Atome::NomFonction(fnom));
                }
                else {
                    r2.push(Atome::TexteBrut(t.clone()));
                }
            },
            _ => r2.push(a.clone())
        }
    }

    Ok(r2)
}

fn separer_texte_et_signe(t:&String, s:char) -> Vec<Atome> {
    let mut r1 = Vec::new();
    let mut ttemp = String::new();

    for c in t.chars() {
        if c == s {
            if ttemp.len() > 0 {r1.push(Atome::TexteBrut(ttemp));ttemp=String::new();}
            r1.push(Atome::Signe(Signe::creer(s)))
        }
        else {
            ttemp.push(c);
        }
    }
    if ttemp.len() > 0 {r1.push(Atome::TexteBrut(ttemp));ttemp=String::new();}
    r1
}

fn enlever_espace(t:&String) -> String {
    let mut r = String::new();

    let mut zone_texte = false;
    let mut echappement = false;
    for c in t.chars() {
        if c == '"' {
            if !echappement && zone_texte {zone_texte = false;}
            if !zone_texte {zone_texte = true;}
        }

        if c!=' ' || zone_texte {
            r.push(c);
        }

        echappement = false;
        if c == '\\' {
            echappement = true;
        }
    }

    r
}