
use crate::calculateur::donnee_calc::DonneeCalc;
use crate::calculateur::calculateur::Calculateur;
use crate::corpus::donnee::ddonnee::DDonneeBrut;
use crate::corpus::donnee::unite::BibliothequeUnite;

pub fn essayer_resoudre_egalite(calc: &mut Calculateur, args: &Vec<usize>, res: &Vec<usize>, biblio_u:&BibliothequeUnite) {
        if args.len() == 2 && res.len() == 0 {

        if let Some(DonneeCalc::Simple(_md_a,db_a)) = calc.acceder(args[0]) 
        && let Some(DonneeCalc::Simple(_md_b,db_b)) = calc.acceder(args[1]){
            if db_a.validité().contient_strictement(&db_b.validité()) {
                let v = db_a.clone();
                if let Some(DonneeCalc::Simple(_,db_b_mut)) = calc.acceder_mut(args[1]){
                    db_b_mut.affiner(&v, biblio_u);
                }
            }
        }

        if let Some(DonneeCalc::Simple(_md_a,db_a)) = calc.acceder(args[0]) 
        && let Some(DonneeCalc::Simple(_md_b,db_b)) = calc.acceder(args[1]){

            if db_b.validité().contient_strictement(&db_a.validité()) {
                let v = db_b.clone();
                if let Some(DonneeCalc::Simple(_,db_a_mut)) = calc.acceder_mut(args[0]){
                    db_a_mut.affiner(&v, biblio_u);
                }
            }
        }
    }
}