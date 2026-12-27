use crate::application::supervisor::Manager;
use crate::corpus::corpus::{IdNom, Identifiant, Nomable, ONomable};
use crate::corpus::donnee::dcourbe::Interpolation;
use crate::corpus::donnee::ddonnee::DDonneeBrut;
use crate::corpus::donnee::typedonnee::{self, TypeDonnee};
use crate::corpus::entite::Entite;
use crate::corpus::registre::Registrable;
use crate::corpus::donnee::{self, dcourbe};
use crate::interface::vue_element::{EtatVueElement, ajouter_attribut_dans_colonne};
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


pub(super) fn afficher_entite<'a>(pane:pane_grid::Pane, id_brique:usize,etat_vue_detaillee:&'a EtatVueElement, manager:&'a Manager) -> iced::widget::Container<'a, Message> {
    let mut colonne = iced::widget::Column::new().spacing(5.0).padding(5.0);

    let oe = manager.corpus.entite(id_brique);

    if let Some(e) = oe {
        let omodele = manager.corpus.modele(e.modele_id());
        let nom_mod = match omodele {
                Some(m) => Some(&m.nomable()),
                None => None,
            };

        // ajout modele
        /*colonne = colonne.push(iced::widget::row![iced::widget::image("data/icones/modele.png").height(25.0),
        iced::widget::text("Modeles").font(iced::Font { weight: iced::font::Weight::Bold, ..Default::default() })]);*/
        colonne = colonne.push(titre(Some("data/icones/modele.png"), "Modeles"));

             // le selectionneur de modele
        colonne = colonne.push(liste_deroulante(&etat_vue_detaillee.etat_liste_modele_entites,"Modele...", nom_mod, 
                move |nouveau_modele| EntiteMessage::ChangerModele{id_modele:nouveau_modele.id}.en_message_depuis_brique(id_brique)));

        // les attributs
        colonne = colonne.push(iced::widget::space().height(10.0));
        
        /*colonne = colonne.push(iced::widget::row![iced::widget::image("data/icones/attribut.png").height(25.0),
        iced::widget::text("Attributs").font(iced::Font { weight: iced::font::Weight::Bold, ..Default::default() })]); */
        colonne = colonne.push(titre(Some("data/icones/attribut.png"), "Attributs"));
        //colonne = colonne.push(iced::widget::text("Attributs").font(iced::Font { weight: iced::font::Weight::Bold, ..Default::default() }));
        colonne = ajouter_attribut_dans_colonne(pane, colonne, e, Identifiant::Entite(id_brique), etat_vue_detaillee, manager, move | me| me.en_message_depuis_brique(id_brique));
    
        // les formules
        colonne = colonne.push(iced::widget::space().height(10.0));
        colonne = colonne.push(titre(Some("data/icones/formule.png"), "Formules"));

    
        let mut id_formule = 0;
        for f in e.formules() {
            let action = Some(move |nouvelle_formule| EntiteMessage::ChangerFormule(id_formule, nouvelle_formule).en_message_depuis_brique(id_brique));
            colonne = colonne.push(ligne_selectionnable(None, iced::widget::row![
                champ_libre_seul("formule", f.formule(), action, true),
                bouton_icone("data/icones/croix.png",EntiteMessage::SupprimerFormule(id_formule).en_message_depuis_brique(id_brique), String::from("Supprimer la formule"))
            ], false));

            id_formule+=1;
        }
        colonne = colonne.push(bouton_icone_centré("data/icones/plus.png",EntiteMessage::AjouterFormule.en_message_depuis_brique(id_brique), String::from("Ajouter une formule")));

        colonne = colonne.push(titre(Some("data/icones/formule.png"), "Formules héritées"));

    
        if let Some(m) = manager.corpus.modele(e.modele_id()){
            let mut id_formule = 0;
            for f in m.formules() {
                //let action = Some(move |nouvelle_formule| EntiteMessage::ChangerFormule(id_formule, nouvelle_formule).en_message_depuis_brique(id_brique));
                colonne = colonne.push(ligne_selectionnable(None, iced::widget::row![
                    champ_libre_seul("formule", f.formule(), None as Option<Box<dyn Fn(String) -> Message + 'a>>, true)
                ], false));

                id_formule+=1;
            }
        }
    }
    iced::widget::container(iced::widget::scrollable(colonne))
    .style(|_theme| iced::widget::container::background(Color::WHITE))
    .width(Length::Fill)
    .height(Length::Fill)
}
