use crate::calculateur::donnee_calc::DonneeCalc;
use crate::corpus::donnee::ddonnee::DDonnee;
use crate::corpus::donnee::unite::BibliothequeUnite;
use crate::calculateur::calculateur::Calculateur;

pub fn essayer_resoudre_addition(calc: &mut Calculateur, args: &Vec<usize>, res: &Vec<usize>, biblio_u:&BibliothequeUnite) {
    if args.len() == 2 && res.len() == 1 {
        if let Some(DonneeCalc::Simple(_,d_a)) = calc.acceder(args[0]) 
        && let Some(DonneeCalc::Simple(_,d_b)) = calc.acceder(args[1])
        &&  let Some(DonneeCalc::Simple(_,d_r)) = calc.acceder(res[0]) {
            // si on connait mieux les deux premiers que le resultat
            if d_a.validité().intersection(&d_b.validité()).contient_strictement(&d_r.validité()) {
                let domaine = d_a.validité().intersection(&d_b.validité()).droite(&d_r.validité());
                let od_r = d_a.add(d_b, biblio_u, &domaine);

                if let Some(d_r) = od_r
                && let Some(DonneeCalc::Simple(_,d_r_mut)) = calc.acceder_mut(res[0]) {
                    //md_r_mut.validité = d_validite;
                    d_r_mut.affiner(&d_r, biblio_u);
                }
            }
        }
    }
}
