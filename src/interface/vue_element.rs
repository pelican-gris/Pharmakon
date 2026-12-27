use crate::application::supervisor::Manager;
use crate::corpus::corpus::{IdNom, Identifiant, Nomable, ONomable};
use crate::corpus::donnee::dcourbe::Interpolation;
use crate::corpus::donnee::ddonnee::DDonneeBrut;
use crate::corpus::donnee::typedonnee::{self, TypeDonnee};
use crate::corpus::entite::Entite;
use crate::corpus::registre::Registrable;
use crate::corpus::donnee::{self, dcourbe};
use crate::corpus::source::ModeAPI;
use crate::interface::vue_locale::*;
use crate::interface::widget::affichable;
//use crate::message::message::CorpusMessage::EntiteMessage;
//use crate::interface::vue_globale::Affichable;
use crate::message::message::*;
use crate::corpus::modele::*;
use crate::projet::elements_graphiques::*;

use iced::{Length, Color};
use iced::widget::combo_box::State;
use iced::widget::pane_grid;

mod ve_source;
use ve_source::*;

mod ve_carte;
use ve_carte::*;

mod ve_modele;
use ve_modele::*;

mod ve_brique;
use ve_brique::*;

mod ve_lien;
use ve_lien::*;

#[derive(Clone)]
pub struct EtatVueElement {
    pub etat_liste_modele_entites : State<IdNom>,
    pub etat_liste_modele_liens : State<IdNom>,
    pub etat_liste_type_modele : State<TypeModele>,
    pub etat_liste_type_donnee : State<TypeDonnee>,
    pub etat_liste_interpolation : State<Interpolation>,
    pub etat_liste_mode_api : State<ModeAPI>,
    pub attributs_detailles : Vec<Identifiant>,
}

impl EtatVueLocale for EtatVueElement {
    fn creer() -> Self {
        let liste_tm = vec![TypeModele::Entite, TypeModele::Lien];
        EtatVueElement{
            etat_liste_modele_entites:State::new(Vec::new()),
            etat_liste_modele_liens:State::new(Vec::new()),
            etat_liste_type_modele:State::new(liste_tm),
            etat_liste_type_donnee:State::new(Vec::new()),
            etat_liste_mode_api:State::new(Vec::new()),
            etat_liste_interpolation:State::new(dcourbe::interpolations()),
            attributs_detailles:Vec::new()
        }
    }

    fn maj(&mut self, manager:&Manager) {
        let liste_me = manager.corpus.modeles().iter().filter(|(_,v)| v.type_modele() == TypeModele::Entite ).map(|(_,v)| v.nomable()).collect::<Vec<IdNom>>();
        let liste_ml = manager.corpus.modeles().iter().filter(|(_,v)| v.type_modele() == TypeModele::Lien ).map(|(_,v)| v.nomable()).collect::<Vec<IdNom>>();

        /*let mut liste_ml = manager.corpus.modeles().iter().map(|(_,v)| v.nomable()).collect::<Vec<Nomable>>();
        liste_ml.retain(|v| v.type_modele() == TypeModele::Lien);*/
        
        let liste_tm = vec![TypeModele::Entite, TypeModele::Lien];
        self.etat_liste_type_donnee = State::new(typedonnee::types_donnees(/*manager.corpus.compte_maillage*/));
        self.etat_liste_modele_entites = State::new(liste_me);
        self.etat_liste_modele_liens = State::new(liste_ml);
        self.etat_liste_type_modele = State::new(liste_tm);
        self.etat_liste_mode_api = State::new(ModeAPI::modes());
    }

    fn actualiser(&mut self, message:VLMessage) {
        match message {
            VLMessage::VueElementMessage(m) => {
                match m {
                    VueElementMessage::AfficherSourceAttribut (identite_attr) => {
                        if self.attributs_detailles.contains(&identite_attr) {
                            self.attributs_detailles.retain(|u| *u!=identite_attr);
                        }
                        else {
                            self.attributs_detailles.push(identite_attr);
                        }
                    },
                }
            },
            _ => {}
        }
    }
}

pub struct MoteurVueElement {}

impl<'de> MoteurVL<'de, EtatVueElement, EtatDurableVide> for MoteurVueElement {
    fn afficher_tete<'a>(&self, _pane:pane_grid::Pane, _manager:&'a Manager, _etat:&'a EtatVueElement, _etat_durable:&'a EtatDurableVide) -> iced::widget::Container<'a, Message> {
        iced::widget::container(iced::widget::space())
    }

    fn afficher_corps<'a>(&self, pane:pane_grid::Pane, manager:&'a Manager, etat:&'a EtatVueElement, _etat_durable:&'a EtatDurableVide) -> iced::widget::Container<'a, Message> {
         //let mut colonne = iced::widget::Column::new();
        if let Some(id_entite) = manager.corpus.selection().premier() {
            //let element = manager.corpus.element(*id_entite);

            match id_entite {
                Identifiant::Lien(id_a, id_b) => return afficher_lien(pane, *id_a,*id_b,etat,manager),
                Identifiant::Modele(id_m) => return afficher_modele(pane, *id_m,etat,manager),
                Identifiant::Entite(id_e) => return afficher_entite(pane, *id_e,etat,manager),
                Identifiant::Carte(id_c) => return afficher_carte(pane, *id_c, etat, manager),
                Identifiant::Source(id_s) => return afficher_source(pane, *id_s, etat, manager),
                _ => {}
            }
        }
        iced::widget::container("Aucun element selectionné.")
        .align_x(iced::Alignment::Center)
        .align_y(iced::Alignment::Center)
        .width(Length::Fill)
        .height(Length::Fill)
        .style(|_theme| iced::widget::container::background(Color::WHITE))
    //iced::widget::container(colonne).style(|theme| iced::widget::container::background(Color::from_rgb(1.0,1.0,1.0)))
    }

    fn creer() -> Self {
        Self{}
    }
    
    fn vue_type(&self) -> VueType {
        VueType::DetailElement
    }
}


fn ajouter_ligne_clef_fixe_valeur<'a>(colonne:iced::widget::Column<'a,Message>, clef:String, valeur:&String, f:impl Fn(String)->Message +'a) -> iced::widget::Column<'a,Message> {
    colonne.push(iced::widget::row![
        texte(clef.clone(), false),
        champ_libre_droite(&clef, valeur, Some(f), true, None)
        ])
}





// f est la fonction qui permet de former le message de sorte que ça atteingne l'attribut
pub fn ajouter_attribut_dans_colonne<'a, F:Fn(EntiteMessage) -> Message + 'static + Copy> (pane:pane_grid::Pane, 
    colonne_entree: iced::widget::Column<'a,Message>, e:&'a Entite, identifiant_e : Identifiant,
    etat_vue_detaillee:&'a EtatVueElement, manager:&'a Manager, f : F) -> iced::widget::Column<'a,Message>{
    let mut colonne = colonne_entree;

    //println!("affichage des champs de {:#?}", identifiant_e);
    let _modele = manager.corpus.modele(e.modele_id());
    //let id_entite = e.id();

    let mut ligne_idx = 0;
    // on liste les champs
    for i in 0..e.ordre_attributs().len() {
        let id_attribut = &e.ordre_attributs()[i];
        let o_attribut = e.acceder_attribut(LAttributSelection::ParID(*id_attribut));


        if let Some(champ_entite) = o_attribut {
            /*let mut id_prochain:Option<usize> = None;
            if i < e.ordre_attributs().len()-1 {
                id_prochain = Some(e.ordre_attributs()[i+1]);
            }*/

            //let editable = attribut.synthese_editable();
            let editable = champ_entite.synthese_editable();
            let clef = champ_entite.clef();
            let val_texte = champ_entite.texte(&manager.corpus.bibliotheque_unite, &manager.calc, manager.corpus.date_actuelle.contenu().clone());

            let action_clef = Some(move |nouvelle_clef| f(AttributMessage::ChangerClef(nouvelle_clef).en_entite_message( *id_attribut)));
            let action_valeur = if editable {
                    Some(move |texte| f(AttributMessage::ChangerTexte(texte).en_entite_message( *id_attribut)))
                }
                else {None};
            //let source = attribut.source();

            //if attribut.visible(){
                ligne_idx+=1;
                let _rgb:f32 = 0.9 + if (ligne_idx%2) == 0 {0.1} else {0.0};
                let action = {
                    Some(Message::CorpusMessage(CorpusMessage::AjouterSelectionOuDeselectionner(Identifiant::Attribut(Box::new(identifiant_e.clone()), *id_attribut))))
                };
                
                colonne = colonne.push(
                    ligne_selectionnable(action,
                        iced::widget::row![
                            champ_libre_gauche("clef", clef, action_clef, true, None),
                            champ_libre_droite("valeur", &val_texte, action_valeur, champ_entite.valeur().valeur().defini(), None),
                            //texte(val_texte, false),
                            bouton_icone("data/icones/source.png", Message::VLMessage(pane, VLMessage::VueElementMessage(VueElementMessage::AfficherSourceAttribut(Identifiant::Attribut(Box::new(identifiant_e.clone()), *id_attribut)))), String::from("Afficher/Masquer les parametres du champ")),
                            bouton_icone("data/icones/croix.png", f(EntiteMessage::RegistreMessage(RegistreMessage::SupprimerAttribut{id_attribut:*id_attribut})), String::from("Supprimer le champ")),

                        ].align_y(iced::Alignment::Center), 
                        manager.corpus.selection.contient(&Identifiant::Attribut(Box::new(identifiant_e.clone()), *id_attribut)))
                        .width(Length::Fill)
                );

                if etat_vue_detaillee.attributs_detailles.contains(&Identifiant::Attribut(Box::new(identifiant_e.clone()),*id_attribut)) {
                    colonne = colonne.push(iced::widget::row![espace(), affichable::afficher_champ_entite(
                        identifiant_e.clone(),champ_entite, &etat_vue_detaillee.etat_liste_type_donnee, 
                        &etat_vue_detaillee.etat_liste_interpolation, f)]);
                }
            //}
        }
        else {
            panic!("Erreur, on doit pas se trouver dans cette configuration...");
        }
        
    }

    
    colonne = colonne.push(
        bouton_icone_centré("data/icones/plus.png", f(EntiteMessage::RegistreMessage(RegistreMessage::AjouterAttribut(String::new()))), String::from("Ajouter un champ"))
    );

    /*colonne = colonne.push(iced::widget::text_input("Commentaire", &e.commentaire())
        .on_input(move |texte| mess_ce(id_entite, EntiteMessage::ChangerCommentaire{ texte})));*/

    colonne
}

