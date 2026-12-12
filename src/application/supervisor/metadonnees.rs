use serde::{Deserialize, Serialize};

/// les MetaDonnees di fichier. Contient le numero de version.
#[derive(Serialize, Deserialize, Clone)]
pub struct MetaDonnees {
    version:[usize;3]
}

impl MetaDonnees {
    /// creer les metadonnees par défaut
    pub fn creer() -> Self {
        Self { version: [0,0,3] }
    }
}