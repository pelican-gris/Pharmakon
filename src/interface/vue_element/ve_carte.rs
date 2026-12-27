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

pub(super) fn afficher_carte<'a>(_pane:pane_grid::Pane, id_c:usize,_etat_vue_detaillee:&'a EtatVueElement, manager:&'a Manager) -> iced::widget::Container<'a, Message> {
    let mut colonne:iced::widget::Column<'a,Message> = iced::widget::Column::new().spacing(5.0).padding(5.0);

    let oc = manager.corpus.cartes().get(&id_c);
    if let Some(carte) = oc {
        colonne = ajouter_ligne_clef_fixe_valeur(colonne, "nom".to_string(), carte.nom(), |s| {CarteMessage::Renommer(s).en_message(carte.id())});
    }

    iced::widget::container(iced::widget::scrollable(colonne))
    .style(|_theme| iced::widget::container::background(Color::WHITE))
    .width(Length::Fill)
    .height(Length::Fill)
}
