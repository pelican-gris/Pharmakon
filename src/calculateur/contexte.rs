use super::operateur_referencement::ActionReferencement;
use crate::calculateur::calculateur::Calculateur; 
use crate::calculateur::donnee_calc::TypeDonneeCalc;
use crate::corpus::donnee::Donnee;
use crate::corpus::donnee::unite::BibliothequeUnite;
use crate::corpus::entite::Entite;
use crate::corpus::modele::Modele;
use crate::corpus::{corpus::Corpus, registre::Registrable};
use crate::message::message::LAttributSelection;

/// le Contexte permet de savoir où l'utilisateur veut que l'on se situe lorsqu'il fait appel à un nom de champ dans une fonction. Des operateurs spéciaux (operteurs de référencements) permettent de modifier ce contexte au cours d'une formule.
#[derive(Clone)]
pub enum Contexte {
    Entite(usize),
    EntiteLien(usize, usize, usize)
}

/*impl Contexte {
    pub fn texte(&self) -> String {
        match self {
            Contexte::Entite(id) => id.to_string(),
            Contexte::EntiteLien(id_a, id_b, id_e) => format!("{} - {} - {}", id_a, id_b, id_e),
        }
    }
}*/

#[derive(Clone)]
pub struct Reference{
    pub id:usize, 
    pub type_donnee:TypeDonneeCalc,
}


impl Reference {
    pub fn texte(&self) -> String {
        match self {
            //Reference::Contexte(contexte) => String::from("#C")+&contexte.texte(),
            Reference{id,type_donnee} => format!("#{}[{}]", id, type_donnee),
        }
    }
}

fn reference_entite(e:&mut Entite, m:&Modele, t:String, calculateur:&mut Calculateur, biblio_u:&BibliothequeUnite) -> Option<Reference> {
    if let Some(ce) = e.acceder_attribut_mut(LAttributSelection::ParClef(t.clone())) {
        if let Some(id_ref) = ce.ref_calc() {
            return Some(Reference{id:id_ref, type_donnee:TypeDonneeCalc::Simple(ce.valeur().type_donnee())})
        }
        else {
            let id_ref = calculateur.ajouter_ref(ce.valeur().clone());
            ce.definir_ref_calc(id_ref);
            return Some(Reference{id:id_ref, type_donnee:TypeDonneeCalc::Simple(ce.valeur().type_donnee())})
        }
    }

    if let Some(ce) = m.champs().acceder_attribut(LAttributSelection::ParClef(t.clone())) {
        let mut cp = e.pont_champ_modele_calculateur.clone();
        cp.retain(|(id_c,_)| *id_c == ce.id);
        if let Some((_id_c, id_ref)) = cp.get(0) {
            return Some(Reference{id:*id_ref, type_donnee:TypeDonneeCalc::Simple(ce.type_valeur.clone())})
        }
        else {
            // comment transite les unités ici ?
            let id_ref = calculateur.ajouter_ref(Donnee::creer(ce.type_valeur.clone(), biblio_u, None));
            e.pont_champ_modele_calculateur.push((ce.id, id_ref));
            return Some(Reference{id:id_ref, type_donnee:TypeDonneeCalc::Simple(ce.type_valeur.clone())})
        }
    }
    None
}
pub fn reference(contexte:&Contexte, t:String, corpus:&mut Corpus, calculateur:&mut Calculateur) -> Option<Reference> {
    let biblio_u = &corpus.bibliotheque_unite.clone();
    match contexte {
        Contexte::Entite(id_e) => {
            if let Some(te) = corpus.entite(*id_e)
            && let Some(m) = corpus.modele(te.modele_id()){
                let mc = m.clone();
                if let Some(e) = corpus.entite_mut(*id_e) {
                    return reference_entite(e, &mc, t,  calculateur, biblio_u);
                }
            }
        },
        Contexte::EntiteLien(id_a, id_b, id_e) => {
            if let Some(va) = corpus.relations_entre_entites().attribut(*id_a, *id_b)
            && let Some(te) = va.get(id_e)
            && let Some(m) = corpus.modele(te.modele_id()) {
                let mc = m.clone();
                if let Some(va_mut) = corpus.relations_entre_entites_mut().attribut_mut(*id_a, *id_b)
                && let Some(e) = va_mut.get_mut(id_e) {
                    return reference_entite(e, &mc, t,  calculateur, biblio_u);
                }
            }
        },
    }
    None
}


pub fn changer_contexte_sans_arg(contextes_i:&Vec<Contexte>, action:&ActionReferencement, _corpus:&Corpus) -> Result<Vec<Contexte>, String> {
    let mut r = Vec::new();

    for cl in contextes_i {
        match cl {
            Contexte::Entite(_) => return Err(format!("On ne doit pas avoir d'entite dans cette liste de contexte...")),
            Contexte::EntiteLien(id_a, id_b, _id_e) => {
                match action {
                    ActionReferencement::Enfant => {r.push(Contexte::Entite(*id_b));},
                    ActionReferencement::Parent => {r.push(Contexte::Entite(*id_a));},
                    ActionReferencement::Constant => return Err(format!("On ne doit pas avoir ce type d'action ici...")),
                }
            },
        }
    }

    Ok(r)
}


pub fn changer_contexte_avec_arg(contextes_i:&Vec<Contexte>, action:&ActionReferencement, nom:String, corpus:&Corpus) -> Result<Vec<Contexte>, String> {
    // normalement le contexte ne peut donc être qu'une entite à ce stade
    let mut r = Vec::new();
    for contexte_i in contextes_i {
        match contexte_i {
            Contexte::EntiteLien(_, _, _) => {return Err(String::from("Erreur de changement de contexte (lien au lieu d'entite)"));},
            Contexte::Entite(id_e) => {
                match action {
                    ActionReferencement::Constant => {return Err(String::from("Erreur de strategie de changement de contexte"));},
                    ActionReferencement::Enfant => {
                        if let Some(e_connectees) = corpus.relations_entre_entites().connexions_directes_de(*id_e) {
                            for id_b in e_connectees {
                                if let Some(es_lien) = corpus.relations_entre_entites().attribut(*id_e, *id_b) {
                                    // a ce stade on etudie toutes les "entites" sous-jacente au lien
                                    for (id_el,e_l) in es_lien {
                                        if let Some(m) = corpus.modele(e_l.modele_id()) {
                                            if m.nom() == &nom {
                                                r.push(Contexte::EntiteLien(*id_e, *id_b, *id_el));
                                            }
                                        }
                                    }
                                }
                            }
                        }

                        
                    },
                    ActionReferencement::Parent => {
                        if let Some(e_connectees) = corpus.relations_entre_entites().connexions_indirectes_de(*id_e) {
                            for id_b in e_connectees {
                                if let Some(es_lien) = corpus.relations_entre_entites().attribut(*id_b, *id_e) {
                                    // a ce stade on etudie toutes les "entites" sous-jacente au lien
                                    for (id_el,e_l) in es_lien {
                                        if let Some(m) = corpus.modele(e_l.modele_id()) {
                                            if m.nom() == &nom {
                                                r.push(Contexte::EntiteLien(*id_b, *id_e, *id_el));
                                            }
                                        }
                                    }
                                }
                            }
                        }
                    },
                    
                }
            },
        }
    }
    Ok(r)
}