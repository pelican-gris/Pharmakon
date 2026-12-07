use crate::corpus::donnee::ddonnee::DDonnee;
use crate::corpus::donnee::unite::{BibliothequeUnite, PossedeUnite};
use crate::corpus::donnee::Donnee;
use crate::calculateur::{donnee_calc::DonneeCalc};
use crate::calculateur::domaine_validite::*;
use crate::calculateur::calculateur::Calculateur;

pub fn essayer_resoudre_division(calc: &mut Calculateur, args: &Vec<usize>, res: &Vec<usize>, biblio_u:&BibliothequeUnite) {
    if args.len() == 2 && res.len() == 1 {

        if let Some(DonneeCalc::Simple(md_a,Donnee::Courbe(d_a))) = calc.acceder(args[0]) 
        && let Some(DonneeCalc::Simple(_,Donnee::Nombre(d_b))) = calc.acceder(args[1])
        &&  let Some(DonneeCalc::Simple(_,Donnee::Courbe(d_r))) = calc.acceder(res[0]) {

            // si on connait les deux premiers
            if d_a.validité().intersection(&d_b.validité()).contient_strictement(&d_r.validité()) {
                let mdaid = md_a.id;
                
                let r = d_a.scalaire(d_b.inverse(biblio_u), biblio_u);

                //let d_validite: VDomaine = d_a.validité().intersection(&d_b.validité());

                if let Some(DonneeCalc::Simple(md_r_mut,Donnee::Courbe(d_r_mut))) = calc.acceder_mut(res[0]) {
                    d_r_mut.affiner(&Donnee::Courbe(r.clone()), biblio_u);
                }
            }
        }

        if let Some(DonneeCalc::Simple(md_a,Donnee::Courbe(d_a))) = calc.acceder(args[0]) 
        && let Some(DonneeCalc::Simple(md_b,Donnee::Courbe(d_b))) = calc.acceder(args[1])
        &&  let Some(DonneeCalc::Simple(md_r,Donnee::Courbe(d_r))) = calc.acceder(res[0]) {


            // si on connait mieux les deux premiers que le resultation
            if d_a.validité().intersection(&d_b.validité()).contient_strictement(&d_r.validité())
            && let VDomaine::Temporel(debut_calc, fin_calc) = d_a.validité().intersection(&d_b.validité()).droite(&d_r.validité()) {
                let od_r = d_a.div(d_b, biblio_u,debut_calc, fin_calc);
                //let d_validite: VDomaine = d_a.validité().intersection(&d_b.validité());
                if let Some(d_r) = od_r
                && let Some(DonneeCalc::Simple(md_r_mut,Donnee::Courbe(d_r_mut))) = calc.acceder_mut(res[0]) {
                    //md_r_mut.validité() = d_validite;
                    d_r_mut.affiner(&Donnee::Courbe(d_r), biblio_u);
                }
            }
        }
    }
}

pub fn essayer_egaliser_unite_division(calc: &mut Calculateur, args: &Vec<usize>, res: &Vec<usize>, biblio_u:&BibliothequeUnite) {
    if args.len() == 2 && res.len() == 1 {

        if let Some(DonneeCalc::Simple(_,Donnee::Nombre(d_a))) = calc.acceder(args[0]) 
        && let Some(DonneeCalc::Simple(_,Donnee::Nombre(d_b))) = calc.acceder(args[1])
        &&  let Some(DonneeCalc::Simple(_,Donnee::Nombre(d_r))) = calc.acceder(res[0]) {
            let u_a = d_a.unite().clone();
            let u_b = d_b.unite().clone();
            let u_r = d_r.unite().clone();

            if u_a.is_none() && !u_b.is_none() && !u_r.is_none() {
                if let Some(DonneeCalc::Simple(_,Donnee::Nombre(d_a_mut))) = calc.acceder_mut(args[0])
                && let Some(u_bv) = u_b && let Some(u_rv) = u_r  {
                    d_a_mut.changer_unite(u_rv.multiplier(&u_bv, biblio_u).0, biblio_u);
                }
            }

            else if !u_a.is_none() && u_b.is_none() && !u_r.is_none() {
                if let Some(DonneeCalc::Simple(_,Donnee::Nombre(d_b_mut))) = calc.acceder_mut(args[1])
                && let Some(u_av) = u_a && let Some(u_rv) = u_r  {
                    d_b_mut.changer_unite(u_av.multiplier(&u_rv.inverse(), biblio_u).0, biblio_u);
                }
            }

            else if !u_a.is_none() && !u_b.is_none() && u_r.is_none() {
                if let Some(DonneeCalc::Simple(_,Donnee::Nombre(d_r_mut))) = calc.acceder_mut(res[0]) 
                && let Some(u_av) = u_a && let Some(u_bv) = u_b {
                    d_r_mut.changer_unite(u_av.multiplier(&u_bv.inverse(), biblio_u).0, biblio_u);
                }
            }
        }

        if let Some(DonneeCalc::Simple(md_a,Donnee::Courbe(d_a))) = calc.acceder(args[0]) 
        && let Some(DonneeCalc::Simple(_,Donnee::Courbe(d_b))) = calc.acceder(args[1])
        &&  let Some(DonneeCalc::Simple(_,Donnee::Courbe(d_r))) = calc.acceder(res[0]) {
            let mdaid = md_a.id;
            let u_a = d_a.unite().clone();
            let u_b = d_b.unite().clone();
            let u_r = d_r.unite().clone();

            if u_a.is_none() && !u_b.is_none() && !u_r.is_none() {
                if let Some(DonneeCalc::Simple(_,Donnee::Courbe(d_a_mut))) = calc.acceder_mut(args[0])
                && let Some(u_bv) = u_b && let Some(u_rv) = u_r  {
                    d_a_mut.changer_unite(u_rv.multiplier(&u_bv, biblio_u).0, biblio_u);
                }
            }

            else if !u_a.is_none() && u_b.is_none() && !u_r.is_none() {
                if let Some(DonneeCalc::Simple(_,Donnee::Courbe(d_b_mut))) = calc.acceder_mut(args[1])
                && let Some(u_av) = u_a && let Some(u_rv) = u_r  {
                    d_b_mut.changer_unite(u_av.multiplier(&u_rv.inverse(), biblio_u).0, biblio_u);
                }
            }

            else if !u_a.is_none() && !u_b.is_none() && u_r.is_none() {
                if let Some(DonneeCalc::Simple(_,Donnee::Courbe(d_r_mut))) = calc.acceder_mut(res[0]) 
                && let Some(u_av) = u_a.clone() && let Some(u_bv) = u_b.clone() {
                    d_r_mut.changer_unite(u_av.multiplier(&u_bv.inverse(), biblio_u).0, biblio_u);
                }
            }
        }
    

        if let Some(DonneeCalc::Simple(md_a,Donnee::Courbe(d_a))) = calc.acceder(args[0]) 
        && let Some(DonneeCalc::Simple(_,Donnee::Nombre(d_b))) = calc.acceder(args[1])
        &&  let Some(DonneeCalc::Simple(_,Donnee::Courbe(d_r))) = calc.acceder(res[0]) {
            let mdaid = md_a.id;
            let u_a = d_a.unite().clone();
            let u_b = d_b.unite().clone();
            let u_r = d_r.unite().clone();

            if u_a.is_none() && !u_b.is_none() && !u_r.is_none() {
                if let Some(DonneeCalc::Simple(_,Donnee::Courbe(d_a_mut))) = calc.acceder_mut(args[0])
                && let Some(u_bv) = u_b && let Some(u_rv) = u_r  {
                    d_a_mut.changer_unite(u_rv.multiplier(&u_bv, biblio_u).0, biblio_u);
                }
            }

            else if !u_a.is_none() && u_b.is_none() && !u_r.is_none() {
                if let Some(DonneeCalc::Simple(_,Donnee::Nombre(d_b_mut))) = calc.acceder_mut(args[1])
                && let Some(u_av) = u_a && let Some(u_rv) = u_r  {
                    d_b_mut.changer_unite(u_av.multiplier(&u_rv.inverse(), biblio_u).0, biblio_u);
                }
            }

            else if !u_a.is_none() && !u_b.is_none() && u_r.is_none() {
                if let Some(DonneeCalc::Simple(_,Donnee::Courbe(d_r_mut))) = calc.acceder_mut(res[0]) 
                && let Some(u_av) = u_a.clone() && let Some(u_bv) = u_b.clone() {
                    d_r_mut.changer_unite(u_av.multiplier(&u_bv.inverse(), biblio_u).0, biblio_u);
                }
            }
        }
    }
}
