use crate::corpus::donnee::ddonnee::DDonneeBrut;
use crate::corpus::donnee::donneebrut::DonneeBrut;
use crate::corpus::donnee::unite::{BibliothequeUnite, PossedeUnite};

use crate::calculateur::donnee_calc::DonneeCalc;
use crate::calculateur::domaine_validite::*;
use crate::calculateur::calculateur::Calculateur;

pub fn essayer_resoudre_integrale(calc: &mut Calculateur, args: &Vec<usize>, res: &Vec<usize>, biblio_u:&BibliothequeUnite, domaine_max:&VDomaine, pas: i64) {
    /*if args.len() == 1 && res.len() == 1 {
        if let Some(DonneeCalc::Simple(_,DonneeBrut::Courbe(c_a))) = calc.acceder(args[0]) 
        &&  let Some(DonneeCalc::Simple(_,DonneeBrut::Courbe(c_r))) = calc.acceder(res[0]) {
            let d_validite = /*md_a*/c_a.validité().etendre(pas).intersection(domaine_max);

            if d_validite.contient_strictement(&c_r.validité()) {
                if let VDomaine::Temporel(_, fin_actuel) = c_r.validité()
                && let VDomaine::Temporel(_, fin) = d_validite 
                && let Some(val_depart) = c_r.valeur(fin_actuel){
                    // pour l'instant on suppose qu'on etend qu'à droite, à améliorer pour etendre aussi à gauche ?
                    let int = c_a.primitive(val_depart,fin_actuel, fin, pas, biblio_u);

                    if let Some(DonneeCalc::Simple(_,DonneeBrut::Courbe(d_r_mut))) = calc.acceder_mut(res[0]) {
                        d_r_mut.affiner(&DonneeBrut::Courbe(int), biblio_u);
                    }
                }
            } 
            // si c'est vide, on peut tout de meme definir md_r validite sur {0.0} à 0.0
            else if c_a.validité() == VDomaine::Neant && c_a.validité() == VDomaine::Neant {
                if let Some(DonneeCalc::Simple(_,DonneeBrut::Courbe(d_r_mut))) = calc.acceder_mut(res[0]) 
                && let VDomaine::Temporel(vd_min, _) = domaine_max {
                    d_r_mut.ajouter_enregistrement(*vd_min, 0.0);
                }
            } 
        }
    }*/
}


pub fn essayer_egaliser_fintegrale(calc: &mut Calculateur, args: &Vec<usize>, res: &Vec<usize>, biblio_u:&BibliothequeUnite, _:&VDomaine, _: i64) {
    /*if args.len() == 1 && res.len() == 1 {
        if let Some(DonneeCalc::Simple(_,DonneeBrut::Courbe(c_a))) = calc.acceder(args[0]) 
        &&  let Some(DonneeCalc::Simple(_,DonneeBrut::Courbe(c_r))) = calc.acceder(res[0]) {
            let u_a = c_a.unite().clone();
            let u_r = c_r.unite().clone();

            if u_a.is_none() && !u_r.is_none() {
                if let Some(DonneeCalc::Simple(_,DonneeBrut::Courbe(c_a_mut))) = calc.acceder_mut(args[0]) 
                && let Some(urv) = u_r {
                        c_a_mut.changer_unite(urv.multiplier(&biblio_u.creer_unite_seconde().inverse(), biblio_u).0, biblio_u);
                }
            }
            else if !u_a.is_none() && u_r.is_none() {
                if let Some(DonneeCalc::Simple(_,DonneeBrut::Courbe(c_r_mut))) = calc.acceder_mut(res[0]) 
                && let Some(uav) = u_a {
                        c_r_mut.changer_unite(uav.multiplier(&biblio_u.creer_unite_seconde(), biblio_u).0, biblio_u);
                }
            }
        }
    }*/
}