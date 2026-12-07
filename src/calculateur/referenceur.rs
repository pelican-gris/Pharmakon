use super::calculateur::Calculateur;
use super::operateur_referencement::ActionReferencement;
use crate::calculateur::donnee_calc::TypeDonneeCalc;
use crate::corpus::corpus::Corpus;
use crate::corpus::donnee::unite::BibliothequeUnite;

use super::contexte::*;
use super::atomiseur::Atome;
use super::bibliotheque_calculateur::BibliothequeCalculateur;

pub fn referencer(atomises : Vec<Atome>, bibliotheque:&BibliothequeCalculateur, contexte:Contexte, corpus:&mut Corpus, calculateur:&mut Calculateur) -> Result<Vec<Atome>, String> {
    let mut r = Vec::new();

    let contexte_initial = contexte.clone();
    let mut contextes_locaux = vec![contexte.clone()];

    // ce que l'operateur précédent attends de la lecture d'un champ de reference
    // Constnat : on ne change pas le contexte
    // Enfant / Parent :: on regarde les liens
    let mut changement_contexte = ActionReferencement::Constant;
    for atome in atomises {
        match atome {
            Atome::SousStructure(atomes) => {
                if changement_contexte != ActionReferencement::Constant {return Err(String::from("Erreur : le changement de contexte vise une sous-structure"));}
                
                if contextes_locaux.len() == 1 && let Some(contexte_local) = contextes_locaux.get(0){
                    match referencer(atomes.clone(), bibliotheque, contexte_local.clone(), corpus, calculateur) {
                        Ok(ats) => {r.push(Atome::SousStructure(ats));},
                        Err(e) => {return Err(e);},
                    }
                }
                else if contextes_locaux.len() > 1 {
                    let mut ats_r = Vec::new();
                    for contexte_local in &contextes_locaux {
                        match referencer(atomes.clone(), bibliotheque, contexte_local.clone(), corpus, calculateur) {
                            Ok(ats) => {ats_r.push(Atome::SousStructure(ats));},
                            Err(e) => {return Err(e);},
                        }
                    }
                    r.push(Atome::Liste(ats_r));
                }
                else {
                    //return Err(String::from("Contexte local inexistant (1)"));
                    r.push(Atome::Liste(Vec::new()));
                }
                
                
            },
            Atome::Signe(signe) => {
                // on regarde si on est face à un operateur de référencement
                if let Some(action) = bibliotheque.action_op_ref(&signe) {
                    // pour les entites, il faut le nom du lien derriere
                    // mais pour les liens on attends rien vu qu'on sait directement qui est l'unique enfant/parent
                    
                    // si on est sur des entites, on attends le prochain
                    if let Ok(true) = est_contexte_dentite(&contextes_locaux) {
                        changement_contexte = action.clone();
                    }
                    // si on est sur un lien, on passe directement à l'enfant, adulte
                    if let Ok(false) = est_contexte_dentite(&contextes_locaux) {
                        match changer_contexte_sans_arg(&contextes_locaux, &action, corpus) {
                            Ok(cls) => contextes_locaux = cls,
                            Err(e) => return Err(e),
                        }
                    }
                    if let Err(e) = est_contexte_dentite(&contextes_locaux) {
                        return Err(e);
                    }
                    
                }
                // sinon on ajoute juste l'operateur
                else { 
                    r.push(Atome::Signe(signe));
                    // on revient au contexte initial
                    contextes_locaux = vec![contexte_initial.clone()]
                }
            },
            Atome::TexteBrut(t) => {
                // trois solutions :
                // -  soit on attends un changement de contexte (utilisation juste avant de ':' ou '?')
                // -  soit on fait référence à un champ dans le contexte
                // -  soit on est face à du texte/nombre "classique"

                if changement_contexte != ActionReferencement::Constant {
                    let contextes = changer_contexte_avec_arg(&contextes_locaux, &changement_contexte, t, corpus);
                    match contextes {
                        Ok(cs) => {contextes_locaux = cs;},
                        Err(e) => {return Err(e);},
                    }
                }

                //if changement_contexte == ActionReferencement::Constant
                else {
                    if contextes_locaux.len() == 1 && let Some(contexte_local) = contextes_locaux.get(0){
                        if let Some(reference) = reference(&contexte_local, t.clone(), corpus, calculateur) {
                            r.push(Atome::Reference(reference));
                        }
                        else {
                            // sinon c'est potentioellement juste un texte/nombre normal
                            if let Ok(f) = t.parse::<f32>() {
                                let id_ref = calculateur.ajouter_ref_nombre(f);
                                r.push(Atome::Reference(Reference{id:id_ref, type_donnee:TypeDonneeCalc::Nombre}));
                            }
                            else if est_texte(&t) {
                                let id_ref = calculateur.ajouter_ref_texte(t.clone());
                                r.push(Atome::Reference(Reference{id:id_ref, type_donnee:TypeDonneeCalc::Texte}));
                            }
                            else {
                                return Err(format!("Refrence non trouvé / texte mal-formaté : {}", t.clone()))
                            }
                        }
                    }
                    else if contextes_locaux.len() > 1 {
                        // on fait pareil mais dans une liste
                        let mut ats = Vec::new();
                        // normalement que des references (?)
                        for contexte_local in &contextes_locaux {
                            if let Some(reference) = reference(&contexte_local, t.clone(), corpus, calculateur) {
                                ats.push(Atome::Reference(reference));
                            }
                            else {
                                return Err(format!("Nous ne devrions y avoir qu'une ref a ce stade : {}", t.clone()));
                            }
                        }
                        r.push(Atome::Liste(ats));
                    }
                    else {
                        return Err(String::from("Contexte local inexistant (2)"));
                    }
                }
                // on ne cherche pas de changement de contexte apres ça
                changement_contexte = ActionReferencement::Constant;
            },
            Atome::NomFonction(f) => {r.push(Atome::NomFonction(f));},
            // normalement on ne doit pas en avoir
            Atome::Reference(_) => {return Err(String::from("Ce type d'atome ne doit pas exister à ce stade (3)"));},
            /*Atome::Nombre(_) => {return Err(String::from("Ce type d'atome ne doit pas exister à ce stade (4)"));},
            Atome::Texte(_) => {return Err(String::from("Ce type d'atome ne doit pas exister à ce stade (5)"));},*/
            Atome::Liste(_) => {return Err(String::from("Ce type d'atome ne doit pas exister à ce stade (6)"));},
        }
    }

    Ok(r)
}

fn est_contexte_dentite(contextes_locaux: &Vec<Contexte>) -> Result<bool, String> {
    let defini = false;
    // true si entite // false si lien
    let mut type_contexte = false;
    
    for cl in contextes_locaux {
        match cl {
            Contexte::Entite(_) => {
                if !defini {type_contexte = true;}
                if defini && !type_contexte {return Err(String::from("Contexte melangeant lien et entite"));}
            },
            Contexte::EntiteLien(_, _, _) => {
                if !defini {type_contexte = false;}
                if defini && type_contexte {return Err(String::from("Contexte melangeant lien et entite"));}
            },
        }
    }

    Ok(type_contexte)
}

fn est_texte(t: &String) -> bool {
    if !(t.starts_with('"') && t.ends_with('"')) {return false;}

    let mut echappement = false;

    // si on a un guillemet sans echappement dans le corps c'est le drame
    for c in t[1..t.len()-1].chars() {
        if c == '"' && !echappement {
            return false;
        }
        echappement = false;
        if c == '\\' {
            echappement = true;
        }
    }
    return true;
}