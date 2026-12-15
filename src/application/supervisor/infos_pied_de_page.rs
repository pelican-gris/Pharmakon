pub struct InfosPiedDePage {
    pub texte:Option<String>,
    pub calcul_en_cours: bool,
}
impl InfosPiedDePage {
    pub(crate) fn creer() -> InfosPiedDePage {
        InfosPiedDePage { texte: None, calcul_en_cours: false }
    }
}