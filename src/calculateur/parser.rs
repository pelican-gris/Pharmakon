use super::bibliotheque_calculateur::BibliothequeCalculateur;
use super::referenceur::referencer;
use super::contexte::*;
use super::atomiseur::*;
use super::calculateur::*;

use crate::calculateur::domaine_validite::VDomaine;
use crate::corpus::donnee::ddate::DDate;
use crate::corpus::donnee::unite::BibliothequeUnite;
use crate::corpus::{corpus::Corpus, formule::Formule};

// ici on lit un corpus, identifie les formules et renvoie un calculateur
/// generer_calculateur est la fonction d'entrée pour lancer la création d'un Calculateur resolu.
pub fn generer_calculateur(corpus:&mut Corpus) -> Calculateur {
    let mut calculateur = Calculateur::creer();

    println!("parsing ...");
    let bibliotheque = BibliothequeCalculateur::generer_base();

    corpus.initialiser_reference_calculateur();
    // on recupere toutes les formules et leur contexte
    let formules:Vec<(Formule, Contexte)> = corpus.formules();

    // on les analyses une à une
    // 1. atomisation
    // 2. referencement
    // 3. creation des relations
    for (formule, contexte) in formules {
        println!("---------");

        let atomisation = atomiser(formule.formule(), &bibliotheque);

        println!("formule : {}", formule.formule());
        match atomisation.clone() {
            Ok(v) => {
                for a in v {
                    print!("{} ", a.texte());
                }
                println!();
            },
            Err(e) => println!("Erreur : {}", e),
        }

        // maintenant on crée les références
        if let Ok(atomes) = atomisation {
            let atomes_references = referencer(atomes, &bibliotheque, contexte, corpus, &mut calculateur);
            
            match atomes_references.clone() {
                Ok(v) => {
                    for a in &v {
                        print!("{} ", a.texte());
                    }
                    println!();

                    
                    let resultat = calculateur.integrer_atomes(v, &bibliotheque, corpus);
                    
                    // normalement le resultat est vide à ce stade si on est sur ... = ... mais techniquemen t, ça pourrait etre autre-chose
                    match resultat {
                        Ok(_refs) => {
                            
                        },
                        Err(e) => println!("Erreur : {}", e),
                    }
                },
                Err(e) => println!("Erreur : {}", e),
            }
        }
    }

    calculateur
}

pub async fn calculer_calculateur(mut calculateur:Calculateur,date_debut:Option<DDate>, date_fin:Option<DDate>,pas:Option<i64>, bibliotheque_unite:BibliothequeUnite) -> Calculateur{
    if let Some(d_ts) = date_debut
    && let Some(f_ts) = date_fin{
        let vd = VDomaine::Temporel(d_ts.en_nombre(), f_ts.en_nombre());
        if let Some(pas) = pas {
            calculateur.calculer(&bibliotheque_unite, &vd, pas);
        }
        else {
            calculateur.calculer(&bibliotheque_unite, &vd, 10000);
        }
    }
    else {
        calculateur.calculer(&bibliotheque_unite, &VDomaine::Univers, 10000);
    }

    calculateur
}