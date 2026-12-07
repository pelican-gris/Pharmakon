#[derive(PartialEq, Eq, Hash, Clone)]
pub struct Signe {
    pub symbole:char,
}

impl Signe {
    pub fn creer(symbole:char) -> Self {
        Self{symbole}
    }
}