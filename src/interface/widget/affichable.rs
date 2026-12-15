use iced::widget::{Container, combo_box::State};
use iced::widget;


use crate::corpus::corpus::Identifiant;
use crate::corpus::donnee::dcourbe::Interpolation;
use crate::corpus::donnee::ddonnee::{DDonnee, DEditable};
use crate::corpus::registre::Registrable;
use crate::message::message::*;
use crate::projet::elements_graphiques::*;
use crate::{corpus::{champ_entite::ChampEntite, donnee::{Donnee, TypeDonnee}}, message::message::Message};

/*pub trait Affichable {
    fn afficher(&self) -> Container<'_, Message>;
}*/

pub fn afficher_champ_entite<'a, F:Fn(EntiteMessage) -> Message + 'static + Copy>(
    _identite_e:Identifiant, ce:&ChampEntite, etat_liste_donnees : &'a State<TypeDonnee>, 
    etat_liste_interpolation : &'a State<Interpolation>, f:F) -> Container<'a, Message> {
    let mut colonne:iced::widget::Column<'a,Message> = iced::widget::Column::new().spacing(5.0).padding(5.0);

    let id_attr = ce.id();
    colonne = colonne.push(ligne_selectionnable(None, iced::widget::row![
                texte("type", false),
                liste_deroulante(etat_liste_donnees,"type...", Some(&ce.valeur().type_donnee()), 
                    move |td| f( AttributMessage::ChangerType(td).en_entite_message(id_attr)))
                ], false));

    if let Donnee::Date(n) = ce.valeur() {
        colonne = colonne.push(ligne_selectionnable(None, iced::widget::row![
                texte("date", false),
                champ_libre_droite("date...", n.texte(), Some(move |nouvelle_val| {f(AttributMessage::ChangerTexte(nouvelle_val).en_entite_message(id_attr))}), n.valide(), None)
                ], false));
    }
    if let Donnee::Nombre(n) = ce.valeur() {
        colonne = colonne.push(ligne_selectionnable(None, iced::widget::row![
                texte("unite", false),
                champ_libre_droite("unite...", n.texte_unite(), Some(move |nouvelle_unite| f(AttributMessage::ChangerUnite(nouvelle_unite).en_entite_message(id_attr))), n.valide(), None)
                ], false));
        colonne = colonne.push(ligne_selectionnable(None, iced::widget::row![
                texte("valeur", false),
                champ_libre_droite("valeur...", n.texte_valeur(), Some(move |nouvelle_val| {f(AttributMessage::ChangerTexte(nouvelle_val).en_entite_message(id_attr))}), n.valide(), None)

                ], false));
    }
    if let Donnee::Courbe(dc) = ce.valeur() {
        colonne = colonne.push(ligne_selectionnable(None, iced::widget::row![
                texte("unite", false),
                champ_libre_droite("unite...", dc.texte_unite(), Some(move |nouvelle_unite| f(AttributMessage::ChangerUnite(nouvelle_unite).en_entite_message(id_attr))), dc.texte_unite_valide(), None)
                ], false));

        for (ts,enr) in dc.enregistrement() {
            let timestamp = *ts;
            colonne = colonne.push(ligne_selectionnable(None, iced::widget::row![
                champ_libre_droite(
                    "date", 
                    enr.texte_date(), 
                    Some(move |n_date| f(AttributMessage::ChangerDateEnregistrement(timestamp,n_date).en_entite_message(id_attr))),
                    enr.texte_date_valide(),
                    None),
                champ_libre_centre(
                    "valeur", 
                    enr.texte_valeur(), 
                    Some(move |n_val| f(AttributMessage::ChangerValeurEnregistrement(timestamp,n_val).en_entite_message(id_attr))),
                    enr.texte_valeur_valide(),
                    None),
                liste_deroulante(etat_liste_interpolation,"interpolation...", Some(&enr.interpolation), 
                    move |ti| f(AttributMessage::ChangerInterpolationEnregistrement(timestamp, ti).en_entite_message(id_attr))),
            ], false));
        }

        colonne = colonne.push(
        bouton_icone_centré("data/icones/plus.png", f(AttributMessage::AjouterEnregistrement.en_entite_message(id_attr)), String::from("Ajouter un nouveau point de controle"))
    );
    }
    widget::container(colonne)
}
