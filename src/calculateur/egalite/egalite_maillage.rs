use crate::calculateur::domaine_validite::VDomaine;
use crate::calculateur::donnee_calc::DonneeCalc;
use crate::corpus::donnee::unite::BibliothequeUnite;
use crate::corpus::donnee::Donnee;
use crate::calculateur::calculateur::Calculateur;


pub fn essayer_equilibrage_maillage(calc: &mut Calculateur, args: &Vec<usize>, res: &Vec<usize>, biblio_u:&BibliothequeUnite) {
    todo!();
    
    let mut o_u = None;

    for a in args {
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
        for a in args {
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