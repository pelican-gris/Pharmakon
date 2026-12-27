use crate::application::supervisor::Manager;
use crate::corpus::corpus::{IdNom, Identifiant, Nomable, ONomable};
use crate::corpus::donnee::dcourbe::Interpolation;
use crate::corpus::donnee::ddonnee::DDonneeBrut;
use crate::corpus::donnee::typedonnee::{self, TypeDonnee};
use crate::corpus::entite::Entite;
use crate::corpus::registre::Registrable;
use crate::corpus::donnee::{self, dcourbe};
use crate::interface::vue_element::{EtatVueElement, ajouter_ligne_clef_fixe_valeur};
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

pub(super) fn afficher_modele<'a>(_pane:pane_grid::Pane, id_modele:usize,etat_vue_detaillee:&'a EtatVueElement, manager:&'a Manager) -> iced::widget::Container<'a, Message> {
    let om = manager.corpus.modele(id_modele);
    let mut colonne:iced::widget::Column<'a,Message> = iced::widget::Column::new().spacing(5.0).padding(5.0);


    if let Some(m) = om {
        colonne = colonne.push(titre(Some("data/icones/modele.png"), "Modeles"));

        colonne = colonne.push(
            liste_deroulante(&etat_vue_detaillee.etat_liste_type_modele,"Type...", Some(&m.type_modele()), 
            move |type_modele| Message::CorpusMessage(CorpusMessage::ModeleMessage(id_modele, ModeleMessage::ChangerType(type_modele)))));

        colonne = colonne.push(iced::widget::space().height(20.0));
        colonne = ajouter_ligne_clef_fixe_valeur(colonne, "nom".to_string(), m.nom(), move |nouveau_nom| ModeleMessage::ChangerNom{nouveau_nom}.en_message(id_modele));
        colonne = ajouter_ligne_clef_fixe_valeur(colonne, "champ principal".to_string(), &m.nom_champ_principal().unwrap_or(String::new()), move |nom_clef| ModeleMessage::ChangerChampPrincipal{nom_clef}.en_message(id_modele));
        colonne = ajouter_ligne_clef_fixe_valeur(colonne, "champ secondaire".to_string(), &m.nom_champ_secondaire().unwrap_or(String::new()), move |nom_clef| ModeleMessage::ChangerChampSecondaire{nom_clef}.en_message(id_modele));
        colonne = ajouter_ligne_clef_fixe_valeur(colonne, "debut".to_string(), &m.nom_debut().unwrap_or(String::new()), move |nom_clef| ModeleMessage::ChangerChampDebut{nom_clef}.en_message(id_modele));
        colonne = ajouter_ligne_clef_fixe_valeur(colonne, "fin".to_string(), &m.nom_fin().unwrap_or(String::new()), move |nom_clef| ModeleMessage::ChangerChampFin{nom_clef}.en_message(id_modele));
        colonne = colonne.push(iced::widget::space().height(20.0));

        colonne = colonne.push(iced::widget::row![
                            iced::widget::text("rouge").width(150.0),
                            iced::widget::slider(0.0..=255.0, 255.0*m.rouge(), move |f| {ModeleMessage::ChangerCouleur { canal: 0, valeur: f/255.0 }.en_message(id_modele)})
                            ]);


        colonne = colonne.push(iced::widget::row![
                            iced::widget::text("vert").width(150.0),
                            iced::widget::slider(0.0..=255.0, 255.0*m.vert(), move |f| ModeleMessage::ChangerCouleur { canal: 1, valeur: f/255.0 }.en_message(id_modele))
                            ]);

        colonne = colonne.push(iced::widget::row![
                            iced::widget::text("bleu").width(150.0),
                            iced::widget::slider(0.0..=255.0, 255.0*m.bleu(), move |f| ModeleMessage::ChangerCouleur { canal: 2, valeur: f/255.0 }.en_message(id_modele))
                            ]);

        let eltd = &etat_vue_detaillee.etat_liste_type_donnee;
        colonne = colonne.push(titre(Some("data/icones/attribut.png"), "Attributs"));
        for id_atr in m.champs().ordre_attributs() {
            
            let idat = *id_atr;
            let o_atr = m.champs().acceder_attribut(LAttributSelection::ParID(*id_atr));

            if let Some(atr) = o_atr {
                colonne = colonne.push(ligne_selectionnable(None, iced::widget::row![
                    champ_libre_gauche("nom", &atr.clef, Some(move |c| AttributMessage::ChangerClef(c).en_message_depuis_modele(idat, id_modele)), true, None),
                    liste_deroulante(eltd, "type", Some(&atr.type_valeur), move |t| AttributMessage::ChangerType(t).en_message_depuis_modele(idat, id_modele)),
                    bouton_icone("data/icones/croix.png",Message::Todo, String::from("Supprimer le champ")),
                ], false));
            }
        }

        colonne = colonne.push(bouton_icone_centré("data/icones/plus.png", RegistreMessage::AjouterAttribut(String::new()).en_message_depuis_modele(id_modele), String::from("Ajouter un champ")));

        // les formules
        colonne = colonne.push(titre(Some("data/icones/formule.png"), "Formules"));

        let mut id_formule = 0;
        for f in m.formules() {
            let action = Some(move |nouvelle_formule| ModeleMessage::ChangerFormule(id_formule, nouvelle_formule).en_message(id_modele));
            colonne = colonne.push(ligne_selectionnable(None, iced::widget::row![
                champ_libre_seul("formule", f.formule(), action, true),
                bouton_icone("data/icones/croix.png",ModeleMessage::SupprimerFormule(id_formule).en_message(id_modele), String::from("Suppriemr la formule"))
            ], false));

            id_formule+=1;
        }

        colonne = colonne.push(bouton_icone_centré("data/icones/plus.png",ModeleMessage::AjouterFormule.en_message(id_modele), String::from("Ajouter une formule")));

    }
    iced::widget::container(iced::widget::scrollable(colonne))
    .style(|_theme| iced::widget::container::background(Color::WHITE))
    .width(Length::Fill)
    .height(Length::Fill)
}
