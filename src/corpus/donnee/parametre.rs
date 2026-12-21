use serde::{Deserialize, Serialize};

/*pub trait DepuisTexte:Clone {
    fn depuis_texte(s:&String) -> Option<Box<Self>>;
}*/

#[derive(Debug, Clone,Serialize, Deserialize, Default)]
pub struct Parametre<A> {
    texte:String,
    contenu:Option<A>,
}

impl<A> Parametre<A> {
    pub fn creer(texte:String, a:A) -> Self {
        Self{texte, contenu:Some(a)}
    }

    pub fn creer_option(texte:String, contenu:Option<A>) -> Self {
        Self{texte, contenu}
    }
    
    pub fn vide() -> Self {
        Self{texte:String::new(), contenu:None}
    }

    pub fn contenu(&self) -> &Option<A> {
        &self.contenu
    }

    pub(crate) fn contenu_mut(&mut self) -> &mut Option<A> {
        &mut self.contenu
    }

    pub fn texte(&self) -> &String {
        &self.texte
    }

    pub fn defini(&self) -> bool {
        self.contenu.is_some()
    }
    

}