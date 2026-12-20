use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

use crate::{calculateur::domaine_validite::VDomaine, corpus::donnee::{GenerateurTypeDonnee, TypeDonnee, ddonnee::DDonneeBrut, dnombre::DNombre, unite::{PossedeUnite, Unite}}, outils::listefloat::EnsembleOrdonneeFloat};

pub trait PossedeMaillage {
    fn maillage(&self) -> Option<Maillage>;
    fn editer_structure(&mut self, m:Maillage);
    fn maillage_defini(&self) -> bool;
}

// l'id et la dimension
#[derive(Debug, Clone)]
pub struct PDim(usize, usize);

#[derive(Debug, Clone)]
pub struct Maillage {
    //subdiv : Vec<usize>,
    // l'id et la taille 
    ids:Vec<PDim>,
    defini:bool,
}

#[derive(Debug, Clone)]
pub struct LocalisationMaillage {
    pub loc:BTreeMap<usize, usize>,
}
impl LocalisationMaillage {
    fn vide() -> LocalisationMaillage {
        Self{loc:BTreeMap::new()}
    }
    
    fn prolonger(&self, id_maillage: usize, i: usize) -> LocalisationMaillage {
        let mut loc = self.loc.clone();
        loc.insert(id_maillage, i);
        Self{loc}
    }

    pub fn est_vide(&self) -> bool {
        self.loc.len() == 0
    }
    
    fn contient(&self, id_maillage: usize) -> bool {
        self.loc.get(&id_maillage).is_some()
    }
    
    fn retirer(&self, id_maillage: usize) ->Self {
        let mut loc = BTreeMap::new();
        for (id_m,b) in &self.loc {
            if *id_m != id_maillage {
                loc.insert(*id_m, *b);
            }
        }

        Self{loc}
    }
    
    fn position_sur(&self, id_maillage: usize) -> Option<&usize> {
        self.loc.get(&id_maillage)
    }
}

impl Maillage {
    fn vide() -> Maillage {
        Self{ids:vec![], defini:false}
    }
    
    fn creer(ids: Vec<PDim>) -> Maillage {
        Self{ids, defini:true}
    }

    fn ajouter_p_dim(&mut self, p:PDim) {
        self.ids.push(p);
    }
    
    fn ajouter(&mut self, maillage: Maillage)  {
        self.ids.append(&mut maillage.ids.clone())
    }
    
    fn acceder(&self, i: usize) -> Option<&PDim> {
        self.ids.get(i)
    }
    
    fn retirer(&mut self, i: usize) {
        self.ids.remove(i);
    }
}

#[derive(Debug, Clone,Serialize, Deserialize)]
pub enum ArbreValeur {
    // l'idnetifiant de mailalge et les valeurs
    Branchement(usize, Vec<ArbreValeur>),
    Feuille(Option<f32>),
}

impl ArbreValeur {
    pub fn maillage(&self) -> Option<Maillage> {
        let mut m = Maillage::vide();
        if let ArbreValeur::Branchement(id_maillage, avs) = &self {
            m.ajouter_p_dim(PDim(*id_maillage, avs.len()));
            if let Some(av) = avs.get(0)
            && let Some(ml) = av.maillage() {
                m.ajouter(ml);
            }
        }
        Some(m)
    }

    pub fn generer_depuis_structure(m:Maillage) -> Self {
        // ici on recrée toute la structure
        if let Some(PDim(id, sub)) = m.acceder(0) {
            let mut m2 = m.clone();
            m2.retirer(0);

            let mut rv = Vec::new();
            for _i in 0..*sub {
                rv.push(Self::generer_depuis_structure(m2.clone()));
            }

            ArbreValeur::Branchement(*id, rv)
        }
        else {
            ArbreValeur::Feuille(None)
        }
    }
}

impl ArbreValeur {
    pub fn moment(&self, n:i32) -> Option<f32> {
        match self {
            ArbreValeur::Branchement(_,arbre_valeurs) => {
                let somme = arbre_valeurs.iter().fold(Some(0.0), |a,b| if let Some(al) = a && let Some(m) = b.moment(n) {Some(al+m)} else {None});
                
                match somme {
                    Some(s) => {Some(s/arbre_valeurs.len() as f32)},
                    None => None,
                }
                
            },
            ArbreValeur::Feuille(v) => {
                match v {
                    Some(vl) => Some(*&vl.powi(n)),
                    None => None,
                }
            } 
        }
    }

    pub fn moyenne(&self) -> Option<f32> {
        self.moment(1)
    }

    pub fn ecart_type(&self) -> Option<f32> {
        if let Some(m1) = self.moment(1)
        && let Some(m2) = self.moment(2) {
            Some((m2-m1.powi(2)).sqrt())
        }
        else {None}
    }

    pub fn valeurs_feuilles_actives(&self) -> EnsembleOrdonneeFloat<LocalisationMaillage> {
        match self {
            ArbreValeur::Branchement(id_maillage,arbre_valeurs) => {
                let mut r = EnsembleOrdonneeFloat::creer();

                for i in 0..arbre_valeurs.len() {
                    if let Some(av) = arbre_valeurs.get(i){
                        let c = av.valeurs_feuilles_actives();
                        r.append(c.map(|m| m.prolonger(*id_maillage, i)));
                    }
                }


                r
            },
            ArbreValeur::Feuille(v) => {
                let mut r = EnsembleOrdonneeFloat::creer();
                match v {
                    Some(vl) => {r.insert(*vl, LocalisationMaillage::vide())},
                    None => {},
                }
                r
            }
        }
    }
    
    fn cumul_distrib(&self) -> CumulProba {
        let vs= self.valeurs_feuilles_actives();

        let mut cumul = EnsembleOrdonneeFloat::creer();

        let mut cumul_val = 0.0;
        for (v,_) in vs.valeurs() {
            cumul_val+=self.densite();
            cumul.insert(v, cumul_val);
        }

        CumulProba { distribution: cumul, diracs: EnsembleOrdonneeFloat::creer()}
    }
    
    fn densite(&self) -> f32 {
        match self {
            ArbreValeur::Branchement(_,arbre_valeurs) => {
                if let Some(e) = arbre_valeurs.get(0) {
                    e.densite()/arbre_valeurs.len() as f32
                }
                else {
                    debug_assert!(false, "fgzs");
                    1.0
                }
            },
            ArbreValeur::Feuille(_) => 1.0,
        }
    }
    
    fn editer(&mut self, loc: LocalisationMaillage, val: f32) {
        match self {
            ArbreValeur::Branchement(id_maillage,arbre_valeurs) => {
                if loc.contient(*id_maillage) {
                    let loc2 = loc.retirer(*id_maillage);
                    let o_position = loc.position_sur(*id_maillage);

                    if let Some(position) = o_position
                    && let Some(av) = arbre_valeurs.get_mut(*position) {
                        av.editer(loc2, val);
                    }
                    else{
                        // normalement on ne devrait pas envoyer vers une position inexistante !
                        debug_assert!(false);
                    }
                }
            },
            ArbreValeur::Feuille(v) => {
                debug_assert!(loc.est_vide());
                *v = Some(val);
            },
        }
    }
    

}
#[derive(Debug, Clone,Serialize, Deserialize)]
pub struct DProba {
    generateur:GenerateurTypeDonnee,
    //maillages:Maillage,
    //maillage:Option<Maillage>,
    valeurs:Option<ArbreValeur>,
    unite:Option<Unite>,
}

impl PossedeMaillage for DProba {
    fn maillage(&self) -> Option<Maillage> {
        match &self.valeurs {
            Some(vs) => vs.maillage(),
            None => None,
        }
    }

    fn editer_structure(&mut self, m:Maillage) {
        match &mut self.valeurs {
            Some(vs) => *vs = ArbreValeur::generer_depuis_structure(m),
            None => {},
        }
    }
    
    fn maillage_defini(&self) -> bool {
        self.valeurs.is_some()
    }
}

impl DProba {
    pub(crate) fn creer(generateur: super::GenerateurTypeDonnee) -> DProba {
        match generateur {
            super::GenerateurTypeDonnee::SansGenerateur => {
                Self { /*maillages: Maillage::vide(),*/valeurs: None, unite: None, generateur }
            },
            /*super::GenerateurTypeDonnee::LoiNormale => {
                todo!()
            },*/
            super::GenerateurTypeDonnee::LoiUniforme(id) => {
                //let maillage = Maillage{subdiv : vec![50]};
                let vs = (0..50).map(|v| ArbreValeur::Feuille(Some(v as f32/49.0 as f32))).collect();


                Self { /*maillages:Maillage::creer(vec![id]),*/ valeurs: Some(ArbreValeur::Branchement(id, vs)), unite: None, generateur }
            },
        }
    }

    pub fn moyenne(&self) -> Option<f32> {
        match &self.valeurs {
            Some(v) => v.moyenne(),
            None => None,
        }
    }

    pub fn ecart_type(&self) -> Option<f32> {
        match &self.valeurs {
            Some(v) => v.ecart_type(),
            None => None,
        }
    }
}

impl PossedeUnite for DProba {
    fn unite(&self) -> &Option<Unite> {
        &self.unite
    }

    fn changer_unite(&mut self, u:Unite, _biblio_u:&super::unite::BibliothequeUnite) {
        self.unite = Some(u)
    }
}

impl DDonneeBrut for DProba {
    fn synthese(&self, bibliotheque:&super::unite::BibliothequeUnite, _date_actuelle: super::ddate::DDate) -> String {
        let mut r = String::new();
        if let Some(v) = &self.valeurs
        && let Some(moy) = v.moyenne() {
            r+=&(moy.to_string()+" ");
        }

        if let Some(u) = &self.unite {
            r+=&bibliotheque.unite_en_texte(u);
        }
        r
    }
    
    fn convertir_type(&self, td: super::TypeDonnee, bibliotheque:&super::unite::BibliothequeUnite, _date_actuelle:super::ddate::DDate) -> Option<super::DonneeBrut> {
        
        if let Some(u) = &self.unite
        && let Some(valeurs) = &self.valeurs
        && let Some(moy) = valeurs.moyenne() {
            match td {
                TypeDonnee::Nombre => Some(super::DonneeBrut::Nombre(DNombre::creer(Some(moy), Some(u.clone()), bibliotheque))),
                _ => None
            }
        }
        else { None }
    }
    
    fn valide(&self) -> bool {
        !self.valeurs.is_none()
    }
    
    fn validité(&self) -> VDomaine {
        if self.valide() {VDomaine::Univers} else {VDomaine::Neant}
    }
    
    fn affiner(&mut self, _autre:&super::DonneeBrut, _biblio_u:&super::unite::BibliothequeUnite) {
        
    }
    
    fn add(&self, autre:&super::DonneeBrut, _biblio_u:&super::unite::BibliothequeUnite, _domaine:&VDomaine) -> Option<super::DonneeBrut> {
        match autre {
            super::DonneeBrut::Nombre(_dnombre) => {
                todo!();
                let mut r = self.clone();

                if let Some(vs) = self.valeurs
                && let Some(mut r_vs) = r.valeurs {
                    for (v, loc) in vs.valeurs_feuilles_actives().valeurs() {
                        r_vs.editer(loc, v);
                    }
                }
                Some(super::DonneeBrut::Probabilité(r))
            },
            super::DonneeBrut::Probabilité(_dproba) => {
                todo!();
                None
            },
            _=> {None}
        }
    }
    
    fn sub(&self, _autre:&super::DonneeBrut, _biblio_u:&super::unite::BibliothequeUnite, _domaine:&VDomaine) -> Option<super::DonneeBrut> {
        None
    }
    
    fn oppose(&self, _biblio_u:&super::unite::BibliothequeUnite) -> Option<super::DonneeBrut> {
        None
    }
    
    fn synthese_editable(&self) -> bool {
        false
    }
}

pub struct CumulProba {
    distribution:EnsembleOrdonneeFloat<f32>,
    diracs:EnsembleOrdonneeFloat<f32>,
}
impl CumulProba {
    pub(crate) fn courbe(&self) -> EnsembleOrdonneeFloat<f32> {
        let mut old_v = 0.0;
        let mut r = EnsembleOrdonneeFloat::creer();
        for (k, v) in self.distribution.valeurs() {
            r.insert(k, v-old_v);
            old_v = v;
        }

        r
    }
}

impl DProba {
    pub fn cumul_distrib(&self) -> Option<CumulProba> {
        match &self.valeurs {
            Some(vs) => Some(vs.cumul_distrib()),
            None => None,
        }
    }
}