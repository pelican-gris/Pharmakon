use crate::calculateur::donnee_calc::DonneeCalc;
use crate::corpus::donnee::Donnee;
use crate::corpus::donnee::ddonnee::DDonnee;
use crate::corpus::donnee::unite::BibliothequeUnite;
use super::domaine_validite::*;

use super::calculateur::Calculateur;

impl Calculateur {
    pub fn niveau_resolution_domaine(&self, domaine:&VDomaine) -> f32 {
        let mut r = 0.0;
        for (_, d) in self.donnees_calc() {
            //if d.metadonnees().validité.valide_sur(domaine) {r+=1;}
            r+= d.validité().taux_intersection(domaine);
            r+= if d.validité().defini() {1.0} else {0.0};
        }

        r
    }

    pub fn niveau_resolution_unite(&self, domaine:&VDomaine) -> f32 {
        let mut r = 0.0;
        for (_, d) in self.donnees_calc() {
            //if d.metadonnees().validité.valide_sur(domaine) {r+=1;}
            r+= if !d.unite().is_none() {1.0} else {0.0};
        }

        r
    }

    pub fn decrire(&self) {
        for (id, d) in self.donnees_calc() {
            println!("#{} valide sur {:?}", id , d.validité());
            /*if *id == 29 {
                println!("{:?}", d);
            }*/
            /*//if d.metadonnees().validité.valide_sur(domaine) {r+=1;}
            r+= d.metadonnees().validité.taux_intersection(domaine);
            r+= if d.metadonnees().validité.defini() {1.0} else {0.0};*/
        }
    }

    pub fn controle(&self) {
        for (id, d) in self.donnees_calc() {
            if let DonneeCalc::Simple(_,Donnee::Courbe(dc)) = d {
                if let Some((pc_deb,_)) = dc.enregistrement().first_key_value()
                && let Some((pc_fin,_)) = dc.enregistrement().last_key_value() {
                    if let VDomaine::Temporel(debut, fin) = dc.validité() {
                        debug_assert!(debut == *pc_deb && fin == *pc_fin);
                        debug_assert!(debut<=fin);

                    }
                    else {
                        debug_assert!(false);
                    }
                }
            }
        }
    }

    pub fn calculer(&mut self, biblio_u:&BibliothequeUnite, domaine:&VDomaine, pas:i64) {
        self.calculer_unite(biblio_u, domaine, pas);
        self.calculer_valeur(biblio_u, domaine, pas);
    }

    pub fn calculer_unite(&mut self, biblio_u:&BibliothequeUnite, domaine:&VDomaine, pas:i64) {
        println!("debut du calcul des unités");
        let mut score = self.niveau_resolution_domaine(domaine);
        let mut iter_c = 0;

        loop {
            self.controle();
            for (op, args,res) in self.relations().clone() {
                op.essayer_egaliser_unite(self, &args, &res, biblio_u, domaine, pas);
            }


            let score_t = self.niveau_resolution_unite(domaine);

            //println!("score : {}", score_t);
            if score == score_t {break;}

            //if iter_c > 10 {break;}
            
            score = score_t;
        }
        println!("fin du calcul des unités");
    }

    pub fn calculer_valeur(&mut self, biblio_u:&BibliothequeUnite, domaine:&VDomaine, pas:i64) {
        println!("debut des calculs");
        let mut score = self.niveau_resolution_domaine(domaine);
        let mut iter_c = 0;

        loop {
            self.controle();
            for (op, args,res) in self.relations().clone() {
                op.essayer_resoudre(self, &args, &res, biblio_u, domaine, pas);
            }


            let score_t = self.niveau_resolution_domaine(domaine);

            //println!("score : {}", score_t);
            if score == score_t {break;}

            //if iter_c > 10 {break;}
            
            score = score_t;
        }
        println!("fin des calculs");
    }
}