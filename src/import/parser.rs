
use std::collections::HashMap;

use crate::corpus::donnee::donneebrut::DonneeBrut;

pub fn parse_rss() {
    let _fichier = "<rss version = \"2.0\"></rss>";
}

enum HTMLToken {
    HTMLBalise(HTMLBalise),
    Texte(String),
}

struct HTMLBalise {
    nom:String,
    attributs:HashMap<String,DonneeBrut>,
    tokens : Vec<HTMLToken>,
}