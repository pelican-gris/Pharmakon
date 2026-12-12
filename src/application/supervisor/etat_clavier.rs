/// represente l'etat du clavier
pub struct EtatClavier {
    pub ctrl_presse:bool,
    pub alt_presse:bool,
    pub shift_presse:bool,
}
impl EtatClavier {
    /// creer un état vide
    pub fn creer() -> EtatClavier {
        Self{ctrl_presse:false, alt_presse:false, shift_presse:false}
    }
}