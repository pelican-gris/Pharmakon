use crate::application::supervisor::Manager;
use crate::corpus::corpus::{IdNom, Identifiant, Nomable, ONomable};
use crate::corpus::donnee::dcourbe::Interpolation;
use crate::corpus::donnee::ddonnee::DDonneeBrut;
use crate::corpus::donnee::typedonnee::{self, TypeDonnee};
use crate::corpus::entite::Entite;
use crate::corpus::registre::Registrable;
use crate::corpus::donnee::{self, dcourbe};
use crate::corpus::source::ParametreEntree;
use crate::interface::vue_element::EtatVueElement;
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

pub(super) fn afficher_source<'a>(_pane:pane_grid::Pane, id_s:usize,etat_vue_detaillee:&'a EtatVueElement, manager:&'a Manager) -> iced::widget::Container<'a, Message> {
    let mut colonne:iced::widget::Column<'a,Message> = iced::widget::Column::new().spacing(5.0).padding(5.0);

    let oc = manager.corpus.sources().get(&id_s);
    if let Some(source) = oc {
        let mut omodele_entree = None;
        let mut omodele_sortie = None;
        let mut omodele_lien_entree_sortie = None;
        if let Some(id_m) = source.modele_entree() {
            omodele_entree = manager.corpus.modele(id_m);
        }
        if let Some(id_m) = source.modele_sortie() {
            omodele_sortie = manager.corpus.modele(id_m);
        }
        if let Some(id_m) = source.modele_lien_entree_sortie() {
            omodele_lien_entree_sortie = manager.corpus.modele(id_m);
        }

        let nom_mod_entree = match omodele_entree {
            Some(m) => Some(&m.nomable()),
            None => None,
        };

        let nom_mod_sortie = match omodele_sortie {
            Some(m) => Some(&m.nomable()),
            None => None,
        };

        let nom_mod_lien_entree_sortie = match omodele_lien_entree_sortie {
            Some(m) => Some(&m.nomable()),
            None => None,
        };

        colonne = colonne.push(champ_libre_seul("nom", source.nom(), Some(|s| {SourceMessage::Renommer(s).en_message(source.id())}),true));
    

        colonne = colonne.push(titre(Some("data/icones/API.png"), "API"));

        colonne = colonne.push(titre(None, "Parametres d'entrées texte"));

        for id_e in source.parametres_entrees().ordre_attributs() {
            if let Some(ParametreEntree::Texte { id, clef, texte }) = source.parametres_entrees().acceder_attribut(LAttributSelection::ParID(*id_e)) {
                let action_clef = Some(move |n| SourceMessage::MessageParametreEntree(RegistreMessage::AttributMessage(*id_e, AttributMessage::ChangerClef(n))).en_message(id_s));
                let action_valeur = Some(move |n| SourceMessage::MessageParametreEntree(RegistreMessage::AttributMessage(*id_e, AttributMessage::ChangerTexte(n))).en_message(id_s));

                colonne = colonne.push(iced::widget::row![
                    champ_libre_gauche("clef", clef, action_clef, true, None),
                    champ_libre_droite("valeur", texte, action_valeur, true, None),
                    bouton_icone("data/icones/croix.png", SourceMessage::MessageParametreEntree(RegistreMessage::SupprimerAttribut { id_attribut: *id_e }).en_message(source.id()), String::from("Supprimer le champ")),

                ].align_y(iced::Alignment::Center));
            }
        }

        colonne = colonne.push(bouton_icone_centré("data/icones/plus.png",SourceMessage::MessageParametreEntree(RegistreMessage::AjouterAttribut(String::from("TPE"))).en_message(source.id()), String::from("Ajouter une entrée (texte libre)")));

        colonne = colonne.push(titre(None, "Parametres d'entrées brique"));
        colonne = colonne.push(case_a_cocher(source.utiliser_modele_entree(), "Utiliser un modèle en entrée",
        move |b| {SourceMessage::UtiliserModeleEntree(b).en_message(id_s)}));

        if source.utiliser_modele_entree() {
            colonne = colonne.push(liste_deroulante(&etat_vue_detaillee.etat_liste_modele_entites,"Modele...", nom_mod_entree, 
                move |nouveau_modele| SourceMessage::ChangerModeleEntree(nouveau_modele.id).en_message(id_s)));


            for id_e in source.parametres_entrees().ordre_attributs() {
                if let Some(ParametreEntree::RefChamp { id, clef, ref_champ }) = source.parametres_entrees().acceder_attribut(LAttributSelection::ParID(*id_e)) {
                    let action_clef = Some(move |n| SourceMessage::MessageParametreEntree(RegistreMessage::AttributMessage(*id_e, AttributMessage::ChangerClef(n))).en_message(id_s));
                    let action_valeur = Some(move |n| SourceMessage::MessageParametreEntree(RegistreMessage::AttributMessage(*id_e, AttributMessage::ChangerTexte(n))).en_message(id_s));

                    colonne = colonne.push(iced::widget::row![
                        champ_libre_gauche("clef", clef, action_clef, true, None),
                        champ_libre_droite("valeur", ref_champ, action_valeur, true, None),
                        bouton_icone("data/icones/croix.png", SourceMessage::MessageParametreEntree(RegistreMessage::SupprimerAttribut { id_attribut: *id_e }).en_message(source.id()), String::from("Supprimer le champ")),

                    ].align_y(iced::Alignment::Center));
                }
            }

            colonne = colonne.push(bouton_icone_centré("data/icones/plus.png",
            SourceMessage::MessageParametreEntree(RegistreMessage::AjouterAttribut(String::from("RefChamp"))).en_message(source.id()), String::from("Ajouter une entrée (champ d'une brique)")));

            colonne = colonne.push(case_a_cocher(source.relier_entree_sortie(), "Relier l'entrée et la sortie",
            move |b| {SourceMessage::RelierEntreeSortie(b).en_message(id_s)}));

            if source.relier_entree_sortie() {
                colonne = colonne.push(liste_deroulante(&etat_vue_detaillee.etat_liste_modele_liens,"Modele...", nom_mod_lien_entree_sortie, 
                move |nouveau_modele| SourceMessage::ChangerModeleLienEntreeSortie(nouveau_modele.id).en_message(id_s)));

            }
        }
        colonne = colonne.push(titre(None, "URL"));
        let mode_api = source.modeAPI();
        colonne = colonne.push(liste_deroulante(&etat_vue_detaillee.etat_liste_mode_api,"GET/POST", Some(mode_api), 
                move |nouveau_mode| SourceMessage::ChangerModeAPI(nouveau_mode).en_message(id_s)));


        colonne = colonne.push(champ_libre_seul("adresse API", source.adresse(), Some(|s| {SourceMessage::ChangerAdresseAPI(s).en_message(source.id())}), true));
        colonne = colonne.push(champ_libre_seul("corps requete", source.corps_requete(), Some(|s| {SourceMessage::ChangerCorpsRequete(s).en_message(source.id())}), true));

        
        colonne = colonne.push(titre(None, "Header"));

        for id_e in source.parametres_header().ordre_attributs() {
            if let Some(e) = source.parametres_header().acceder_attribut(LAttributSelection::ParID(*id_e)) {
                let clef = e.clef();
                let action_clef = Some(|n| SourceMessage::MessageParametreHeader(RegistreMessage::AttributMessage(*id_e, AttributMessage::ChangerClef(n))).en_message(source.id()));
                let val_texte = e.texte();
                let action_valeur = Some(|n| SourceMessage::MessageParametreHeader(RegistreMessage::AttributMessage(*id_e, AttributMessage::ChangerTexte(n))).en_message(source.id()));

                colonne = colonne.push(iced::widget::row![
                    champ_libre_gauche("clef", clef, action_clef, true, None),
                    champ_libre_droite("valeur", val_texte, action_valeur, true, None),
                    bouton_icone("data/icones/croix.png", SourceMessage::MessageParametreHeader(RegistreMessage::SupprimerAttribut { id_attribut: *id_e }).en_message(source.id()), String::from("Supprimer le champ")),

                ].align_y(iced::Alignment::Center));
            }
        }

        colonne = colonne.push(bouton_icone_centré("data/icones/plus.png",SourceMessage::MessageParametreHeader(RegistreMessage::AjouterAttribut(String::new())).en_message(source.id()), String::from("Ajouter une ligne de header")));

        colonne = colonne.push(titre(None, "Liste à parcourir"));
        colonne = colonne.push(champ_libre_seul("Chemin boucle : xx.yyy.[...]", source.chemin_boucle(), Some(|s| {SourceMessage::ChangerCheminBoucle(s).en_message(source.id())}), true));

        colonne = colonne.push(titre(Some("data/icones/modele.png"), "Sorties"));

        colonne = colonne.push(titre(None, "Modèle"));

        
        colonne = colonne.push(liste_deroulante(&etat_vue_detaillee.etat_liste_modele_entites,"Modele...", nom_mod_sortie, 
                move |nouveau_modele| SourceMessage::ChangerModeleSortie(nouveau_modele.id).en_message(id_s)));

        colonne = colonne.push(titre(None, "Champs"));

        for id_e in source.parametres_sorties().ordre_attributs() {
            if let Some(e) = source.parametres_sorties().acceder_attribut(LAttributSelection::ParID(*id_e)) {
                let clef = e.clef();
                let action_clef = Some(|n| SourceMessage::MessageParametreSortie(RegistreMessage::AttributMessage(*id_e, AttributMessage::ChangerClef(n))).en_message(source.id()));
                let val_texte = e.texte();
                let action_valeur = Some(|n| SourceMessage::MessageParametreSortie(RegistreMessage::AttributMessage(*id_e, AttributMessage::ChangerTexte(n))).en_message(source.id()));

                colonne = colonne.push(iced::widget::row![
                    champ_libre_gauche("clef", clef, action_clef, true, None),
                    champ_libre_droite("valeur", val_texte, action_valeur, true, None),
                    bouton_icone("data/icones/croix.png", SourceMessage::MessageParametreSortie(RegistreMessage::SupprimerAttribut { id_attribut: *id_e }).en_message(source.id()), String::from("Supprimer le champ")),

                ].align_y(iced::Alignment::Center));
            }
        }
        colonne = colonne.push(bouton_icone_centré("data/icones/plus.png",SourceMessage::MessageParametreSortie(RegistreMessage::AjouterAttribut(String::new())).en_message(source.id()), String::from("Ajouter une sortie")));

        colonne = colonne.push(gros_bouton("Charger",  SourceMessage::AppelerAPI.en_message(source.id()), String::from("charger la source")));
        
        colonne = colonne.push(champ_libre_seul("derniere_sortie", source.derniere_sortie(), Some(|_| Message::SansAction), true));

    }
    iced::widget::container(iced::widget::scrollable(colonne))
    .style(|_theme| iced::widget::container::background(Color::WHITE))
    .width(Length::Fill)
    .height(Length::Fill)
}
