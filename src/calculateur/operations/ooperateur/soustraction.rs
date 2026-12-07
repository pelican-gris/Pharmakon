use crate::calculateur::domaine_validite::*;
use crate::calculateur::donnee_calc::DonneeCalc;
use crate::corpus::donnee::ddonnee::DDonnee;
use crate::corpus::donnee::unite::BibliothequeUnite;
use crate::corpus::donnee::Donnee;
use crate::calculateur::calculateur::Calculateur;


pub fn essayer_resoudre_soustraction(calc: &mut Calculateur, args: &Vec<usize>, res: &Vec<usize>, biblio_u:&BibliothequeUnite) {
    
    if args.len() == 2 && res.len() == 1 {
        if let Some(DonneeCalc::Simple(md_a,d_a)) = calc.acceder(args[0]) 
        && let Some(DonneeCalc::Simple(md_b,d_b)) = calc.acceder(args[1])
        &&  let Some(DonneeCalc::Simple(md_r,d_r)) = calc.acceder(res[0]) {
            // si on connait mieux les deux premiers que le resultat
            if d_a.validité().intersection(&d_b.validité()).contient_strictement(&d_r.validité()) {
                let domaine = d_a.validité().intersection(&d_b.validité()).droite(&d_r.validité());
                let od_r = d_a.sub(d_b, biblio_u, &domaine);

                if let Some(d_r) = od_r
                && let Some(DonneeCalc::Simple(md_r_mut,d_r_mut)) = calc.acceder_mut(res[0]) {
                    //md_r_mut.validité = d_validite;
                    d_r_mut.affiner(&d_r, biblio_u);
                }
            }
        }

        /*if let Some(DonneeCalc::Simple(md_a,Donnee::Date(d_a))) = calc.acceder(args[0]) 
        && let Some(DonneeCalc::Simple(md_b,Donnee::Date(d_b))) = calc.acceder(args[1])
        &&  let Some(DonneeCalc::Simple(md_r,Donnee::Nombre(d_r))) = calc.acceder(res[0]) {


            // si on connait mieux les deux premiers que le resultation
            if d_a.validité().intersection(&d_b.validité()).contient_strictement(&d_r.validité()) {
                let od_r = d_a.sub(d_b, biblio_u);
                let d_validite: VDomaine = d_a.validité().intersection(&d_b.validité());
                if let Some(d_r) = od_r
                && let Some(DonneeCalc::Simple(md_r_mut,Donnee::Nombre(d_r_mut))) = calc.acceder_mut(res[0]) {
                    //md_r_mut.validité = d_validite;
                    d_r_mut.affiner(d_r, biblio_u);
                }
            }
        }

        if let Some(DonneeCalc::Simple(md_a,Donnee::Nombre(d_a))) = calc.acceder(args[0]) 
        && let Some(DonneeCalc::Simple(md_b,Donnee::Nombre(d_b))) = calc.acceder(args[1])
        &&  let Some(DonneeCalc::Simple(md_r,Donnee::Nombre(d_r))) = calc.acceder(res[0]) {


            // si on connait mieux les deux premiers que le resultation
            if d_a.validité().intersection(&d_b.validité()).contient_strictement(&d_r.validité()) {
                let od_r = d_a.sub(d_b, biblio_u);
                let d_validite: VDomaine = d_a.validité().intersection(&d_b.validité());
                if let Some(d_r) = od_r
                && let Some(DonneeCalc::Simple(md_r_mut,Donnee::Nombre(d_r_mut))) = calc.acceder_mut(res[0]) {
                    //md_r_mut.validité = d_validite;
                    //*d_r_mut = d_r;
                    d_r_mut.affiner(d_r, biblio_u);
                }
            }
        }

        if let Some(DonneeCalc::Simple(md_a,Donnee::Courbe(d_a))) = calc.acceder(args[0]) 
        && let Some(DonneeCalc::Simple(md_b,Donnee::Courbe(d_b))) = calc.acceder(args[1])
        &&  let Some(DonneeCalc::Simple(md_r,Donnee::Courbe(d_r))) = calc.acceder(res[0]) {


            // si on connait mieux les deux premiers que le resultation
            if d_a.validité().intersection(&d_b.validité()).contient_strictement(&d_r.validité())
            && let VDomaine::Temporel(debut_calc, fin_calc) = d_a.validité().intersection(&d_b.validité()).droite(&d_r.validité()) {
                //println!("C");
                let od_r = d_a.sub(d_b, biblio_u,debut_calc, fin_calc);
                let d_validite: VDomaine = d_a.validité().intersection(&d_b.validité());
                if let Some(d_r) = od_r
                && let Some(DonneeCalc::Simple(md_r_mut,Donnee::Courbe(d_r_mut))) = calc.acceder_mut(res[0]) {
                    //md_r_mut.validité = d_validite;
                    d_r_mut.affiner(d_r, biblio_u);
                }
            }
        }*/*/
        
    }
}
