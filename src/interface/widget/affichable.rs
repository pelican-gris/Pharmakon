use iced::widget::{Container, combo_box::State};
use iced::widget;


use crate::corpus::corpus::Identifiant;
use crate::corpus::donnee::dcourbe::Interpolation;
use crate::corpus::donnee::ddonnee::{DDonneeBrut, DEditable};
use crate::corpus::donnee::donneebrut::DonneeBrut;
use crate::corpus::donnee::typedonnee::TypeDonnee;
use crate::corpus::registre::Registrable;
use crate::message::message::*;
use crate::projet::elements_graphiques::*;
use crate::message::message::Message;
use crate::corpus::champ_entite::ChampEntite;

/*pub trait Affichable {
    fn afficher(&self) -> Container<'_, Message>;
}*/

// TODO : clairement a gerer autrement, c'est affreux là !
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

    if ce.valeur().type_donnee().a_unite_texte() {
        colonne = colonne.push(ligne_selectionnable(None, iced::widget::row![
            texte("unite", false),
            champ_libre_droite("unite...", ce.valeur().unite().texte(), Some(move |nouvelle_unite| f(AttributMessage::ChangerUnite(nouvelle_unite).en_entite_message(id_attr))), ce.valeur().unite().defini(), None)
            ], false));
    }
    if ce.valeur().type_donnee().a_valeur_texte() {
        if ce.synthese_editable() {
            colonne = colonne.push(ligne_selectionnable(None, iced::widget::row![
            texte("valeur", false),
            texte(ce.valeur().valeur().texte().clone(), false)
            ], false));
        }
        else{
            colonne = colonne.push(ligne_selectionnable(None, iced::widget::row![
            texte("valeur", false),
            champ_libre_droite("valeur...", ce.valeur().valeur().texte(), Some(move |nouvelle_val| {f(AttributMessage::ChangerTexte(nouvelle_val).en_entite_message(id_attr))}), ce.valeur().valeur().defini(), None)
            ], false));
        }
        
    }

    if let Some(DonneeBrut::Courbe(dc)) = ce.valeur().contenu(){
        //for (ts,ids) in dc.ordre() {

            for (id,_) in dc.enregistrement() {
                if let Some(enr) = dc.enregistrement().get(id) {
                    let id_e = *id;
                    colonne = colonne.push(ligne_selectionnable(None, iced::widget::row![
                        champ_libre_droite(
                            "date", 
                            enr.texte_date(), 
                            Some(move |n_date| f(AttributMessage::ChangerDateEnregistrement(id_e,n_date).en_entite_message(id_attr))),
                            enr.date.defini(),
                            Some(id_e.to_string()+"D")),
                        champ_libre_centre(
                            "valeur", 
                            enr.texte_valeur(), 
                            Some(move |n_val| f(AttributMessage::ChangerValeurEnregistrement(id_e,n_val).en_entite_message(id_attr))),
                            enr.valeur.defini(),
                            Some(id_e.to_string()+"V")),
                        liste_deroulante(etat_liste_interpolation,"interpolation...", Some(&enr.interpolation), 
                            move |ti| f(AttributMessage::ChangerInterpolationEnregistrement(id_e, ti).en_entite_message(id_attr))),
                    ], false));
                }
            }
        //}

        colonne = colonne.push(
        bouton_icone_centré("data/icones/plus.png", f(AttributMessage::AjouterEnregistrement.en_entite_message(id_attr)), String::from("Ajouter un nouveau point de controle"))
        );
    }

    /*if let Some(DonneeBrut::Date(n)) = ce.valeur().contenu() {
        colonne = colonne.push(ligne_selectionnable(None, iced::widget::row![
                texte("date", false),
                champ_libre_droite("date...", ce.valeur().valeur().texte(), Some(move |nouvelle_val| {f(AttributMessage::ChangerTexte(nouvelle_val).en_entite_message(id_attr))}), ce.valeur().valeur().defini(), None)
                ], false));
    }
    if let Some(DonneeBrut::Nombre(n)) = ce.valeur().contenu() {
        colonne = colonne.push(ligne_selectionnable(None, iced::widget::row![
                texte("unite", false),
                champ_libre_droite("unite...", ce.valeur().unite().texte(), Some(move |nouvelle_unite| f(AttributMessage::ChangerUnite(nouvelle_unite).en_entite_message(id_attr))), ce.valeur().unite().defini(), None)
                ], false));
        colonne = colonne.push(ligne_selectionnable(None, iced::widget::row![
                texte("valeur", false),
                champ_libre_droite("valeur...", ce.valeur().valeur().texte(), Some(move |nouvelle_val| {f(AttributMessage::ChangerTexte(nouvelle_val).en_entite_message(id_attr))}), ce.valeur().valeur().defini(), None)

                ], false));
    }
    if let Some(DonneeBrut::Courbe(dc)) = ce.valeur().contenu(){
        colonne = colonne.push(ligne_selectionnable(None, iced::widget::row![
                texte("unite", false),
                champ_libre_droite("unite...", ce.valeur().unite().texte(), Some(move |nouvelle_unite| f(AttributMessage::ChangerUnite(nouvelle_unite).en_entite_message(id_attr))), ce.valeur().unite().defini(), None)
                ], false));

        for (id,enr) in dc.enregistrement() {
            let timestamp = *id;
            colonne = colonne.push(ligne_selectionnable(None, iced::widget::row![
                champ_libre_droite(
                    "date", 
                    enr.texte_date(), 
                    Some(move |n_date| f(AttributMessage::ChangerDateEnregistrement(timestamp,n_date).en_entite_message(id_attr))),
                    enr.date.defini(),
                    None),
                champ_libre_centre(
                    "valeur", 
                    enr.texte_valeur(), 
                    Some(move |n_val| f(AttributMessage::ChangerValeurEnregistrement(timestamp,n_val).en_entite_message(id_attr))),
                    enr.valeur.defini(),
                    None),
                liste_deroulante(etat_liste_interpolation,"interpolation...", Some(&enr.interpolation), 
                    move |ti| f(AttributMessage::ChangerInterpolationEnregistrement(timestamp, ti).en_entite_message(id_attr))),
            ], false));
        }

        colonne = colonne.push(
        bouton_icone_centré("data/icones/plus.png", f(AttributMessage::AjouterEnregistrement.en_entite_message(id_attr)), String::from("Ajouter un nouveau point de controle"))
        );
    }*/
    widget::container(colonne)
}
