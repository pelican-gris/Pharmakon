use serde::{Deserialize, Serialize};

#[derive(Clone,Deserialize, Serialize, Eq, PartialEq, Debug)]
pub enum TypeDonnee {
    Texte,
    Nombre,
    //Vide,
    Date,
    //Image,
    Courbe,
    //Probabilité(GenerateurTypeDonnee),
    //NA,
}

#[derive(Debug, Clone,Deserialize, Serialize, Eq, PartialEq)]
pub enum GenerateurTypeDonnee {
    SansGenerateur,
    LoiUniforme(usize),
}

pub fn types_donnees(/*_compte_maillage:usize*/) -> Vec<TypeDonnee> {
    vec![
        TypeDonnee::Texte, 
        TypeDonnee::Nombre, 
        TypeDonnee::Date, 
        TypeDonnee:: Courbe/*, 
        TypeDonnee::Probabilité(GenerateurTypeDonnee::LoiUniforme(compte_maillage)),
        TypeDonnee::Probabilité(GenerateurTypeDonnee::SansGenerateur)*/]
}

impl std::fmt::Display for TypeDonnee {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            TypeDonnee::Texte => f.write_str("texte"),
            TypeDonnee::Nombre => f.write_str("nombre"),
            //TypeDonnee::Vide => f.write_str("vide"),
            TypeDonnee::Date => f.write_str("date"),
            //TypeDonnee::Image => f.write_str("image"),
            //TypeDonnee::Formule => f.write_str("formule"),
            //TypeDonnee::NA => f.write_str("NA"),
            TypeDonnee::Courbe => f.write_str("courbe"),
            /*TypeDonnee::Probabilité(g) => {
                match g {
                    GenerateurTypeDonnee::SansGenerateur => f.write_str("loi uniforme"),
                    GenerateurTypeDonnee::LoiUniforme(_) => f.write_str("probabilité"),
                }
            }*/
            
        }
    }
}

impl TypeDonnee {
    pub fn a_unite_texte(&self) -> bool {
        match self {
            TypeDonnee::Texte => false,
            TypeDonnee::Nombre => true,
            TypeDonnee::Date => false,
            TypeDonnee::Courbe => true,
        }
    }

    pub fn a_valeur_texte(&self) -> bool {
        match self {
            TypeDonnee::Texte => true,
            TypeDonnee::Nombre => true,
            TypeDonnee::Date => true,
            TypeDonnee::Courbe => false,
        }
    }
    
    pub(crate) fn synthese_editable(&self) -> bool {
        match self {
            TypeDonnee::Texte => true,
            TypeDonnee::Nombre => false,
            TypeDonnee::Date => false,
            TypeDonnee::Courbe => false,
        }
    }
}