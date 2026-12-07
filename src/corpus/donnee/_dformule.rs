use serde::{Deserialize, Serialize};

#[derive(Debug, Clone,Serialize, Deserialize)]
pub struct DFormule {
    pub formule:String,
}
impl DFormule {
    pub(crate) fn changer_formule(&mut self, n_formule: &String)  {
        self.formule = n_formule.clone();
    }
    
    pub(crate) fn texte(&self) -> &String {
        &self.formule
    }
    
    pub(crate) fn depuis_texte(formule : String) -> Self {
        Self{formule}
    }
    
    pub(crate) fn valide(&self) -> bool {
        true
    }
}