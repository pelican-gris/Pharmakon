use serde::{Deserialize, Serialize};


#[derive(Clone, Serialize, Deserialize, Debug)]
pub struct Formule {
    formule : String,
}

impl Formule {
    pub fn formule(&self) -> &String {
        &self.formule
    }
    
    pub(crate) fn changer_formule(&mut self, nouvelle_formule: String) {
        self.formule = nouvelle_formule;
    }
    
    pub(crate) fn creer() -> Formule {
        Self{formule:String::new()}
    }

}
