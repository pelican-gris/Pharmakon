use crate::calculateur::domaine_validite::VDomaine;
use crate::corpus::corpus::Corpus;
use crate::corpus::donnee::ddonnee::DDonnee;
use crate::corpus::donnee::unite::{BibliothequeUnite, PossedeUnite, Unite};
use crate::corpus::donnee::{Donnee, TypeDonnee};

#[derive(Clone, PartialEq, Eq)]
pub enum TypeDonneeCalc {
    Simple(TypeDonnee),
    Liste(Box<TypeDonneeCalc>),
    Texte,
    Nombre,
    Vide,
}

impl std::fmt::Display for TypeDonneeCalc {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            TypeDonneeCalc::Simple(type_donnee) => type_donnee.fmt(f),
            TypeDonneeCalc::Liste(type_donnee_calc) => type_donnee_calc.fmt(f),
            TypeDonneeCalc::Texte => f.write_str("ctexte"),
            TypeDonneeCalc::Nombre => f.write_str("cnombre"),
            TypeDonneeCalc::Vide => f.write_str("vide"),
        }
    }
}

#[derive(Debug)]
pub enum DonneeCalc {
    Simple(MetaDonneeCalc, Donnee),
    Liste(MetaDonneeCalc, Vec<usize>),
    Texte(MetaDonneeCalc, String),
    Nombre(MetaDonneeCalc, f32),
    // normalement ne doit pas être utilisé (à suppr ? @TODO)
    Vide(MetaDonneeCalc),
}

impl DonneeCalc {
    pub(crate) fn depuis(d: Donnee, id:usize) -> DonneeCalc {
        DonneeCalc::Simple(MetaDonneeCalc::creer(/*d.validite(),*/ id), d)
    }
    
    pub(crate) fn depuis_nombre(f: f32, id:usize) -> DonneeCalc {
        DonneeCalc::Nombre(MetaDonneeCalc::creer(/*VDomaine::Univers,*/ id), f)
    }

    pub(crate) fn depuis_texte(t: String, id:usize) -> DonneeCalc {
        DonneeCalc::Texte(MetaDonneeCalc::creer(/*VDomaine::Univers,*/ id), t)
    }

    // false ou true ? Neant ou minimum des elments internes ?
    pub(crate) fn depuis_liste(l: Vec<usize>, id:usize) -> DonneeCalc {
        DonneeCalc::Liste(MetaDonneeCalc::creer(/*VDomaine::Neant,*/ id), l)
    }

    pub(crate) fn depuis_vide(id:usize) -> DonneeCalc {
        DonneeCalc::Vide(MetaDonneeCalc::creer(/*VDomaine::Univers,*/ id))
    }
    
    pub(crate) fn depuis_type(type_dc: TypeDonneeCalc, id: usize, corpus:&Corpus, liste_ids:Option<Vec<usize>>) -> Result<DonneeCalc, String> {
        match type_dc {
            TypeDonneeCalc::Simple(type_donnee) =>{
                Ok(DonneeCalc::Simple(MetaDonneeCalc::creer(/*VDomaine::Neant,*/ id), Donnee::creer(type_donnee, &corpus.bibliotheque_unite)))
            } 
            TypeDonneeCalc::Liste(_type_donnee_calc) => {
                if let Some(lids) = liste_ids {
                    Ok(DonneeCalc::Liste(MetaDonneeCalc::creer(/*VDomaine::Neant,*/ id), lids))
                }
                else{
                    Err(format!("Generation depuis un type liste sans transmettre les parametres"))
                }
            },
            TypeDonneeCalc::Texte => {
                Ok(DonneeCalc::Texte(MetaDonneeCalc::creer(/*VDomaine::Neant,*/ id), String::new()))
            },
            TypeDonneeCalc::Nombre => {
                Ok(DonneeCalc::Nombre(MetaDonneeCalc::creer(/*VDomaine::Neant, */id), 0.0))
            },
            TypeDonneeCalc::Vide => {
                Ok(DonneeCalc::Vide(MetaDonneeCalc::creer(/*VDomaine::Neant,*/ id)))
            },
        }
    }

    pub fn metadonnees(&self) -> &MetaDonneeCalc{
        match self {
            DonneeCalc::Simple(meta_donnee_calc, _) => meta_donnee_calc,
            DonneeCalc::Liste(meta_donnee_calc,_) => meta_donnee_calc,
            DonneeCalc::Texte(meta_donnee_calc, _) => meta_donnee_calc,
            DonneeCalc::Nombre(meta_donnee_calc, _) => meta_donnee_calc,
            DonneeCalc::Vide(meta_donnee_calc) => meta_donnee_calc,
        }
    }

    pub(crate) fn changer_unite(&mut self,u:Unite, biblio_u:&BibliothequeUnite) {
        match self {
            DonneeCalc::Simple(_, d) => {
                match d {
                    Donnee::Nombre(dnombre) => dnombre.changer_unite(u, biblio_u),
                    Donnee::Courbe(dcourbe) => dcourbe.changer_unite(u, biblio_u),
                    _ => {}
                }
            },
            _ => {},
        }
    }

    pub(crate) fn unite(&self) -> Option<Unite> {
        match self {
            DonneeCalc::Simple(_, d) => {
                match d {
                    Donnee::Nombre(dnombre) => dnombre.unite().clone(),
                    Donnee::Courbe(dcourbe) => dcourbe.unite().clone(),
                    _ => None,
                }
            },
            DonneeCalc::Nombre(_, _) => Some(Unite::creer()),
            _ => None,
        }
    }

    // TODO : por les listes, passer calc pour faire l'intersection des domaines?
    pub fn validité(&self) -> VDomaine {
        match self {
            DonneeCalc::Simple(meta_donnee_calc, donnee) => donnee.validité(),
            DonneeCalc::Liste(meta_donnee_calc, items) => VDomaine::Univers,
            DonneeCalc::Texte(meta_donnee_calc, _) => VDomaine::Univers,
            DonneeCalc::Nombre(meta_donnee_calc, _) => VDomaine::Univers,
            DonneeCalc::Vide(meta_donnee_calc) => VDomaine::Neant,
        }
    }
    
    
}

#[derive(Debug)]
pub struct MetaDonneeCalc {
    //pub validité:VDomaine,
    pub id:usize,
}

impl MetaDonneeCalc {
    pub fn creer(/*validité:VDomaine,*/id:usize) -> Self {
        Self{/*validité,*/ id}

        
    }
    
    /*pub(crate) fn defini(&self) -> bool {
        self.validité.defini()
    }*/
}