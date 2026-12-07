use crate::corpus::donnee::dcourbe::DCourbe;
use crate::corpus::donnee::ddonnee::DDonnee;
use crate::corpus::donnee::unite::BibliothequeUnite;
use crate::corpus::donnee::Donnee;
use crate::calculateur::donnee_calc::DonneeCalc;
use crate::calculateur::domaine_validite::*;
use crate::calculateur::calculateur::Calculateur;

pub fn essayer_resoudre_retard(calc: &mut Calculateur, args: &Vec<usize>, res: &Vec<usize>, biblio_u:&BibliothequeUnite, domaine_max:&VDomaine, pas: i64) {
    if args.len() == 1 && res.len() == 1 {
        if let Some(DonneeCalc::Simple(md_a,Donnee::Courbe(c_a))) = calc.acceder(args[0]) 
        &&  let Some(DonneeCalc::Simple(md_r,Donnee::Courbe(c_r))) = calc.acceder(res[0]) {
            //println!("a");
            let d_validite = c_a.validité().deplacer(pas).intersection(domaine_max);

            if d_validite.contient_strictement(&c_r.validité()) {
                //println!("b");
                if let VDomaine::Temporel(debut, fin) = d_validite {
                    let avance = c_a.avance(debut-pas, fin-pas, pas, biblio_u);
                    if let Some(DonneeCalc::Simple(md_r_mut,Donnee::Courbe(d_r_mut))) = calc.acceder_mut(res[0]) {
                        
                        //md_r_mut.validité = d_validite;
                        //println!("V : {:?}",md_r_mut.validité);
                        d_r_mut.affiner(&Donnee::Courbe(avance), biblio_u);
                    }
                }
            } 
        }
        
        
    }
}