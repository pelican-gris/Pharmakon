use iced::wgpu::naga::Type;

use crate::calculateur::donnee_calc::DonneeCalc;
use crate::calculateur::egalite::egalite_unite::*;
use crate::corpus::donnee::BlocDonnee;
use crate::corpus::donnee::ddonnee::DDonneeBrut;
use crate::corpus::donnee::donneebrut::DonneeBrut;
use crate::corpus::donnee::typedonnee::TypeDonnee;
use crate::corpus::donnee::unite::BibliothequeUnite;
use crate::calculateur::calculateur::Calculateur;


pub fn essayer_resoudre_soustraction(calc: &mut Calculateur, args: &Vec<usize>, res: &Vec<usize>, biblio_u:&BibliothequeUnite) {
    
    if args.len() == 2 && res.len() == 1 {
        if let Some(DonneeCalc::Simple(_md_a,d_a)) = calc.acceder(args[0]) 
        && let Some(DonneeCalc::Simple(_md_b,d_b)) = calc.acceder(args[1])
        &&  let Some(DonneeCalc::Simple(_md_r,d_r)) = calc.acceder(res[0]) {
            //println!("validite : {:?} - {:?} - {:?}", d_a.validité(), d_b.validité(), d_r.validité());
            // si on connait mieux les deux premiers que le resultat
            if d_a.validité().intersection(&d_b.validité()).contient_strictement(&d_r.validité()) {
                
                let domaine = d_a.validité().intersection(&d_b.validité()).droite(&d_r.validité());
                let od_r = d_a.sub(d_b, biblio_u, &domaine);
                println!("A {}", od_r.is_some());
                if let Some(d_r) = od_r
                && let Some(DonneeCalc::Simple(_md_r_mut,d_r_mut)) = calc.acceder_mut(res[0]) {
                    println!("B");
                    d_r_mut.affiner(&d_r, biblio_u);
                }
            }
        }
    }
}

pub fn essayer_egaliser_unite_soustraction(calc: &mut Calculateur, args: &Vec<usize>, res: &Vec<usize>, biblio_u: &BibliothequeUnite) {
    essayer_egaliser_unite_tous_egaux(calc, args, res, biblio_u)
    /*if args.len() == 2 && res.len() == 1 {
        match (calc.acceder(args[0]), calc.acceder(args[1]), calc.acceder(res[0])) {
            (Some(DonneeCalc::Simple(_, bd_a)), Some(DonneeCalc::Simple(_, bd_b)), Some(DonneeCalc::Simple(_, bd_r))) => {
                match (bd_a.type_donnee(), bd_b.type_donnee(), bd_r.type_donnee()) {
                    (TypeDonnee::Date, TypeDonnee::Date, TypeDonnee::Nombre) => {
                        if let Some(db_r_mut) = calc.acceder_mut(res[0]) {
                            db_r_mut.changer_unite(biblio_u.creer_unite_seconde(), biblio_u);
                        }
                    },
                    _ => {essayer_egaliser_unite_tous_egaux(calc, args, res, biblio_u)}
                }
            },
            _ => {essayer_egaliser_unite_tous_egaux(calc, args, res, biblio_u)}
        }
    }*/
}
