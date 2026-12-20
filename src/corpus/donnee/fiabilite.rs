use serde::{Deserialize, Serialize};

#[derive(Debug, Clone,Serialize, Deserialize)]
pub enum NiveauFiabilite {
    A,
    B,
    C,
    D,
    E,
    F,
}

#[derive(Debug, Clone,Serialize, Deserialize)]
pub struct Fiabilite {
    fiablite_source:NiveauFiabilite,
    fiabilite_inofrmation:NiveauFiabilite,
}