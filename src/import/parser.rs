use crate::corpus::donnee::{Donnee};

use std::collections::HashMap;

pub fn parse_rss() {
    let _fichier = "<rss version = \"2.0\"></rss>";
}

enum HTMLToken {
    HTMLBalise(HTMLBalise),
    Texte(String),
}

struct HTMLBalise {
    nom:String,
    attributs:HashMap<String,Donnee>,
    tokens : Vec<HTMLToken>,
}