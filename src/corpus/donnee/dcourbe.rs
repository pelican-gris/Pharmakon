pub mod pointcourbe;

use std::collections::{BTreeMap, BTreeSet, HashMap};

use serde::{Deserialize, Serialize};

use crate::calculateur::domaine_validite::{ VDomaine};
use crate::corpus::donnee::dtexte::DTexte;
use crate::corpus::donnee::fiabilite::NiveauFiabilite::D;
use crate::corpus::donnee::{DonneeBrut, Parametre, TypeDonnee};
use crate::corpus::donnee::ddonnee::DDonneeBrut;
use crate::corpus::donnee::unite::{BibliothequeUnite, PossedeUnite, Unite};
use crate::message::message::AttributMessage;

use super::ddate::DDate;
use super::dnombre::DNombre;
use pointcourbe::*;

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
    enregistrement:HashMap<usize, PointCourbe>,
    ordre:BTreeMap<i64, Vec<usize>>,
    id_maitre:usize,
}

impl DDonneeBrut for DCourbe {
    fn synthese(&self, date_actuelle: Option<DDate>) -> String {
        if let Some(da) = date_actuelle.clone() {
            match self.valeur(da.en_nombre(), false) {
                Some(v) => v.synthese(date_actuelle),
                None => String::new(),
            }
        }
        else {String::from("-")}
    }
    
    fn convertir_type(&self, td: super::TypeDonnee/*, bibliotheque:&BibliothequeUnite*/, date_actuelle:Option<DDate>) -> Option<super::DonneeBrut> {
        match td {
            TypeDonnee::Texte => {
                Some(DonneeBrut::Texte(DTexte::depuis_texte(self.synthese(date_actuelle))))
            },
            TypeDonnee::Courbe => {
                Some(DonneeBrut::Courbe(self.clone()))
            },
            _ => None,
        }
    }
    
    fn scale(&self, facteur:f32) -> Option<DonneeBrut> {
        let mut r = DCourbe::creer();

        for (_,e) in &self.enregistrement {
            if let Some(v) = e.valeur.contenu() 
            && let Some(d) = e.date.contenu() {
                r.ajouter_enregistrement(d.clone(), v.scale_dn(facteur), e.interpolation.clone());
            }
        }
        Some(DonneeBrut::Courbe(r))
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
    
    fn affiner(&self, a:&DonneeBrut) -> Option<DonneeBrut> {
        let mut r = self.clone();
        match a {
            DonneeBrut::Courbe(aoc) => {
                let mut autre_enr = aoc.enregistrement.clone();

                let validite = self.validité();

                if let Some((fin,_)) = self.ordre.last_key_value(){
                    autre_enr.retain(|_,v| {if let Some(d) = v.date.contenu() {!validite.contient_instant(d.en_nombre())} else {false}});
                }
  
                for (_,e) in autre_enr {
                    if let Some(dc) = e.date.contenu()
                    && let Some(dv) = e.valeur.contenu() {
                        r.ajouter_enregistrement(dc.clone(), dv.clone(), e.interpolation);
                    }
                }
            },
            _ => {}
        }

        Some(DonneeBrut::Courbe(r))
    }
    
    fn oppose(&self) -> Option<DonneeBrut> {
        self.scale(-1.0)
    }

    fn sub(&self, autre_raw:&DonneeBrut, domaine:&VDomaine) -> Option<DonneeBrut> {
        match autre_raw.oppose() {
            Some(a) => self.add(&a, domaine),
            None => None,
        }
    }

    //fn add(&self, autre:&Donnee, biblio_u:&BibliothequeUnite) -> Option<Donnee>
    fn add(&self, donnee:&DonneeBrut, domaine:&VDomaine) -> Option<DonneeBrut> {
        match donnee {
            DonneeBrut::Nombre(dnombre) => {
                let mut r = DCourbe::creer();

                for (_,e) in &self.enregistrement {
                    if let Some(v) = e.valeur.contenu() 
                    && let Some(d) = e.date.contenu() {
                        r.ajouter_enregistrement(d.clone(), v.add_dn(dnombre), e.interpolation.clone());
                    }
                }
                Some(DonneeBrut::Courbe(r))
            },
            DonneeBrut::Courbe(autre) => {
                let mut r = DCourbe::creer();

                let mut enr_fus:Vec<i64> = self.ordre.iter().filter(|(k,_)| domaine.contient_instant(**k)).map(|(k,_)| *k).collect();
                enr_fus.append(&mut autre.ordre.iter().filter(|(k,_)| domaine.contient_instant(**k)).map(|(k,_)| *k).collect());

                if let VDomaine::Temporel(debut, fin) = domaine {
                    enr_fus.push(*debut);
                    enr_fus.push(*fin);
                }
                
                for ts in enr_fus {
                    if let Some(va) = self.valeur(ts, false)
                    && let Some(vb) = autre.valeur(ts, false)
                    && let Some(pa) = self.pente(ts)
                    && let Some(pb) = autre.pente(ts) {
                        let date = DDate::depuis_nombre(ts);
                        let id = r.ajouter_enregistrement(date, va.add_dn(&vb), Interpolation::Pente);

                        if let Some(e) = r.enregistrement.get_mut(&id) {
                            e.changer_pente(pa+pb);
                        }
                    }
                }
                Some(DonneeBrut::Courbe(r))
            },
            _ => None,
        }
        
    }
    
    fn inverse(&self) -> Option<DonneeBrut> {
        let mut r = DCourbe::creer();

        for (_,e) in &self.enregistrement {
            if let Some(v) = e.valeur.contenu() 
            && let Some(d) = e.date.contenu()
            && let Some(inv) = v.inverse_dn() {
                r.ajouter_enregistrement(d.clone(), inv, e.interpolation.clone());
            }
        }
        Some(DonneeBrut::Courbe(r))
    }

    fn div(&self, autre_raw:&DonneeBrut, domaine:&VDomaine) -> Option<DonneeBrut> {
        match autre_raw.inverse() {
            Some(a) => self.mul(&a, domaine),
            None => None,
        }
    }

    fn mul(&self, donnee:&DonneeBrut, domaine:&VDomaine) -> Option<DonneeBrut> {
        match donnee {
            DonneeBrut::Nombre(dnombre) => {
                let mut r = DCourbe::creer();

                for (_,e) in &self.enregistrement {
                    if let Some(v) = e.valeur.contenu() 
                    && let Some(d) = e.date.contenu() {
                        r.ajouter_enregistrement(d.clone(), v.mul_dn(dnombre), e.interpolation.clone());
                    }
                }
                Some(DonneeBrut::Courbe(r))
            },
            DonneeBrut::Courbe(autre) => {
                let mut r = DCourbe::creer();

                let mut enr_fus:Vec<i64> = self.ordre.iter().filter(|(k,_)| domaine.contient_instant(**k)).map(|(k,_)| *k).collect();
                enr_fus.append(&mut autre.ordre.iter().filter(|(k,_)| domaine.contient_instant(**k)).map(|(k,_)| *k).collect());

                if let VDomaine::Temporel(debut, fin) = domaine {
                    enr_fus.push(*debut);
                    enr_fus.push(*fin);
                }
                
                for ts in enr_fus {
                    if let Some(va) = self.valeur(ts, false)
                    && let Some(vb) = autre.valeur(ts, false)
                    && let Some(pa) = self.pente(ts)
                    && let Some(pb) = autre.pente(ts) {
                        let date = DDate::depuis_nombre(ts);

                        let id = r.ajouter_enregistrement(date, va.mul_dn(&vb), Interpolation::Pente);

                        if let Some(e) = r.enregistrement.get_mut(&id) {
                            e.changer_pente(pa+pb);
                        }
                    }
                }
                Some(DonneeBrut::Courbe(r))
            },
            _ => None,
        }
        
    }

    fn synthese_editable(&self) -> bool {
        false
    }
}

impl DCourbe {
    pub fn creer() -> Self {
        Self { 
            //texte_unite: String::new(), 
            enregistrement: HashMap::new(), 
            ordre : BTreeMap::new(),
            id_maitre:0,
            //unite,
            //texte_unite_valide:true 
        }
    }

    pub fn valeur(&self, dt:i64, etendu:bool) -> Option<DNombre> {
        if let Some((debut,_)) = self.ordre.first_key_value() 
        && let Some((fin,_)) = self.ordre.last_key_value()
        && dt >= *debut && dt <= *fin {
            debug_assert!(debut<=fin);
            // on recupere le point juste avant et le point juste apres
            if let Some((precedent,prec_pc_id_vec)) = self.ordre.range(debut..&(dt+1)).last() 
            && let Some((suivant,suiv_pc_id_vec)) = self.ordre.range(&(dt+1)..).next()
            && let Some(prec_pc_id) = prec_pc_id_vec.get(0)
            && let Some(suiv_pc_id) = suiv_pc_id_vec.get(0)
            && let Some(prec_pc) = self.enregistrement.get(&prec_pc_id) 
            && let Some(suiv_pc) = self.enregistrement.get(&suiv_pc_id)
            && let Some(prec_pc_cont) = prec_pc.valeur.contenu()
            && let Some(suiv_pc_cont) = suiv_pc.valeur.contenu() {
                // on calcule en fonction du mode d'interpolation
                return match prec_pc.interpolation {
                    Interpolation::Constant => Some(prec_pc_cont.clone()),
                    Interpolation::Lineaire =>  Some(DNombre::creer(prec_pc_cont.valeur() + (suiv_pc_cont.valeur() - prec_pc_cont.valeur())* ((dt - precedent) as f32)/((suivant - precedent) as f32))),
                    Interpolation::Pente => Some(DNombre::creer(prec_pc_cont.valeur() + prec_pc.pente()*((dt - debut) as f32))),
                };
            }
        }
        // si on est sur le dernier point
        if let Some(point_vec) = self.ordre.get(&dt) 
        && let Some(point_id) = point_vec.get(0)
        && let Some(point) = self.enregistrement.get(point_id) {
            return point.valeur.contenu().clone();
        }

        if etendu {
            if let Some((debut,id_vec)) = self.ordre.first_key_value()
            && dt <= *debut
            && let Some(id) = id_vec.get(0)
            && let Some(e) = self.enregistrement.get(id) {
                return e.valeur.contenu().clone();
            }
            if let Some((fin,id_vec)) = self.ordre.last_key_value()
            && dt >= *fin
            && let Some(id) = id_vec.get(0)
            && let Some(e) = self.enregistrement.get(id) {
                return e.valeur.contenu().clone();
            }
        }
        None
    }

    
    pub fn pente(&self, dt:i64) -> Option<f32> {
        if let Some((debut,_)) = self.ordre.first_key_value() 
        && let Some((fin,_)) = self.ordre.last_key_value()
        && dt >= *debut && dt <= *fin {
            debug_assert!(debut<=fin);
            // on recupere le point juste avant et le point juste apres
            if let Some((precedent,prec_pc_id_vec)) = self.ordre.range(debut..&(dt+1)).last() 
            && let Some((suivant,suiv_pc_id_vec)) = self.ordre.range(&(dt+1)..).next()
            && let Some(prec_pc_id) = prec_pc_id_vec.get(0)
            && let Some(suiv_pc_id) = suiv_pc_id_vec.get(0)
            && let Some(prec_pc) = self.enregistrement.get(&prec_pc_id) 
            && let Some(suiv_pc) = self.enregistrement.get(&suiv_pc_id)
            && let Some(prec_pc_cont) = prec_pc.valeur.contenu()
            && let Some(suiv_pc_cont) = suiv_pc.valeur.contenu() {
                // on calcule en fonction du mode d'interpolation
                return match prec_pc.interpolation {
                    Interpolation::Constant => Some(0.0),
                    Interpolation::Lineaire => Some((suiv_pc_cont.valeur() - prec_pc_cont.valeur())/((suivant - precedent) as f32)),
                    Interpolation::Pente => Some(prec_pc.pente),
                };
            }
        }
        // si on est sur le dernier point
        if let Some(point_vec) = self.ordre.get(&dt) 
        && let Some(point_id) = point_vec.get(0)
        && let Some(point) = self.enregistrement.get(point_id) {
            return Some(0.0);
        }

        None
    }


    pub fn primitive(&self, val_init:DNombre, domaine:VDomaine, pas : i64, bibliotheque:&BibliothequeUnite) -> Self {
        let mut r = Self::creer();
        if let VDomaine::Temporel(debut, fin) = domaine {
            let mut points_clefs:BTreeSet<i64> = self.ordre.keys().clone().map(|a| *a).collect();
            points_clefs.retain(|k| domaine.contient_instant(*k));

            
            points_clefs.insert(debut);
            points_clefs.insert(fin);
            

            // on rajoute des clefs intermediaires
            let mut a_ajouter = BTreeSet::new();

            if let Some(premier) = points_clefs.iter().next() {
                let mut ancien = *premier;
                for k in &points_clefs {
                    if ancien+pas < *k {
                        for i in ((ancien+pas)..*k).step_by(pas as usize) {
                            a_ajouter.insert(i);
                        }
                    }
                    ancien = *k;
                }
            }

            points_clefs.append(&mut a_ajouter);

            // et maintenant on crée juste la courbe
            let mut curseur = debut;
            let mut val = val_init.clone();
            for pc in &points_clefs {
                if let Some(v) =self.valeur(*pc, true) {
                    //println!("V0 : {:?} - v {:?} - [{} -> {}]", val, v, curseur, pc);
                    val = val.add_dn(&v.scale_dn((pc - curseur) as f32));
                    //println!("V1 : {:?}", val);
                    r.ajouter_enregistrement(DDate::depuis_nombre(*pc), val.clone(), Interpolation::Lineaire);
                    
                    curseur = *pc;

                }
            }
        }
        r
    }

    pub(crate) fn avance(&self, debut: i64, fin: i64, pas: i64, bibliotheque: &BibliothequeUnite) -> DCourbe {
        let mut r = DCourbe::creer();

        for (_,e) in &self.enregistrement {
            if let Some(v) = e.valeur.contenu() 
            && let Some(d) = e.date.contenu() {
                r.ajouter_enregistrement(DDate::depuis_nombre(d.en_nombre()+pas), v.clone(), e.interpolation.clone());
            }
        }

        r
        /*debug_assert!(debut<=fin);
        // on calcule une primitive de la fonction entre debut et fin valant zero au depart
        let mut r = DCourbe::creer(None);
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
        
        r*/
    }

    pub(crate) fn enregistrement(&self) -> &HashMap<usize, PointCourbe> {
        &self.enregistrement
    }

    pub(crate) fn ordre(&self) -> &BTreeMap<i64, Vec<usize>> {
        &self.ordre
    }

    pub(crate) fn ajouter_enregistrement(&mut self, ts: DDate, v: DNombre, interpolation:Interpolation) -> usize {
        self.id_maitre+=1;
        self.enregistrement.insert(self.id_maitre, PointCourbe::creer(ts.clone(), v, interpolation));

        if let Some(vec) = self.ordre.get_mut(&ts.en_nombre()) {
            vec.push(self.id_maitre);
        }
        else {
            self.ordre.insert(ts.en_nombre(), vec![self.id_maitre]);
        }

        self.id_maitre
    }

    pub(crate) fn debut(&self) -> Option<i64> {
        Some(*self.ordre.first_key_value()?.0)
    }

    pub(crate) fn fin(&self) -> Option<i64> {
        Some(*self.ordre.last_key_value()?.0)
    }

    pub(crate) fn actualiser(&mut self, message: AttributMessage, bibliotheque: &BibliothequeUnite, date_actuelle: Option<DDate>) {
        match message {
            AttributMessage::ChangerDateEnregistrement(id, date) => {
                if let Some(e) = self.enregistrement.get_mut(&id){
                    let ancienne_date = match e.date.contenu() {
                        Some(a) => a.en_nombre(),
                        None => 0,
                    };

                    e.changer_texte_date(date);

                    let mut asuppr = false;
                    if let Some(v) = self.ordre.get_mut(&ancienne_date) {
                        v.retain(|k| k != &id);
                        if v.len() == 0 {asuppr=true}
                    }
                    if asuppr {
                        self.ordre.remove(&ancienne_date);
                    }

                    let nouvelle_date = match e.date.contenu() {
                        Some(a) => a.en_nombre(),
                        None => 0,
                    };

                    if let Some(v) = self.ordre.get_mut(&nouvelle_date) {
                        v.push(id);
                    }
                    else {
                        self.ordre.insert(nouvelle_date, vec![id]);
                    }


                    
                }
            },
            AttributMessage::ChangerValeurEnregistrement(id, val) => {
                if let Some(e) = self.enregistrement.get_mut(&id){
                    e.changer_texte_valeur(val);
                }
            },
            AttributMessage::ChangerInterpolationEnregistrement(id, interpolation) => {
                if let Some(e) = self.enregistrement.get_mut(&id){
                    e.changer_interpolation(interpolation);
                }
            },
            AttributMessage::AjouterEnregistrement => {
                self.ajouter_enregistrement(DDate::aujourdhui(), DNombre::creer(0.0), Interpolation::Lineaire);
            },
            _ => {}
        }
    }

    /*pub fn texte_unite(&self) -> &String {
        &self.texte_unite
    }

    pub fn texte_unite_valide(&self) -> bool {
        self.texte_unite_valide
    }
    
    
    pub(crate) fn changer_texte_unite(&mut self, nouveau_texte_unite: &String, bibliotheque:&BibliothequeUnite) -> bool {
        self.texte_unite = nouveau_texte_unite.clone();
        self.unite =  bibliotheque.unite_depuis_texte(nouveau_texte_unite);
        !self.unite.is_none()
    }*/
    
    /*pub(crate) fn changer_date_enregistrement(&mut self, ts: i64, sd: String) {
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
    
    
    

    
    /*pub(crate) fn scalaire(&self, facteur: DNombre, biblio_u: &BibliothequeUnite) -> DCourbe {
        let mut r = self.clone();

        if let Some(u_s) = &self.unite
        && let Some(u_a) = &facteur.unite() {
            let (u, f_conv) = u_s.multiplier(u_a, biblio_u);
            r.unite = Some(u);

            if let Some(v) = facteur.valeur(){
                for (_ts, enr) in &mut r.enregistrement {
                    enr.valeur *= v * f_conv;
                }
            }
        }
        r
    }*/
    
    pub(crate) fn ajouter_enregistrement(&mut self, ts: DDate, v: DNombre, interpolation:Interpolation) -> usize {
        self.id_maitre+=1;
        self.enregistrement.insert(self.id_maitre, PointCourbe::creer(ts, v, interpolation));

        if let Some(vec) = self.ordre.get_mut(&ts.en_nombre()) {
            vec.push(self.id_maitre);
        }
        else {
            self.ordre.insert(ts.en_nombre(), vec![self.id_maitre]);
        }

        self.id_maitre
    }
    
    fn acceder_enregistrement_mut(&mut self, id: usize) -> Option<&mut PointCourbe> {
        self.enregistrement.get_mut(&id)
    }*/
    

    
    
}
