use iced::{Length, widget};

use crate::{application::supervisor::Manager, message::message::Message, projet::elements_graphiques::*};

pub struct PiedDePage{}

impl<'a> PiedDePage{
    pub fn afficher(manager:&'a Manager) -> iced::widget::Container<'a, Message> {
        let mut ligne:iced::widget::Row<'a,Message> = iced::widget::Row::new()
        .spacing(5.0)
        .align_y(iced::Alignment::Center)
        .height(Length::Fill);

        ligne = ligne.push(widget::space().width(20));
        
        if let Some(texte) = manager.infos_pied_de_page.texte.clone() {
            ligne = ligne.push(petit_texte_blanc(texte, false));
        }

        ligne = ligne.push(widget::space().width(Length::Fill));

        if manager.infos_pied_de_page.calcul_en_cours {
            ligne = ligne.push(petit_texte_blanc(String::from("calcul en cours..."), true).width(Length::Shrink));
        }

        ligne = ligne.push(widget::space().width(20));

        widget::container(ligne)
        .height(25.0)
        .style(move |_theme| iced::widget::container::background(iced::Color::BLACK))
        .width(iced::Length::Fill)
    }
}