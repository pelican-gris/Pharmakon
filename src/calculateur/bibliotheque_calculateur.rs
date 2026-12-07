use std::collections::HashSet;

use super::signe::Signe;
use super::operateur::*;
use super::operateur_referencement::*;
use super::fonction::*;

// contient tous les operateurs et toutes les fonctions par ordre de priorité)

pub struct BibliothequeCalculateur {
    pub operateurs_referencements:Vec<OperateurReferencement>,
    pub operateurs:Vec<Operateur>,
    pub fonctions:Vec<Fonction>,
    pub signes:HashSet<Signe>,
    pub priorite_max:usize,
}

impl BibliothequeCalculateur {
    pub(crate) fn generer_base() -> Self {
        let mut r = Self { 
            operateurs_referencements: OperateurReferencement::basiques(), 
            operateurs: Operateur::basiques(), 
            fonctions: Fonction::basiques(),
            signes: HashSet::new(),
            priorite_max:0 };
        
        r.preparer();

        r
    }

    pub fn preparer(&mut self) {
        self.signes = self.signes();
        for op in &self.operateurs {
            self.priorite_max = self.priorite_max.max(op.priorite);
        }
    }

    fn signes(&self) -> HashSet<Signe> {
        let mut r = HashSet::new();
        
        for op in &self.operateurs_referencements {r.insert(op.signe.clone());}
        for op in &self.operateurs {r.insert(op.signe.clone());}

        r
    }

    pub fn est_signe(&self, c:char) -> bool {
        for s in &self.signes {if s.symbole == c {return true;}}
        false
    }
    
    pub(crate) fn action_op_ref(&self, signe: &Signe) -> Option<ActionReferencement> {
        for op in & self.operateurs_referencements {
            if &op.signe == signe {
                return Some(op.action.clone());
            }
        }
        None
    }
    
    pub(crate) fn fonctions(&self, nf: &String) -> Vec<&Fonction> {
        let mut r = Vec::new();
        for f in &self.fonctions {
            if &f.nom == nf {r.push(f);}
        }
        r
    }

    pub(crate) fn operateurs(&self, s: &Signe, priorite:usize) -> Vec<&Operateur> {
        let mut r = Vec::new();
        for o in &self.operateurs {
            if &o.signe == s && o.priorite == priorite {r.push(o);}
        }
        r
    }
}