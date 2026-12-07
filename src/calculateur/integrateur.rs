use crate::calculateur::donnee_calc::TypeDonneeCalc;
use crate::calculateur::signe;
use crate::corpus::corpus::Corpus;

use super::bibliotheque_calculateur::BibliothequeCalculateur;
use super::contexte::Reference;
use super::calculateur::Calculateur;
use super::atomiseur::Atome;

impl Calculateur {
    pub fn integrer_atomes(&mut self, atomes:Vec<Atome>, bibliotheque:&BibliothequeCalculateur, corpus:&Corpus) -> Result<Vec<Reference>, String> {
        // on gere en priorité les listes et sous-structures que l'on transforme en ref
        let atomes_s1 = self.transformer_listes_et_sous_structures(atomes, bibliotheque, corpus);

        // puis on gere les fonctions
        match atomes_s1 {
            Ok(as1) => {
                let atomes_s2 = self.transformer_fonctions(as1, bibliotheque, corpus);
                // et enfin les operateurs
                match atomes_s2 {
                    Ok(as2) => {
                        let atomes_s3 = self.transformer_operateurs(as2, bibliotheque, corpus);
                        
                        match atomes_s3 {
                            Ok(as3) => {
                                // à ce stade il ne doit y avoir que des références
                                let mut atomes_s4 = Vec::new();
                                for atome in &as3 {
                                    if let Atome::Reference(r) = atome {
                                        atomes_s4.push(r.clone());
                                    }
                                    else {
                                        for a2 in &as3 {
                                            print!("{} ", a2.texte());
                                        }
                                        println!();
                                        return Err(format!("erreur, tout n'est pas des références in fine... : {}", atome.texte()));
                                    }
                                }
                                return Ok(atomes_s4);

                            },
                            Err(e) => {return Err(e);},
                        }

                        
                    },
                    Err(e) => {return Err(e);},
                }
            },
            Err(e) => {return Err(e);},
        }
    }

    fn transformer_fonctions(&mut self, atomes: Vec<Atome>, bibliotheque:&BibliothequeCalculateur, corpus:&Corpus) -> Result<Vec<Atome>, String> {
        for i in 0..atomes.len() {
            if let Some(Atome::NomFonction(nf)) = atomes.get(i) {
                for f in bibliotheque.fonctions(nf){
                    if atomes.len() - 1 - i >= f.args.len() {
                        let mut ok = true;
                        let mut args_op = Vec::new();
                        for j in 0..f.args.len() {
                            if let Some(Atome::Reference(r)) = atomes.get(i+j+1)
                            && f.args[j] == r.type_donnee {
                                args_op.push(r.id);
                            }
                            else {
                                ok = false;
                                break;
                            }
                        }
                        if ok {
                            match self.ajouter_operation(f.operation.clone(), args_op, f.resultats.clone(), corpus) {
                                Ok(resultats) => {
                                    let mut atomes_locaux = atomes.clone();
                                    // on supprime tous les éléments et on les remplacent par le resultat
                                    // ici on a bien +1 suppression
                                    for _j in 0..f.args.len()+1 {
                                        atomes_locaux.remove(i);
                                    }
                                    // puis on insere les resultats
                                    for j in 0..f.resultats.len() {
                                        atomes_locaux.insert(i+j, Atome::Reference(Reference{id:resultats[j], type_donnee:f.resultats[j].clone()}));
                                    }

                                    // et on renvoie une nouvelle passe du schmilblick sans plus d'effort
                                    return self.transformer_fonctions(atomes_locaux, bibliotheque, corpus);
                                },
                                Err(e) => {return Err(e);},
                            }
                        }
                    }
                }
            }
        }

        // si plus de fonction en stock, on renvoie juste le bail
        Ok(atomes)
        
    }

    fn transformer_operateurs(&mut self, atomes: Vec<Atome>, bibliotheque:&BibliothequeCalculateur, corpus:&Corpus) -> Result<Vec<Atome>, String> {
        for priorite in 0..bibliotheque.priorite_max+1 {
            //println!("priorite : {}", priorite);
            // on scan de gauche à droite
            for i in 0..atomes.len()  {
                if let Some(Atome::Signe(s)) = atomes.get(i){
                    
                    for o in bibliotheque.operateurs(s, priorite){
                        if i >= o.gauche.len() && atomes.len() - 1 - i >= o.droite.len() {
                            let mut ok = true;
                            let mut args_op = Vec::new();
                            // les args à gauches
                            for j in 0..o.gauche.len() {
                                if let Some(Atome::Reference(r)) = atomes.get(i-o.gauche.len()+j)
                                && o.gauche[j] == r.type_donnee {
                                    args_op.push(r.id);
                                }
                                else {
                                    ok = false;
                                    break;
                                }
                            }
                            // les args à droites
                            for j in 0..o.droite.len() {
                                if let Some(Atome::Reference(r)) = atomes.get(i+j+1)
                                && o.droite[j] == r.type_donnee {
                                    args_op.push(r.id);
                                }
                                else {
                                    ok = false;
                                    break;
                                }
                            }

                            // si tout colle
                            if ok {


                                match self.ajouter_operation(o.operation.clone(), args_op, o.resultats.clone(), corpus) {
                                    Ok(resultats) => {
                                        let mut atomes_locaux = atomes.clone();
                                        // on supprime tous les éléments et on les remplacent par le resultat
                                        // ici on a bien +1 suppression
                                        for _j in 0..o.gauche.len()+o.droite.len()+1 {
                                            atomes_locaux.remove(i.saturating_sub(o.gauche.len()));
                                        }
                                        // puis on insere les resultats
                                        for j in 0..o.resultats.len() {
                                            atomes_locaux.insert(i.saturating_sub(o.gauche.len())+j, Atome::Reference(Reference{id:resultats[j], type_donnee:o.resultats[j].clone()}));
                                        }

                                        /*println!("simplification : ");
                                            for a in &atomes_locaux {
                                            print!("{} ", a.texte());
                                        }
                                        println!();*/

                                        // et on renvoie une nouvelle passe du schmilblick sans plus d'effort
                                        return self.transformer_operateurs(atomes_locaux, bibliotheque, corpus);
                                    },
                                    Err(e) => {return Err(e);},
                                }
                            }
                        }
                    }
                }
            }
        }

        // si plus de fonction en stock, on renvoie juste le bail
        Ok(atomes)
    }

    fn transformer_listes_et_sous_structures(&mut self, atomes: Vec<Atome>, bibliotheque:&BibliothequeCalculateur, corpus:&Corpus) -> Result<Vec<Atome>, String> {
        let mut r = Vec::new();
        for atome in atomes {
            match atome {
                Atome::SousStructure(atomes_ss) => {
                    match self.integrer_atomes(atomes_ss, bibliotheque, corpus) {
                        Ok(ats) => {
                            r.append(&mut ats.into_iter().map(|a| Atome::Reference(a)).collect::<Vec<Atome>>());
                        },
                        Err(e) => {return Err(e);},
                    }
                } 
                Atome::Liste(atomes_l) => {
                    // en gros on crée autant de liste que chaque element renvoi
                    let mut lrs= Vec::new();

                    let mut taille = 0;
                    let mut type_donnee = TypeDonneeCalc::Vide;
                    let defini = false;
                    for a_l in atomes_l {
                        let rrefs = self.integrer_atomes(vec![a_l], bibliotheque, corpus);
                        match rrefs {
                            Ok(refs) => {
                                if let Some(td) = type_donnee_de_vec(&refs) {
                                    if !defini {taille = refs.len();type_donnee = td.clone();}
                                    if defini && (taille != refs.len() || td != type_donnee) {return Err(format!("La liste contient des elements inhomogene (1)"))}
                                    lrs.push(refs);
                                }
                                else {
                                    return Err(format!("La liste contient des elements inhomogene (2)"));
                                }
                            },
                            Err(e) => return Err(e),
                        }
                    }
                    // maintenant on lit le tableau dans "l'autre" direction pour créer les listes "verticales"
                    for i in 0..taille {
                        let mut liste = Vec::new();
                        for vs in &lrs {liste.push(vs[i].id);}
                        let id = self.ajouter_ref_liste(liste);
                        r.push(Atome::Reference(Reference{id, type_donnee:TypeDonneeCalc::Liste(Box::new(type_donnee.clone()))}));
                    }
                },
                _ => {r.push(atome);}
            }
        }
        Ok(r)
    }
    

}

fn type_donnee_de_vec(refs: &Vec<Reference>) -> Option<TypeDonneeCalc> {
    let defini = false;
    let mut type_donnee = TypeDonneeCalc::Vide;

    for r in refs {
        if !defini {type_donnee = r.type_donnee.clone();}
        if defini && type_donnee != r.type_donnee {return None;}
    }

    Some(type_donnee)
}

