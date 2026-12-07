use serde::{Deserialize, Serialize};

#[derive(Serialize, Deserialize, Clone)]
pub struct MetaDonnees {
    version:[usize;3]
}

impl MetaDonnees {
    pub fn creer() -> Self {
        Self { version: [0,0,3] }
    }
}