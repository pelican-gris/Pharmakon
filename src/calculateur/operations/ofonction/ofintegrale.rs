use crate::corpus::donnee::BlocDonnee;
use crate::corpus::donnee::dcourbe::{DCourbe, Interpolation};
use crate::corpus::donnee::ddate::DDate;
use crate::corpus::donnee::ddonnee::DDonneeBrut;
use crate::corpus::donnee::dnombre::DNombre;
use crate::corpus::donnee::donneebrut::DonneeBrut;
use crate::corpus::donnee::unite::{BibliothequeUnite, PossedeUnite};

use crate::calculateur::donnee_calc::DonneeCalc;
use crate::calculateur::domaine_validite::*;
use crate::calculateur::calculateur::Calculateur;

pub fn essayer_resoudre_integrale(calc: &mut Calculateur, args: &Vec<usize>, res: &Vec<usize>, biblio_u:&BibliothequeUnite, domaine_max:&VDomaine, pas: i64) {

    if args.len() == 1 && res.len() == 1 {
        if let Some(DonneeCalc::Simple(_,bc_a)) = calc.acceder(args[0]) 
        && let Some(DonneeCalc::Simple(_,bc_r)) = calc.acceder(res[0])
        && let Some(DonneeBrut::Courbe(c_a)) = bc_a.contenu() 
        && let Some(DonneeBrut::Courbe(c_r)) = bc_r.contenu()
        && let Some(u_a) = bc_a.unite().contenu()
        && let Some(u_r) = bc_r.unite().contenu() {
            let d_validite = c_a.validité().etendre(pas).intersection(domaine_max).droite(&c_r.validité());

            if d_validite.defini() {
                if let VDomaine::Temporel(_, fin_actuel) = c_r.validité()
                && let VDomaine::Temporel(_, fin_visee) = d_validite
                && let Some(val_depart) = c_r.valeur(fin_actuel, true){
                    //println!("val_dep : {:?}", val_depart);
                    // pour l'instant on suppose qu'on etend qu'à droite, à améliorer pour etendre aussi à gauche ?
                    
                    // l'unite "attendu de sortie"
                    let (uf, mut facteur) = u_a.multiplier(&biblio_u.creer_unite_seconde(), biblio_u);

                    if let Some(f2) = biblio_u.essayer_convertir(1.0, &uf, u_r){
                        facteur *= f2;
                        // pour bien retomber sur des patate x seconde
                        if let Some(DonneeBrut::Courbe(c_a_renormalise)) = c_a.scale(facteur) {
                            let int_fin = DonneeBrut::Courbe(c_a_renormalise.primitive(val_depart,d_validite, pas, biblio_u));
                        
                        /*let int = c_a.primitive(val_depart,d_validite, pas, biblio_u);
                        let int_fin_o = int.scale(fac);*/

                        //if let Some(int_fin) = int_fin_o {
                            let r = BlocDonnee::creer(int_fin, Some(u_r.clone()), biblio_u, None);
                            if let Some(DonneeCalc::Simple(_,bc_r_mut)) = calc.acceder_mut(res[0]) {
                                bc_r_mut.affiner(&r, biblio_u);
                            }
                        }
                    }
                }
            } 
        }
        /*else {
            println!("YA{:?}", calc.acceder(res[0]) );
            
            println!("YC{:?}", calc.acceder(args[0]));
            
            if let Some(DonneeCalc::Simple(_,bc_r)) = calc.acceder(res[0]) 
            && let Some(DonneeCalc::Simple(_,bc_a)) = calc.acceder(args[0]) {
                println!("YB{:?}", !bc_r.valeur().defini() );
                println!("YD{:?}", bc_a.unite().contenu() );
            }
        }*/
        // si c'est vide, on peut tout de meme definir md_r validite sur {0.0} à 0.0
        if let Some(DonneeCalc::Simple(_,bc_r)) = calc.acceder(res[0]) 
        && !bc_r.valeur().defini()
        && let Some(DonneeCalc::Simple(_,bc_a)) = calc.acceder(args[0]) 
        && let Some(u) = bc_a.unite().contenu() {
            let (uf, facteur) = u.multiplier(&biblio_u.creer_unite_seconde(), biblio_u);
            
            if let Some(DonneeCalc::Simple(_,bc_r_mut)) = calc.acceder_mut(res[0]) 
            && !bc_r_mut.valeur().defini()
            && let VDomaine::Temporel(vd_min, _) = domaine_max {
                let mut c = DCourbe::creer();
                c.ajouter_enregistrement(DDate::depuis_nombre(*vd_min), DNombre::creer(0.0), Interpolation::Lineaire);

                let db_o = c.scale(facteur);

                if let Some(db) = db_o{
                    let r = BlocDonnee::creer(db, Some(uf), biblio_u, None);

                    bc_r_mut.affiner(&r, biblio_u);
                }
            }
        } 
        
    }
}


pub fn essayer_egaliser_fintegrale(calc: &mut Calculateur, args: &Vec<usize>, res: &Vec<usize>, biblio_u:&BibliothequeUnite, _:&VDomaine, _: i64) {
    if args.len() == 1 && res.len() == 1 {
        if let Some(DonneeCalc::Simple(_,bc_a)) = calc.acceder(args[0]) 
        && let Some(DonneeCalc::Simple(_,bc_r)) = calc.acceder(res[0]){
            let u_a = bc_a.unite().contenu().clone();
            let u_r = bc_r.unite().contenu().clone();

            if u_a.is_none() && !u_r.is_none() {
                if let Some(DonneeCalc::Simple(_,bc_a_mut)) = calc.acceder_mut(args[0]) 
                && let Some(urv) = u_r {
                        bc_a_mut.changer_unite(urv.multiplier(&biblio_u.creer_unite_seconde().inverse(), biblio_u).0, biblio_u);
                }
            }
            else if !u_a.is_none() && u_r.is_none() {
                if let Some(DonneeCalc::Simple(_,bc_r_mut)) = calc.acceder_mut(res[0]) 
                && let Some(uav) = u_a {
                        bc_r_mut.changer_unite(uav.multiplier(&biblio_u.creer_unite_seconde(), biblio_u).0, biblio_u);
                }
            }
        }
    }
}