// un domaine de validite
// TODO : introduire les demi-univers
#[derive(Clone, Eq, PartialEq, Debug)]
pub enum VDomaine {
    Temporel(i64, i64),
    Neant,
    Univers,
}

impl VDomaine {
    /*pub fn contient(&self, autre:&VDomaine) -> bool {
        match self {
            VDomaine::Temporel(debut_s, fin_s) => {
                match autre {
                    VDomaine::Temporel(debut_autre, fin_autre) => {
                        return debut_s <= debut_autre && fin_s >= fin_autre
                    },
                    VDomaine::Neant => true,
                    VDomaine::Univers => false,
                }
            },
            VDomaine::Neant => {
                match autre {
                    VDomaine::Neant => true,
                    _ => false,
                }
            },
            VDomaine::Univers => true,
        }
    }*/

    pub fn contient_strictement(&self, autre:&VDomaine) -> bool {
        match self {
            VDomaine::Temporel(debut_s, fin_s) => {
                match autre {
                    VDomaine::Temporel(debut_autre, fin_autre) => {
                        return (debut_s < debut_autre && fin_s >= fin_autre) || (debut_s <= debut_autre && fin_s > fin_autre)
                    },
                    VDomaine::Neant => true,
                    VDomaine::Univers => false,
                }
            },
            VDomaine::Neant => false,
            VDomaine::Univers => {
                match autre {
                    VDomaine::Univers => false,
                    _ => true,
                }
            },
        }
    }
    
    // quel part de domaine est contenu dans self
    pub fn taux_intersection(&self, domaine: &VDomaine) -> f32 {
        match self {
            VDomaine::Temporel(debut_s, fin_s) => {
                match domaine {
                    VDomaine::Temporel(debut_autre, fin_autre) => {
                        let debut_inter = debut_s.max(debut_autre);
                        let fin_inter = fin_s.min(fin_s);

                        (fin_inter - debut_inter) as f32 / (fin_autre - debut_autre) as f32
                    },
                    VDomaine::Neant => 1.0,
                    VDomaine::Univers => 0.0,
                }
            },
            VDomaine::Neant => 0.0,
            VDomaine::Univers => 1.0,
        }
    }

    pub fn intersection(&self, domaine: &VDomaine) -> VDomaine {
        match self {
            VDomaine::Temporel(debut_s, fin_s) => {
                match domaine {
                    VDomaine::Temporel(debut_autre, fin_autre) => {
                        let debut_inter = debut_s.max(debut_autre);
                        let fin_inter = fin_s.min(fin_autre);

                        if debut_inter <= fin_inter {
                            VDomaine::Temporel(*debut_inter, *fin_inter)
                        }
                        else {
                            VDomaine::Neant
                        }
                        
                    },
                    VDomaine::Neant => VDomaine::Neant,
                    VDomaine::Univers => self.clone(),
                }
            },
            VDomaine::Neant => VDomaine::Neant,
            VDomaine::Univers => domaine.clone(),
        }
    }
    
    pub(crate) fn defini(&self) -> bool {
        match self {
            VDomaine::Temporel(_, _) => true,
            VDomaine::Neant => false,
            VDomaine::Univers => true,
        }
    }
    
    pub(crate) fn etendre(&self, pas: i64) -> Self {
        match self {
            VDomaine::Temporel(debut, fin) => VDomaine::Temporel(debut - pas, fin + pas),
            VDomaine::Neant => VDomaine::Neant,
            VDomaine::Univers => VDomaine::Univers,
        }
    }

    pub(crate) fn deplacer(&self, pas: i64) -> Self {
        match self {
            VDomaine::Temporel(debut, fin) => VDomaine::Temporel(debut + pas, fin + pas),
            VDomaine::Neant => VDomaine::Neant,
            VDomaine::Univers => VDomaine::Univers,
        }
    }
    
    // ce qui se situe apres autre dans self
    pub(crate) fn droite(&self, autre: &VDomaine) -> VDomaine {
        match self {
            VDomaine::Temporel(_debut, fin) => {
                match autre {
                    VDomaine::Temporel(_, f_a) => {
                        if f_a > fin {
                            VDomaine::Neant
                        }
                        else {
                            VDomaine::Temporel(*f_a, *fin)
                        }
                    },
                    VDomaine::Neant => self.clone(),
                    VDomaine::Univers => VDomaine::Neant,
                }
            },
            VDomaine::Neant => VDomaine::Neant,
            VDomaine::Univers => VDomaine::Neant,
        }
    }
    
    pub(crate) fn contient_instant(&self, k: i64) -> bool {
        match self {
            VDomaine::Temporel(debut, fin) => {
                k >= *debut && k <= *fin
            },
            VDomaine::Neant => false,
            VDomaine::Univers => true,
        }
    }
}