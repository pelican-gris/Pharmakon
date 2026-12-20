use crate::corpus::donnee::ddonnee::DDonneeBrut;
use crate::corpus::donnee::donneebrut::DonneeBrut;
use crate::corpus::donnee::unite::{BibliothequeUnite, PossedeUnite};

use crate::calculateur::{donnee_calc::DonneeCalc};
use crate::calculateur::domaine_validite::*;
use crate::calculateur::calculateur::Calculateur;

pub fn essayer_resoudre_division(calc: &mut Calculateur, args: &Vec<usize>, res: &Vec<usize>, biblio_u:&BibliothequeUnite) {
    if args.len() == 2 && res.len() == 1 {
        if args.len() == 2 && res.len() == 1 {
            if let Some(DonneeCalc::Simple(_,d_a)) = calc.acceder(args[0]) 
            && let Some(DonneeCalc::Simple(_,d_b)) = calc.acceder(args[1])
            &&  let Some(DonneeCalc::Simple(_,d_r)) = calc.acceder(res[0]) {
                // si on connait mieux les deux premiers que le resultat
                if d_a.validité().intersection(&d_b.validité()).contient_strictement(&d_r.validité()) {
                    let domaine = d_a.validité().intersection(&d_b.validité()).droite(&d_r.validité());
                    let od_r = d_a.div(d_b, biblio_u, &domaine);
                    if let Some(d_r) = od_r
                    && let Some(DonneeCalc::Simple(_,d_r_mut)) = calc.acceder_mut(res[0]) {
                        d_r_mut.affiner(&d_r, biblio_u);
                    }
                }
            }
        }
    }
}

pub fn essayer_egaliser_unite_division(calc: &mut Calculateur, args: &Vec<usize>, res: &Vec<usize>, biblio_u:&BibliothequeUnite) {
    if args.len() == 2 && res.len() == 1 {

        if let Some(DonneeCalc::Simple(_,db_a)) = calc.acceder(args[0]) 
        && let Some(DonneeCalc::Simple(_,db_b)) = calc.acceder(args[1])
        &&  let Some(DonneeCalc::Simple(_,db_r)) = calc.acceder(res[0]) {
            let u_a = db_a.unite().contenu().clone();
            let u_b = db_b.unite().contenu().clone();
            let u_r = db_r.unite().contenu().clone();

            if u_a.is_none() && !u_b.is_none() && !u_r.is_none() {
                if let Some(DonneeCalc::Simple(_,db_a_mut)) = calc.acceder_mut(args[0])
                && let Some(u_bv) = u_b && let Some(u_rv) = u_r  {
                    db_a_mut.changer_unite(u_rv.multiplier(&u_bv, biblio_u).0, biblio_u);
                }
            }
            else if !u_a.is_none() && u_b.is_none() && !u_r.is_none() {
                if let Some(DonneeCalc::Simple(_,db_b_mut)) = calc.acceder_mut(args[1])
                && let Some(u_av) = u_a && let Some(u_rv) = u_r  {
                    db_b_mut.changer_unite(u_av.multiplier(&u_rv.inverse(), biblio_u).0, biblio_u);
                }
            }
            else if !u_a.is_none() && !u_b.is_none() && u_r.is_none() {
                if let Some(DonneeCalc::Simple(_,db_r_mut)) = calc.acceder_mut(res[0])
                && let Some(u_bv) = u_b && let Some(u_av) = u_a  {
                    db_r_mut.changer_unite(u_av.multiplier(&u_bv.inverse(), biblio_u).0, biblio_u);
                }
            }
        }
    }
}
