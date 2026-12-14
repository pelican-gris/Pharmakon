pub mod ofonction;
pub mod ooperateur;

use ooperateur::*;
use ofonction::*;
use crate::{calculateur::domaine_validite::VDomaine, corpus::donnee::unite::BibliothequeUnite};

use super::calculateur::Calculateur;



#[derive(Clone, Debug)]
pub enum Operation {
    Fonction(OFonction),
    Operateur(OOperateur),
}
impl Operation {
    pub(crate) fn essayer_resoudre(&self, calc: &mut Calculateur, args: &Vec<usize>, res: &Vec<usize>, biblio_u:&BibliothequeUnite, domaine_max:&VDomaine, pas:i64) {
        match self {
            Operation::Fonction(operation_fonction) => operation_fonction.essayer_resoudre(calc, args, res, biblio_u, domaine_max, pas),
            Operation::Operateur(operation_operateur) => operation_operateur.essayer_resoudre(calc, args, res, biblio_u),
        }
    }

    pub(crate) fn essayer_egaliser_unite(&self, calc: &mut Calculateur, args: &Vec<usize>, res: &Vec<usize>, biblio_u:&BibliothequeUnite, domaine_max:&VDomaine, pas:i64) {
        match self {
            Operation::Fonction(operation_fonction) => operation_fonction.essayer_egaliser_unite(calc, args, res, biblio_u, domaine_max, pas),
            Operation::Operateur(operation_operateur) => operation_operateur.essayer_egaliser_unite(calc, args, res, biblio_u),
        }
    }
}






/*#[derive(Clone)]
pub enum OperationOpAddition {
    RefNRefN,
    RefNNombre,
    NombreNombre,
    NombreRefN,
}

#[derive(Clone)]
pub enum OperationOpSoustraction {
    RefNRefN,
    RefNNombre,
    NombreNombre,
    NombreRefN,
    DateDate,
}

#[derive(Clone)]
pub enum OperationOpMultiplication {
    RefNRefN,
    RefNNombre,
    NombreNombre,
    NombreRefN,
}

#[derive(Clone)]
pub enum OperationOpEgalite {
    RefNRefN,
    RefNNombre,
    NombreNombre,
    NombreRefN,
}*/

