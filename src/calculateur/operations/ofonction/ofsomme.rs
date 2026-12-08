use crate::corpus::donnee::ddonnee::DDonnee;
use crate::corpus::donnee::unite::BibliothequeUnite;
use crate::calculateur::donnee_calc::DonneeCalc;
use crate::calculateur::domaine_validite::*;
use crate::calculateur::calculateur::Calculateur;
use super::super::ooperateur::egalite::*;

pub fn essayer_resoudre_somme(calc: &mut Calculateur, args: &Vec<usize>, res: &Vec<usize>, biblio_u:&BibliothequeUnite) {
    if args.len() == 1 && res.len() == 1 {

        if let Some(DonneeCalc::Simple(_,_)) = calc.acceder(args[0]) 
        &&  let Some(DonneeCalc::Simple(_,_)) = calc.acceder(res[0]) {
            let mut elm = args.clone();
            elm.append(&mut res.clone());
            essayer_resoudre_egalite(calc, &elm, &Vec::new(), biblio_u);
        }

        if let Some(DonneeCalc::Liste(_,ids)) = calc.acceder(args[0]) 
        &&  let Some(DonneeCalc::Simple(_,d_r)) = calc.acceder(res[0]) {

            let mut d_validite = VDomaine::Univers;

            for i in 0..ids.len() {
                if let Some(DonneeCalc::Simple(_, d_n)) = calc.acceder(ids[i]) {
                    d_validite = d_validite.intersection(&d_n.validité());
                }
                else {
                    d_validite = VDomaine::Neant;
                }
            }
            println!("0");
            if d_validite.contient_strictement(&d_r.validité()) {
                println!("A");
                if let Some(DonneeCalc::Simple(_, dn)) = calc.acceder(ids[0]) {
                    println!("B");
                    let mut d_r = dn.clone();
                    let mut succes = true;
                    for i in 1..ids.len() {
                        if let Some(DonneeCalc::Simple(_, dn_l)) = calc.acceder(ids[i]) 
                        && let Some(r) = d_r.add(dn_l, biblio_u, &d_validite) {
                                d_r = r;
                        }
                        else{
                            succes = false;
                            break;
                        }
                    }

                    if succes {
                        println!("C");
                        if let Some(DonneeCalc::Simple(_,d_r_mut)) = calc.acceder_mut(res[0]) {
                            println!("D");
                            //md_r_mut.validité = d_validite;
                            d_r_mut.affiner(&d_r, biblio_u);
                        }
                    }
                }
            }
        }
    }
}


pub fn essayer_egaliser_fsomme(calc: &mut Calculateur, args: &Vec<usize>, res: &Vec<usize>, biblio_u:&BibliothequeUnite) {
    let mut o_u = None;

    if let Some(l_id) = args.get(0)
    && let Some(DonneeCalc::Liste(_, ids_r)) = calc.acceder(*l_id) {
        let ids = ids_r.clone();
        for a in &ids {
            if o_u.is_none()
            && let Some(r) = calc.acceder(*a)
            && let Some(u_l) = r.unite() {
                o_u = Some(u_l);
            }
        }

        for a in res {
            if o_u.is_none()
            && let Some(r) = calc.acceder(*a)
            && let Some(u_l) = r.unite() {
                o_u = Some(u_l);
            }
        }

        if let Some(u) = o_u {
            for a in &ids {
                if let Some(r) = calc.acceder_mut(*a)
                && r.unite().is_none() {
                    r.changer_unite(u.clone(), biblio_u);
                }
                else if let Some(r) = calc.acceder_mut(*a)
                && let Some(u_l) = r.unite()
                && biblio_u.grandeur(&u_l) != biblio_u.grandeur(&u)  {
                    println!("Erreur dans les unités {} {}", biblio_u.unite_en_texte(&u_l), biblio_u.unite_en_texte(&u));
                    return ();
                }
            }
            for a in res {
                if let Some(r) = calc.acceder_mut(*a)
                && r.unite().is_none() {
                    r.changer_unite(u.clone(), biblio_u);
                }
                else if let Some(r) = calc.acceder_mut(*a)
                && let Some(u_l) = r.unite()
                && biblio_u.grandeur(&u_l) != biblio_u.grandeur(&u)  {
                    println!("Erreur dans les unités {} {}", biblio_u.unite_en_texte(&u_l), biblio_u.unite_en_texte(&u));
                    return ();
                }
            }
        }
    }
}
