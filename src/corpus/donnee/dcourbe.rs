use std::collections::{BTreeMap, BTreeSet};
use std::ops::Range;

use chrono::{DateTime,Utc};
use serde::{Deserialize, Serialize};

use crate::calculateur::domaine_validite::{ VDomaine};
use crate::calculateur::operateur_referencement::ActionReferencement::Constant;
use crate::corpus::donnee::dtexte::DTexte;
use crate::corpus::donnee::{Donnee, TypeDonnee};
use crate::corpus::donnee::ddonnee::DDonnee;
use crate::corpus::donnee::unite::{BibliothequeUnite, PossedeUnite, Unite};

use super::ddate::DDate;
use super::dnombre::DNombre;

#[derive(Debug, Clone,Serialize, Deserialize, Eq, PartialEq)]
pub enum Interpolation {
    Constant,
    Lineaire,
    Pente,
}


pub(crate) fn interpolations() -> Vec<Interpolation> {
    vec![Interpolation::Constant, Interpolation::Lineaire]
}

impl std::fmt::Display for Interpolation {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Interpolation::Constant => f.write_str("constant"),
            Interpolation::Lineaire => f.write_str("lineaire"),
            Interpolation::Pente => f.write_str("pente"),
        }
    }
}

#[derive(Debug, Clone,Serialize, Deserialize)]
pub struct DCourbe {
    texte_unite : String,
    texte_unite_valide:bool,
    enregistrement:BTreeMap<i64, PointCourbe>,
    unite:Option<Unite>,
}

/*impl PossedeValidite for DCourbe {
    fn validité(&self) -> VDomaine {
        if let Some((deb,_)) = self.enregistrement.first_key_value()
        && let Some((fin,_)) = self.enregistrement.last_key_value() {
            VDomaine::Temporel(*deb, *fin)
        }
        else{
            VDomaine::Neant
        }
    }
}*/

impl PossedeUnite for DCourbe {
    fn changer_unite(&mut self, unite:Unite, bibliotheque:&BibliothequeUnite) {
        self.unite = Some(unite.clone());
        self.texte_unite = bibliotheque.unite_en_texte(&unite);
    }

    fn unite(&self) -> &Option<Unite> {
        &self.unite
    }
}

impl DDonnee for DCourbe {
    fn synthese(&self, bibliotheque:&BibliothequeUnite, date_actuelle: DDate) -> String {
        if let Some(ts) = date_actuelle.en_nombre()
        && let Some(v) = self.valeur(ts) {
            if let Some(u) = &self.unite {
                v.to_string()+" "+&bibliotheque.unite_en_texte(u)
            }
            else {
                v.to_string()
            }
            
        }
        else{
            String::new()
        }
    }
    
    fn convertir_type(&self, td: super::TypeDonnee, bibliotheque:&BibliothequeUnite, date_actuelle:DDate) -> Option<super::Donnee> {
        match td {
            TypeDonnee::Texte => {
                Some(Donnee::Texte(DTexte::depuis_texte(self.synthese(bibliotheque, date_actuelle))))
            },
            TypeDonnee::Courbe => {
                Some(Donnee::Courbe(self.clone()))
            },
            _ => None,
        }
    }
    
    fn valide(&self) -> bool {
        true
    }
    
    fn validité(&self) -> VDomaine {
        if let Some(debut) = self.debut() 
        && let Some(fin) = self.fin() {
            VDomaine::Temporel(debut, fin)
        }
        else{
            VDomaine::Neant
        }
    }
    
    fn affiner(&mut self, a:&Donnee, biblio_u:&BibliothequeUnite) {
        match a {
            Donnee::Courbe(autre) => {
                if let Some(u_s) = &self.unite
                && let Some(aoc) = autre.convertir(u_s, biblio_u) {
                    let mut autre_enr = aoc.enregistrement.clone();
                    let mut fin_self = None;
                    if let Some((ts,_)) = self.enregistrement.last_key_value(){
                        fin_self = Some(*ts);
                        autre_enr.retain(|k,v| k>ts);

                    }

                    /*if let Some(fs) = fin_self 
                    && let Some(e) = self.enregistrement.get_mut(&fs) {
                        e.changer_interpolation(Interpolation::Lineaire);
                    }*/
                    
                    /*else{
                        self.unite = autre.unite;
                    } */       
                    self.enregistrement.append(&mut autre_enr);
                }
                else {
                    println!("l'affinage n'est pas du 36 mois {:?} {:?}", self.unite, autre.unite);
                }
            },
            _ => {}
        }
    }
    
    fn oppose(&self,_:&BibliothequeUnite) -> Option<Donnee> {
        let mut r = self.clone();

        for ts in r.enregistrement.clone().keys() {
            if let Some(enr) = r.enregistrement.get_mut(ts) {
                enr.valeur *= -1.0;
            }
        }

        Some(Donnee::Courbe(r))
    }

    fn sub(&self, autre_raw:&Donnee, biblio_u:&BibliothequeUnite, domaine:&VDomaine) -> Option<Donnee> {
        match autre_raw.oppose(biblio_u) {
            Some(a) => self.add(&a, biblio_u, domaine),
            None => None,
        }
    }

    //fn add(&self, autre:&Donnee, biblio_u:&BibliothequeUnite) -> Option<Donnee>
    fn add(&self, donnee:&Donnee, biblio_u:&BibliothequeUnite, domaine:&VDomaine) -> Option<Donnee> {
        match donnee {
            Donnee::Nombre(dnombre) => {
                println!("TODO - dfs");
                None
            },
            Donnee::Courbe(autre_raw) => {
                // on va créer une courbe qui part du debut le plus elevé jusqu'à la fin la plus proche
                /*if let Some((debut_a,_)) = self.enregistrement.first_key_value() 
                && let Some((fin_a,_)) = self.enregistrement.last_key_value()
                && let Some((debut_b,_)) = autre.enregistrement.first_key_value() 
                && let Some((fin_b,_)) = autre.enregistrement.last_key_value() 
                && debut_a.max(debut_b) <= fin_a.min(fin_b) {*/
                    // ensuite on va ajouter chaque point
                
                if let Some(u_s) = &self.unite
                && let Some(u_ar) = &autre_raw.unite
                && biblio_u.grandeur(u_s) == biblio_u.grandeur(u_ar) {
                    if let Some(autre) = autre_raw.convertir(u_s, biblio_u) {
                        let mut r = DCourbe::creer();
                        r.unite = self.unite.clone();
                        let mut enr_fus:Vec<i64> = self.enregistrement.iter().filter(|(k,_)| domaine.contient_instant(**k)).map(|(k,_)| *k).collect();
                        enr_fus.append(&mut autre.enregistrement.iter().filter(|(k,_)| domaine.contient_instant(**k)).map(|(k,_)| *k).collect());

                        if let VDomaine::Temporel(debut, fin) = domaine {
                            enr_fus.push(*debut);
                            enr_fus.push(*fin);
                        }
                        
                        for ts in enr_fus {
                            //print!("{} : ",ts);
                            // pour l'instant on est cracra on fait que de la pente
                            if let Some(va) = self.valeur(ts)
                            && let Some(vb) = autre.valeur(ts)
                            && let Some(pa) = self.pente(ts)
                            && let Some(pb) = autre.pente(ts) {
                                //println!("ok");
                                let mut pc = PointCourbe::creer(ts, va+vb);
                                pc.changer_interpolation(Interpolation::Pente);
                                pc.pente = pa+pb;
                                r.enregistrement.insert(ts, pc);
                            }
                            /*else{
                                //println!("pas ok");
                                println!("echec somme courbe (1) : {:?} {:?} {:?} {:?}",self.valeur(ts),autre.valeur(ts),self.pente(ts),autre.pente(ts));
                                println!("dF : {} {}", debut, fin);
                                println!("{:?}", self.validité());
                                println!("{:?}", autre_raw.validité());
                                panic!();
                            }*/

                        }
                        return Some(Donnee::Courbe(r));
                    }
                    else {
                        println!("echec de la somme (courbe) {:?} {:?}",self.unite, autre_raw.unite);
                        
                    }
                }
                //println!("echec de l'addition de {:?} et {:?}", biblio_u.grandeur(&self.unite), biblio_u.grandeur(&autre_raw.unite));
                None
        /*}
        else {
            DCourbe::creer()
        }*/
            },
            _ => None,
        }
        
    }
}

impl DCourbe {
    pub fn creer() -> Self {
        Self { 
            texte_unite: String::new(), 
            enregistrement: BTreeMap::new(), 
            unite: None,
            texte_unite_valide:true }
    }

    pub fn valeur(&self, dt:i64) -> Option<f32> {
        
        if let Some((debut,_)) = self.enregistrement.first_key_value() 
        && let Some((fin,_)) = self.enregistrement.last_key_value()
        && dt >= *debut && dt <= *fin {
            debug_assert!(debut<=fin);
            // on recupere le point juste avant et le point juste apres
            if let Some((precedent,prec_pc)) = self.enregistrement.range(debut..&(dt+1)).last() 
            && let Some((suivant,suiv_pc)) = self.enregistrement.range(&(dt+1)..).next() {
                // on calcule en fonction du mode d'interpolation
                return match prec_pc.interpolation {
                    Interpolation::Constant => Some(prec_pc.valeur),
                    Interpolation::Lineaire => Some(prec_pc.valeur + (suiv_pc.valeur - prec_pc.valeur)* ((dt - precedent) as f32)/((suivant - precedent) as f32)),
                    Interpolation::Pente => Some( prec_pc.valeur + prec_pc.pente*((dt - debut) as f32)),
                };
            }
        }
        // si on est sur le dernier point
        if let Some(point) = self.enregistrement.get(&dt) {
            return Some(point.valeur);
        }

        /*if let Some((debut,_)) = self.enregistrement.first_key_value() 
        && let Some((fin,_)) = self.enregistrement.last_key_value(){
            println!("{} {} {}",dt, debut, fin);
        }
        else {
            println!("vide...");
        }*/
        None
    }

    pub fn pente(&self, dt:i64) -> Option<f32> {

        if let Some((debut,_)) = self.enregistrement.first_key_value() 
        && let Some((fin,_)) = self.enregistrement.last_key_value()
        && dt >= *debut && dt <= *fin {
            debug_assert!(debut<=fin);
            // on recupere le point juste avant et le point juste apres
            if let Some((precedent,prec_pc)) = self.enregistrement.range(debut..&(dt+1)).last() 
            && let Some((suivant,suiv_pc)) = self.enregistrement.range(&(dt+1)..).next() {
                // on calcule en fonction du mode d'interpolation
                return match prec_pc.interpolation {
                    Interpolation::Constant => Some(0.0),
                    Interpolation::Lineaire => Some((suiv_pc.valeur - prec_pc.valeur)/((suivant - precedent) as f32)),
                    Interpolation::Pente => Some(prec_pc.pente),
                };
            }
        }
        // si on est sur le dernier point
        if let Some(point) = self.enregistrement.get(&dt) {
            /*if point.interpolation == Interpolation::Pente {
                return Some(point.pente);
            }
            // s'il y a un point avant
            if let Some((ts_avant,point_avant)) = self.enregistrement.range(debut..&(dt)).last() {
                if point_avant.interpolation == Interpolation::Lineaire {
                    return Some((point.valeur - point_avant.valeur)/((dt - ts_avant) as f32));
                }
                // TODO ici on prend la dérivée d'avant alros qu'il peut y avoir un decroché : cracra
                if point_avant.interpolation == Interpolation::Pente {
                    return Some(point_avant.pente);
                }
            }*/
            
            return Some(0.0);
        }

        None
    }


    pub fn mul(&self, autre:&DCourbe, biblio_u:&BibliothequeUnite, debut :i64, fin:i64) -> Option<DCourbe> {
        debug_assert!(debut<=fin);
        let mut r = DCourbe::creer();

        if let Some(u_s) = &self.unite
        && let Some(u_a) = &autre.unite {
            let (unite, facteur) = u_s.multiplier(u_a, biblio_u);
            r.changer_unite(unite, biblio_u)
            ;
            let mut enr_fus:Vec<i64> = self.enregistrement.clone().range(debut..fin+1).map(|(k,_)| *k).collect();
            enr_fus.append(&mut autre.enregistrement.clone().range(debut..fin+1).map(|(k,_)| *k).collect());

            enr_fus.push(debut);
            enr_fus.push(fin);
            for ts in enr_fus {
                //print!("{} : ",ts);
                // pour l'instant on est cracra on fait que de la pente
                if let Some(va) = self.valeur(ts)
                && let Some(vb) = autre.valeur(ts)
                && let Some(pa) = self.pente(ts)
                && let Some(pb) = autre.pente(ts) {
                    //println!("ok");
                    let mut pc = PointCourbe::creer(ts, va*vb*facteur);
                    pc.changer_interpolation(Interpolation::Pente);
                    pc.pente = pa*pb;
                    r.enregistrement.insert(ts, pc);
                }
                else{
                    //println!("pas ok");
                }

            }
        }
        return Some(r);
        /*}
        else {
            DCourbe::creer()
        }*/
    }
    

    pub fn div(&self, autre_raw:&DCourbe, biblio_u:&BibliothequeUnite, debut :i64, fin:i64) -> Option<DCourbe> {
        self.mul(&autre_raw.inverse(), biblio_u, debut, fin)
    }



    pub fn inverse(&self) -> Self {
        let mut r = self.clone();

        if let Some(u) = &self.unite {
            r.unite = Some(u.inverse());
        }
        
        for ts in r.enregistrement.clone().keys() {
            if let Some(enr) = r.enregistrement.get_mut(ts) {
                enr.valeur = 1.0/enr.valeur;
            }
        }

        r
    }

    pub fn convertir(&self, u:&Unite, biblio_u:&BibliothequeUnite) -> Option<Self> {
        let mut r = DCourbe::creer();
        if let Some(u_s) = &self.unite {
            r.unite = Some(u_s.clone());
        

            let mut success = true;
            for (ts, enr) in &self.enregistrement {
                if let Some(nv) = biblio_u.essayer_convertir(enr.valeur, u_s, u) {
                    let mut pc = PointCourbe::creer(*ts, nv);
                    pc.changer_interpolation(enr.interpolation.clone());
                    r.enregistrement.insert(*ts, pc);
                }
                else{
                    success = false;
                }
            }
            
            if success {
                Some(r)
            }
            else{None}
        }
        else{None}
    }

    pub fn primitive(&self, val_init:f32,/*  unite:&Unite,*/ debut:i64, fin:i64, pas : i64, bibliotheque:&BibliothequeUnite) -> Self {
        debug_assert!(debut<=fin);
        // on calcule une primitive de la fonction entre debut et fin valant zero au depart
        let mut r = DCourbe::creer();
        if let Some(u_s) = &self.unite {
            let (u_precalc,mut facteur) = u_s.multiplier(&bibliotheque.creer_unite_seconde(), bibliotheque);
            
            //println!("F1 : {}", facteur);
            /*if let Some(fac_2) = bibliotheque.essayer_convertir(1.0,&u_precalc , unite) {
                facteur *= fac_2;
            }
            else{
                println!("On ne devrait pas avoir des unités non compatibles");
            }*/
            //println!("F2 : {}", facteur);
            // TODO tout privé !
            r.unite = Some(u_precalc);
            r.texte_unite = bibliotheque.unite_en_texte(u_s);

            let mut cumul_val = val_init;
            let mut curseur = debut;

            r.enregistrement.insert(curseur, PointCourbe::creer(debut, cumul_val));
            // s'il faut etendre avant parce que ça colle pas pile sur une clef
            // TODO : ça fait un arrondi là
            if let Some((ts, pc)) = self.enregistrement.range(debut..fin+1).next()
            && *ts > debut {
                if *ts < fin {
                    curseur = *ts;

                    if let Some(v) = self.valeur((ts+debut)/2) {
                        cumul_val+=v * facteur;

                    }
                    else {
                        cumul_val+=(ts - debut) as f32 * pc.valeur * facteur;
                    }
                }
                else {
                    cumul_val+=(fin - debut) as f32 * pc.valeur * facteur;
                    curseur = fin;
                }
                r.enregistrement.insert(curseur, PointCourbe::creer(curseur, cumul_val));
            }

            let clefs : Vec<i64> = self.enregistrement.range(debut..fin+1).map(|(a,_)| *a).collect();
            if curseur <= fin && clefs.len() > 0{
                for i in 0..clefs.len()-1 {
                    let courant = self.enregistrement[&clefs[i]].clone();
                    let suivant = self.enregistrement[&clefs[i+1]].clone();

                    if courant.interpolation == Interpolation::Constant
                    || (courant.interpolation == Interpolation::Pente && courant.pente == 0.0) {
                        cumul_val+= (suivant.timestamp - courant.timestamp) as f32 * courant.valeur * facteur;
                        curseur = suivant.timestamp;

                        r.enregistrement.insert(curseur, PointCourbe::creer(curseur, cumul_val));
                    }
                    else{
                        // in on avance pas à pas
                        while curseur < suivant.timestamp && curseur < fin{
                            if curseur+pas < suivant.timestamp {
                                cumul_val+= pas as f32 * self.valeur(curseur+pas/2).unwrap_or(10.0) * facteur;
                                curseur += pas;

                                r.enregistrement.insert(curseur, PointCourbe::creer(curseur, cumul_val));
                            }
                            else {
                                cumul_val+= (suivant.timestamp - curseur) as f32 * self.valeur((suivant.timestamp + curseur)/2).unwrap_or(0.0) * facteur;
                                curseur = suivant.timestamp;

                                r.enregistrement.insert(curseur, PointCourbe::creer(curseur, cumul_val));
                            }
                        }
                    }
                    if curseur > fin {break;}
                }
            }
            
            // de meme s'il faut etendre
            if curseur < fin {
                if let Some((ts, pc)) = self.enregistrement.range(debut..fin).next(){
                    if let Some((ts_suivant, suivant)) = self.enregistrement.range(fin..).next()
                    && let Some(v) = self.valeur((fin+curseur)/2) {
                        cumul_val+=((fin - curseur) as f32) * v * facteur;
                        curseur = fin;

                        r.enregistrement.insert(curseur, PointCourbe::creer(curseur, cumul_val));
                    }
                    else{
                        cumul_val+=(fin - curseur) as f32 * pc.valeur * facteur;
                        curseur = fin;
                    
                        r.enregistrement.insert(curseur, PointCourbe::creer(curseur, cumul_val));
                    }
                }
                else {
                    curseur = fin;
                    
                    r.enregistrement.insert(curseur, PointCourbe::creer(curseur, cumul_val));
                }
            }
        }
        r
    }

    pub(crate) fn avance(&self, debut: i64, fin: i64, pas: i64, bibliotheque: &BibliothequeUnite) -> DCourbe {
        debug_assert!(debut<=fin);
        // on calcule une primitive de la fonction entre debut et fin valant zero au depart
        let mut r = DCourbe::creer();
        r.unite = self.unite.clone();
        if let Some(ru) = &r.unite{
            r.texte_unite = bibliotheque.unite_en_texte(ru);
        }


        let clefs : Vec<i64> = self.enregistrement.range(debut..fin+1).map(|(a,_)| *a).collect();

        if clefs.len() == 0 {
            return r;
        }

        for i in 0..clefs.len()-1 {
            if let Some(e) = self.enregistrement.get(&clefs[i]) {
                let mut enr = e.clone();
                enr.timestamp+=pas;
                r.enregistrement.insert(clefs[i] + pas, enr);
            }
            
        }
        
        r
    }

    pub(crate) fn enregistrement(&self) -> &BTreeMap<i64, PointCourbe> {
        &self.enregistrement
    }

    pub fn texte_unite(&self) -> &String {
        &self.texte_unite
    }

    pub fn texte_unite_valide(&self) -> bool {
        self.texte_unite_valide
    }
    
    
    pub(crate) fn changer_texte_unite(&mut self, nouveau_texte_unite: &String, bibliotheque:&BibliothequeUnite) -> bool {
        self.texte_unite = nouveau_texte_unite.clone();
        self.unite =  bibliotheque.unite_depuis_texte(nouveau_texte_unite);
        !self.unite.is_none()
    }
    
    pub(crate) fn changer_date_enregistrement(&mut self, ts: i64, sd: String) {
        if let Some(enr) = self.enregistrement.get_mut(&ts) {
            enr.changer_texte_date(sd);
        }

        let opc = self.enregistrement.remove(&ts);
        if let Some(pc) = opc {
            self.enregistrement.insert(pc.timestamp, pc);
        }
    }
    
    pub(crate) fn changer_valeur_enregistrement(&mut self, ts: i64, sv: String) {
        if let Some(enr) = self.enregistrement.get_mut(&ts) {
            enr.changer_texte_valeur(sv);
        }
    }

    pub(crate) fn changer_interpolation(&mut self, ts: i64, interpolation: Interpolation) {
        if let Some(enr) = self.enregistrement.get_mut(&ts) {
            enr.changer_interpolation(interpolation);
        }
    }
    
    pub(crate) fn ajouter_enregistrement_vierge(&mut self)  {
        let dernier = self.enregistrement.last_key_value().clone();
        if let Some((ts,dv)) = dernier {
            let mut dv_mut = dv.clone();
            dv_mut.changer_timestamp(dv_mut.timestamp() + 1);
            self.enregistrement.insert(ts+1, dv_mut);
        }
        else {
            let date = DDate::aujourdhui();

            if let Some(ts) = date.en_nombre() {
                self.enregistrement.insert(ts, PointCourbe::creer_depuis_date(date, 0.0));
            }
        }
    }
    
    /*pub(crate) fn texte(&self, bibliotheque:&BibliothequeUnite, date_actuelle: DDate) -> String {
        if let Some(ts) = date_actuelle.en_nombre()
        && let Some(v) = self.valeur(ts) {
            if let Some(u) = &self.unite {
                v.to_string()+" "+&bibliotheque.unite_en_texte(u)
            }
            else {
                v.to_string()
            }
            
        }
        else{
            String::new()
        }
    }*/
    
    pub(crate) fn debut(&self) -> Option<i64> {
        if let Some((debut,_)) = self.enregistrement.first_key_value()  {
            Some(*debut)
        }
        else{None}
    }

        pub(crate) fn fin(&self) -> Option<i64> {
        if let Some((fin,_)) = self.enregistrement.last_key_value()  {
            Some(*fin)
        }
        else{None}
    }
    
    pub(crate) fn scalaire(&self, facteur: DNombre, biblio_u: &BibliothequeUnite) -> DCourbe {
        let mut r = self.clone();

        if let Some(u_s) = &self.unite
        && let Some(u_a) = &facteur.unite() {
            let (u, f_conv) = u_s.multiplier(u_a, biblio_u);
            r.unite = Some(u);

            if let Some(v) = facteur.valeur(){
                for (ts, enr) in &mut r.enregistrement {
                    enr.valeur *= v * f_conv;
                }
            }
        }
        r
    }
    
    pub(crate) fn ajouter_enregistrement(&mut self, ts: i64, v: f32)  {
        self.enregistrement.insert(ts, PointCourbe::creer(ts, v));
    }
    

    
    
}

#[derive(Debug, Clone,Serialize, Deserialize)]
pub struct PointCourbe{
    texte_date:String,
    texte_valeur:String,
    texte_date_valide:bool,
    texte_valeur_valide:bool,
    pub timestamp:i64,
    pub valeur:f32,
    pub pente:f32,
    pub interpolation:Interpolation,
}

impl PointCourbe {
    pub fn creer_depuis_date(date:DDate, valeur:f32) -> Self {
        Self{
            texte_date : date.texte_brut().clone(),
            texte_valeur : valeur.to_string(),
            texte_date_valide : true,
            texte_valeur_valide : true,
            timestamp : date.en_nombre().unwrap_or(0),
            valeur : valeur,
            pente:0.0,
            interpolation : Interpolation::Lineaire,
        }
    }

    pub fn creer(timestamp:i64, valeur:f32) -> Self {
        if let Some(date) = DDate::depuis_nombre(timestamp) {
            Self{
                texte_date : date.texte_brut().clone(),
                texte_valeur : valeur.to_string(),
                texte_date_valide : true,
                texte_valeur_valide : true,
                timestamp,
                valeur,
                pente:0.0,
                interpolation : Interpolation::Lineaire,
            }
        }
        else{
            Self{
                texte_date : String::new(),
                texte_valeur : valeur.to_string(),
                texte_date_valide : true,
                texte_valeur_valide : true,
                timestamp,
                valeur,
                pente:0.0,
                interpolation : Interpolation::Lineaire,
            }
        }
    }

    pub fn en_date(&self) -> Option<DDate> {
        DDate::depuis_nombre(self.timestamp)
    }

    pub fn texte_date(&self) -> &String{
        &self.texte_date
    }

    pub fn texte_valeur(&self) -> &String{
        &self.texte_valeur
    }

    pub fn texte_date_valide(&self) -> bool{
        self.texte_date_valide
    }

    pub fn texte_valeur_valide(&self) -> bool{
        self.texte_valeur_valide
    }
    
    fn changer_texte_date(&mut self, sd: String)  {
        self.texte_date = sd.clone();
        
        let d = DDate::depuis_texte(&sd);
        if let Some(ts) = d.en_nombre() {
            self.timestamp = ts;
            self.texte_date_valide = true;
        }
        else{
            self.texte_date_valide = false;
        }
    }
    
    fn changer_texte_valeur(&mut self, sv: String) {
        self.texte_valeur = sv.clone();
        match sv.parse::<f32>() {
            Ok(v) => {
                self.valeur = v;
                self.texte_valeur_valide = true;
            },
            Err(_) => {
                self.texte_valeur_valide = false;
            },
        }
    }
    
    fn timestamp(&self) -> i64 {
        self.timestamp
    }

    fn changer_timestamp(&mut self, timestamp: i64) {
        let odate = DDate::depuis_nombre(timestamp);

        if let Some(date) = odate {
            self.timestamp = timestamp;
            self.texte_date = date.texte_brut().clone();
            self.texte_date_valide = true;
        }
        else {
            self.timestamp = timestamp;
            self.texte_date = String::new();
            self.texte_date_valide = false;
        }
       
    }
    
    fn changer_interpolation(&mut self, interpolation: Interpolation)  {
        self.interpolation = interpolation;
    }
}
