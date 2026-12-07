use crate::corpus::donnee::dcourbe::DCourbe;
use crate::corpus::donnee::ddonnee::DDonnee;
use crate::corpus::donnee::unite::{BibliothequeUnite, PossedeUnite, Unite};
use crate::corpus::donnee::Donnee;
use crate::calculateur::donnee_calc::DonneeCalc;
use crate::calculateur::domaine_validite::*;
use crate::calculateur::calculateur::Calculateur;

pub fn essayer_resoudre_integrale(calc: &mut Calculateur, args: &Vec<usize>, res: &Vec<usize>, biblio_u:&BibliothequeUnite, domaine_max:&VDomaine, pas: i64) {
    if args.len() == 1 && res.len() == 1 {
        if let Some(DonneeCalc::Simple(_,Donnee::Courbe(c_a))) = calc.acceder(args[0]) 
        &&  let Some(DonneeCalc::Simple(_,Donnee::Courbe(c_r))) = calc.acceder(res[0]) {
            //println!("a");
            let d_validite = /*md_a*/c_a.validité().etendre(pas).intersection(domaine_max);

            if d_validite.contient_strictement(&c_r.validité()) {
                //println!("b");
                if let VDomaine::Temporel(debut_actuel, fin_actuel) = c_r.validité()
                && let VDomaine::Temporel(debut, fin) = d_validite 
                && let Some(val_depart) = c_r.valeur(fin_actuel){
                    // pour l'instant on suppose qu'on etend qu'à droite, à améliorer pour etendre aussi à gauche ?
                    let int = c_a.primitive(val_depart,fin_actuel, fin, pas, biblio_u);
                    //println!("c");
                    if let Some(DonneeCalc::Simple(md_r_mut,Donnee::Courbe(d_r_mut))) = calc.acceder_mut(res[0]) {
                        //println!("d : {} #{}", int.enregistrement().len(), res[0]);
                        /*if int.enregistrement().len() > 2
                        && let Some(e) = int.enregistrement().values().nth(2) {
                            println!("calc int : {}", e.valeur);
                        }*/
                        
                        //md_r_mut.validité = d_validite;
                        d_r_mut.affiner(&Donnee::Courbe(int), biblio_u);
                    }
                }
            } 
            // si c'est vide, on peut tout de meme definir md_r validite sur {0.0} à 0.0
            else if c_a.validité() == VDomaine::Neant && c_a.validité() == VDomaine::Neant {
                //let (u,_) = c_a.unite().multiplier(&biblio_u.creer_unite_seconde(), biblio_u);
                if let Some(DonneeCalc::Simple(md_r_mut,Donnee::Courbe(d_r_mut))) = calc.acceder_mut(res[0]) 
                && let VDomaine::Temporel(vd_min, vd_max) = domaine_max {
                    //println!("initialisation de la base");
                    //md_r_mut.validité = VDomaine::Temporel(*vd_min, *vd_min);
                    //let mut dcr = DCourbe::creer();
                    //dcr.changer_unite(u, biblio_u);
                    d_r_mut.ajouter_enregistrement(*vd_min, 0.0);
                    //*d_r_mut = dcr;
                }
            } 
            /*else {
                println!("echec de l'extension pour {:?} vs {:?}", md_r.validité, d_validite);
            }*/
        }
        
        
    }
}



pub fn essayer_egaliser_fintegrale(calc: &mut Calculateur, args: &Vec<usize>, res: &Vec<usize>, biblio_u:&BibliothequeUnite, domaine_max:&VDomaine, pas: i64) {
    if args.len() == 1 && res.len() == 1 {
        if let Some(DonneeCalc::Simple(md_a,Donnee::Courbe(c_a))) = calc.acceder(args[0]) 
        &&  let Some(DonneeCalc::Simple(md_r,Donnee::Courbe(c_r))) = calc.acceder(res[0]) {
            let u_a = c_a.unite().clone();
            let u_r = c_r.unite().clone();

            if u_a.is_none() && !u_r.is_none() {
                if let Some(DonneeCalc::Simple(_,Donnee::Courbe(c_a_mut))) = calc.acceder_mut(args[0]) 
                && let Some(urv) = u_r {
                        c_a_mut.changer_unite(urv.multiplier(&biblio_u.creer_unite_seconde().inverse(), biblio_u).0, biblio_u);
                }
            }
            else if !u_a.is_none() && u_r.is_none() {
                if let Some(DonneeCalc::Simple(_,Donnee::Courbe(c_r_mut))) = calc.acceder_mut(res[0]) 
                && let Some(uav) = u_a {
                        c_r_mut.changer_unite(uav.multiplier(&biblio_u.creer_unite_seconde(), biblio_u).0, biblio_u);
                }
            }
        }
    }
}