mod ofsomme;
mod ofintegrale;
mod oretard;

use ofintegrale::*;
use ofsomme::*;
use oretard::*;
use crate::{calculateur::{calculateur::Calculateur, domaine_validite::VDomaine, egalite::egalite_unite::essayer_egaliser_unite_tous_egaux}, corpus::donnee::unite::BibliothequeUnite};

#[derive(Clone, Debug)]
pub enum OFonction{
    Somme,
    Int,
    Retard,
}


impl OFonction {
    pub(crate) fn essayer_resoudre(&self, calc: &mut Calculateur, args: &Vec<usize>, res: &Vec<usize>, biblio_u:&BibliothequeUnite, domaine_max:&VDomaine, pas:i64) {
        match self {
            OFonction::Somme => essayer_resoudre_somme(calc, args, res, biblio_u),
            OFonction::Int => essayer_resoudre_integrale(calc, args, res, biblio_u, domaine_max, pas),
            OFonction::Retard => essayer_resoudre_retard(calc, args, res, biblio_u, domaine_max, pas),
        }
    }

    pub(crate) fn essayer_egaliser_unite(&self, calc: &mut Calculateur, args: &Vec<usize>, res: &Vec<usize>, biblio_u:&BibliothequeUnite, domaine_max:&VDomaine, pas:i64) {
        match self {
            OFonction::Somme => essayer_egaliser_fsomme(calc, args, res, biblio_u),
            OFonction::Int => essayer_egaliser_fintegrale(calc, args, res, biblio_u, domaine_max, pas),
            OFonction::Retard => essayer_egaliser_unite_tous_egaux(calc, args, res, biblio_u),
        }
    }
}