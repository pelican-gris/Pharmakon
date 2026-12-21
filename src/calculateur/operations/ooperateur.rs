mod addition;
mod soustraction;
mod multiplication;
pub(super) mod egalite;
mod division;

use addition::*;
use soustraction::*;
use multiplication::*;
use egalite::*;
use division::*;

use crate::{calculateur::{calculateur::Calculateur, egalite::egalite_unite::essayer_egaliser_unite_tous_egaux}, corpus::donnee::unite::BibliothequeUnite};

#[derive(Clone, Debug)]
pub enum OOperateur {
    Addition,
    Soustraction,
    Multiplication,
    Division,
    Egalite,
}

impl OOperateur {
    pub(crate) fn essayer_resoudre(&self, calc: &mut Calculateur, args: &Vec<usize>, res: &Vec<usize>, biblio_u:&BibliothequeUnite) {
        match self {
            OOperateur::Addition => essayer_resoudre_addition(calc, args, res, biblio_u),
            OOperateur::Soustraction => essayer_resoudre_soustraction(calc, args, res, biblio_u),
            OOperateur::Multiplication => essayer_resoudre_multiplication(calc, args, res, biblio_u),
            OOperateur::Division => essayer_resoudre_division(calc, args, res, biblio_u),
            OOperateur::Egalite => essayer_resoudre_egalite(calc, args, res, biblio_u),
            
        }
    }

    pub(crate) fn essayer_egaliser_unite(&self, calc: &mut Calculateur, args: &Vec<usize>, res: &Vec<usize>, biblio_u:&BibliothequeUnite) {
        match self {
            OOperateur::Addition => essayer_egaliser_unite_tous_egaux(calc, args, res, biblio_u),
            OOperateur::Soustraction => essayer_egaliser_unite_soustraction(calc, args, res, biblio_u),
            OOperateur::Multiplication => essayer_egaliser_unite_multiplication(calc, args, res, biblio_u),
            OOperateur::Division => essayer_egaliser_unite_division(calc, args, res, biblio_u),
            OOperateur::Egalite => essayer_egaliser_unite_tous_egaux(calc, args, res, biblio_u),
        }
    }
}

