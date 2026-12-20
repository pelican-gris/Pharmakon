use std::collections::BTreeMap;

use crate::corpus::corpus::Corpus;
use crate::corpus::donnee::BlocDonnee;
use crate::corpus::donnee::donneebrut::DonneeBrut;


use super::donnee_calc::TypeDonneeCalc;
use super::donnee_calc::DonneeCalc;
use super::operations::*;

// ici le calculateur tel que retransmis à l'application
/// un calculateur stock des données sous un format de maniere à ce que l'interface peut aller piocher dedans (pont fait via champentite). Il possede un ensemble de fonctions pour résoudre au mieux les relations entre données.
#[derive(Clone, Debug)]
pub struct Calculateur {
    id_maitre:usize,
    donnees_calc:BTreeMap<usize, DonneeCalc>,
    // l'operation, les arguments, les resultats
    relations:Vec<(Operation, Vec<usize>, Vec<usize>)>,
}

impl Calculateur {
    pub fn creer() -> Self {
        Self{id_maitre:0, donnees_calc:BTreeMap::new(), relations:Vec::new()}
    }
    pub fn ajouter_ref(&mut self, d : BlocDonnee) -> usize {
        self.id_maitre+=1;
        self.donnees_calc.insert(self.id_maitre, DonneeCalc::depuis(d, self.id_maitre));
        self.id_maitre
    }
    
    pub(crate) fn ajouter_ref_nombre(&mut self, f: f32) -> usize {
        self.id_maitre+=1;
        self.donnees_calc.insert(self.id_maitre, DonneeCalc::depuis_nombre(f, self.id_maitre));
        self.id_maitre
    }

    pub(crate) fn ajouter_ref_texte(&mut self, t:String) -> usize {
        self.id_maitre+=1;
        self.donnees_calc.insert(self.id_maitre, DonneeCalc::depuis_texte(t, self.id_maitre));
        self.id_maitre
    }

    pub(crate) fn ajouter_ref_liste(&mut self, l:Vec<usize>) -> usize {
        self.id_maitre+=1;
        self.donnees_calc.insert(self.id_maitre, DonneeCalc::depuis_liste(l, self.id_maitre));
        self.id_maitre
    }

    pub(crate) fn ajouter_operation(&mut self, operation: Operation, args_op: Vec<usize>, resultats: Vec<TypeDonneeCalc>, corpus:&Corpus) -> Result<Vec<usize>, String> {
        let mut r = Vec::new();

        for resultat in resultats {
            self.id_maitre+=1;
            if let TypeDonneeCalc::Liste(_k) = resultat {
                panic!("il faut gerer les fonctions rendant des listes. un peu plus complexe car il faut dans un premier temps generer tous les ids de sorties puis integrer le bail");
            }
            
            // on rajoute toutes les variables de resultats
            match DonneeCalc::depuis_type(resultat, self.id_maitre, corpus, None) {
                Ok(dc) => {
                    //1println!("{}",&dc.metadonnees().calculé);
                    self.donnees_calc.insert(self.id_maitre, dc);
                },
                Err(e) => {return Err(e);},
            }
            r.push(self.id_maitre);
        }
       
        // on ajoute la relation
        self.relations.push((operation, args_op, r.clone()));

        // on rend le résultat
        Ok(r)
    }
    
    pub(crate) fn acceder(&self, rc: usize) -> Option<&DonneeCalc> {
        self.donnees_calc.get(&rc)
    }

    pub(crate) fn acceder_mut(&mut self, rc: usize) -> Option<&mut DonneeCalc> {
        self.donnees_calc.get_mut(&rc)
    }

    pub fn donnees_calc(&self) -> &BTreeMap<usize, DonneeCalc> {
        &self.donnees_calc
    }

    pub fn relations(&self) -> &Vec<(Operation, Vec<usize>, Vec<usize>)> {
        &self.relations
    }
}