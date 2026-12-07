use crate::corpus::donnee::Donnee;
use crate::calculateur::donnee_calc::DonneeCalc;
use crate::calculateur::domaine_validite::*;
use crate::calculateur::calculateur::Calculateur;
use crate::corpus::donnee::ddonnee::DDonnee;
use crate::corpus::donnee::unite::BibliothequeUnite;

pub fn essayer_resoudre_egalite(calc: &mut Calculateur, args: &Vec<usize>, res: &Vec<usize>, biblio_u:&BibliothequeUnite) {
        if args.len() == 2 && res.len() == 0 {

        // egalite de nombre
        if let Some(DonneeCalc::Simple(md_a,Donnee::Nombre(n_a))) = calc.acceder(args[0]) 
        && let Some(DonneeCalc::Simple(md_b,Donnee::Nombre(n_b))) = calc.acceder(args[1]){

            // si on connait mieux le premier
            if n_a.validité().contient_strictement(&n_b.validité()) {
                
                
                let nac = n_a.clone();
                let valid_a_c = n_a.validité().clone();
                if let Some(DonneeCalc::Simple(md_b_mut,Donnee::Nombre(n_b_mut))) = calc.acceder_mut(args[1]) {
                    n_b_mut.affiner(nac, biblio_u);
                    //md_b_mut.validité = valid_a_c;
                }
            }

            // si on connait mieux le second
            else if n_b.validité().contient_strictement(&n_a.validité()) {
                let nbc = n_b.clone();
                let valid_b_c = n_b.validité().clone();
                if let Some(DonneeCalc::Simple(md_a_mut,Donnee::Nombre(n_a_mut))) = calc.acceder_mut(args[0]) {
                    n_a_mut.affiner(nbc, biblio_u);
                    //md_a_mut.validité = valid_b_c;
                }
            }
        }


        // cegalite de courbe
        if let Some(DonneeCalc::Simple(md_a,Donnee::Courbe(n_a))) = calc.acceder(args[0]) 
        && let Some(DonneeCalc::Simple(md_b,Donnee::Courbe(n_b))) = calc.acceder(args[1]){
            
            //println!("--\ncalcul d egalite de {} et {}", md_a.id, md_b.id);
            //println!("{:?} - {:?}", n_a.validité(), n_b.validité());
            
            
            // si on connait mieux le premier
            if n_a.validité().contient_strictement(&n_b.validité()) {
                
                /*if let VDomaine::Temporel(vd_start, vd_end) = n_a.validité() {
                    println!("validite : {} - {}", vd_start, vd_end);
                }*/

                let nac = n_a.clone();
                let valid_a_c = n_a.validité().clone();
                if let Some(DonneeCalc::Simple(md_b_mut,Donnee::Courbe(n_b_mut))) = calc.acceder_mut(args[1]) {
                    n_b_mut.affiner(&Donnee::Courbe(nac), biblio_u);
                    //md_b_mut.validité = valid_a_c;
                }
            }

            // si on connait mieux le second
            else if n_b.validité().contient_strictement(&n_a.validité()) {
                
                /*if let VDomaine::Temporel(vd_start, vd_end) = n_b.validité() {
                    println!("validite : {} - {}", vd_start, vd_end);
                }*/

                let nbc = n_b.clone();
                let valid_b_c = n_b.validité().clone();
                if let Some(DonneeCalc::Simple(md_a_mut,Donnee::Courbe(n_a_mut))) = calc.acceder_mut(args[0]) {
                    //println!("cas 2 : {}", nbc.enregistrement().len());
                    n_a_mut.affiner(&Donnee::Courbe(nbc), biblio_u);
                    //md_a_mut.validité = valid_b_c;
                }
            }

            //println!("--");
        }
        
    }
}