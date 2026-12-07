use serde::{Deserialize, Serialize};
//use serde::{Deserialize, Serialize};
use serde_json::Result;

use rfd::FileDialog;
use std::fs::File;
use std::io::Write;

use crate::corpus::corpus::*;
use crate::application::supervisor::metadonnees::MetaDonnees;
use crate::interface::vue_globale::ConfigEVG;

#[derive(Serialize, Deserialize)]
pub struct Sauvegarde {
    pub corpus:Corpus,
    pub config_ecran:ConfigEVG,
    pub metadonnees:MetaDonnees,
}


pub fn sauvegarder(sauvegarde:&Sauvegarde) {
    //println!("C'est la sauvegarde !");
    let j = serde_json::to_string(sauvegarde);
    //println!("{}", j);

    match j {
        Ok(jl) => {
            let fichier = FileDialog::new().set_directory("/").set_file_name(".pmk").save_file();

            if let Some(fp) = fichier {
                let f = File::create(fp.as_path());

                match f {
                    Ok(mut fl) => {let _ = write!(fl,"{}", jl);},
                    _ => {},
                }
            }
        },
        Err(e)=>{
            println!("Erreur lors de la generation : \n{}",e.to_string());
        },
    }
    
}

pub fn ouvrir() /*-> Corpus*/ -> Option<Sauvegarde>{
    let fichier = FileDialog::new().add_filter("Fichier Pharmakon", &["pmk"]).set_directory("/").pick_file();
    
    if let Some(fp) = fichier {
        let c = std::fs::read_to_string(fp.as_path());
        match c {
            Ok(cl) => {
                let err_corpus:Result<Sauvegarde> = serde_json::from_str(&cl);

                match err_corpus {
                    Ok(sauvegarde) => {return Some(sauvegarde);},
                    Err(e) => {println!("{}",e)}
                }
            },
            _ => {},
        }
        
    }

    None
}
