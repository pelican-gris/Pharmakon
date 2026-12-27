use std::fmt::Display;

use iced::Color;
use iced::Length;
use iced::widget::text::IntoFragment;
use iced::widget::*;

use crate::message::message::Message;
use crate::message::message::UIMessage;
use crate::projet::styles;

const TITRE_TAILLE_TEXTE:f32 = 14.0;
const PETITE_TAILLE_TEXTE:f32 = 14.0;
const TRES_PETITE_TAILLE_TEXTE:f32 = 12.0;

const HAUTEUR_LIGNE:f32 = 20.0;
const ALINEA:f32 = 3.0;

pub fn ligne_selectionnable<'a>(action:Option<Message>, c:Row<'a, Message>, selectionne:bool) -> Container<'a, Message> {
    container(
        button(row![
            space().width(ALINEA),
            image(if selectionne {"data/icones/fleche.png"} else {"data/icones/fleche_vide.png"}).height(HAUTEUR_LIGNE),
            c,
            ])
            .on_press_maybe(action)
            .padding(0.0)
            .style(|_,_| styles::bouton_sans_fond()
        )
    )
}
pub fn titre<'a>(o_icone:Option<&str>, txt:&'a str) -> Container<'a, Message>{
    if let Some(icone) = o_icone {
        container(row![image(icone).height(HAUTEUR_LIGNE),
        text(txt)
        .font(iced::Font { weight: iced::font::Weight::Bold, ..Default::default() })
        .size(TITRE_TAILLE_TEXTE)].align_y(iced::Alignment::Center))
    }
    else {
        container(row![space().width(25.0),
        text(txt)
        .font(iced::Font { weight: iced::font::Weight::Bold, ..Default::default() })
        .size(TITRE_TAILLE_TEXTE)])
    }
}

pub fn titre_avec_bouton_icone<'a>(o_icone:Option<&str>, txt:&'a str, icone_bouton:&str, action:Message, indication:String) -> Container<'a, Message>{
        container(row![
            titre(o_icone, txt),
            space().width(Length::Fill),
            bouton_icone(icone_bouton, action, indication),
            space().width(10)]
            .align_y(iced::Alignment::Center))
}

pub fn espace() -> Space {
    space().width(10.0).height(10.0)
}
pub fn texte<'a, S:IntoFragment<'a>>(txt:S, highlight : bool) -> Container<'a, Message> {
    container(text(txt)
    .font(iced::Font { weight: if highlight {iced::font::Weight::Bold} else {iced::font::Weight::Normal},
         ..Default::default() })
    .size(PETITE_TAILLE_TEXTE)).width(Length::Fill)
}

pub fn texte_blanc<'a, S:IntoFragment<'a>>(txt:S, highlight : bool) -> Container<'a, Message> {
    container(text(txt)
    .font(iced::Font { weight: if highlight {iced::font::Weight::Bold} else {iced::font::Weight::Normal},
         ..Default::default() })
    .size(PETITE_TAILLE_TEXTE)
    .color(Color::WHITE)).width(Length::Fill).height(Length::Shrink)
}

pub fn petit_texte_blanc<'a, S:IntoFragment<'a>>(txt:S, highlight : bool) -> Container<'a, Message> {
    container(text(txt)
    .font(iced::Font { weight: if highlight {iced::font::Weight::Bold} else {iced::font::Weight::Normal},
         ..Default::default() })
    .size(TRES_PETITE_TAILLE_TEXTE)
    .color(Color::WHITE)).width(Length::Fill).height(Length::Shrink)
}

pub fn champ_libre_seul<'a, F:Fn(String) -> Message + 'a>(placeholder:&str, valeur:&String, on_input : Option<F>, valide:bool) -> TextInput<'a, Message>{
    text_input(placeholder, valeur)
    .on_input_maybe(on_input)
    .on_submit(Message::UIMessage(UIMessage::FocusSuivant))
    .size(PETITE_TAILLE_TEXTE)
    .padding([2.0,5.0])
    .style(move |_,_| styles::texte_ok_seul(valide))
    .width(Length::Fill)
}

pub fn champ_libre_droite<'a, F:Fn(String) -> Message + 'a>(placeholder:&str, valeur:&String, on_input : Option<F>, valide:bool, id:Option<String>) -> TextInput<'a, Message>{
    let mut r = text_input(placeholder, valeur)
    .on_input_maybe(on_input)
    .on_submit(Message::UIMessage(UIMessage::FocusSuivant))
    .size(PETITE_TAILLE_TEXTE)
    .padding([2.0,5.0])
    .style(move |_,_| styles::texte_ok_droite(valide))
    .width(Length::Fill);

    if let Some(idr) = id {
        r = r.id(idr);
    }
    r
}

pub fn champ_libre_centre<'a, F:Fn(String) -> Message + 'a>(placeholder:&str, valeur:&String, on_input : Option<F>, valide:bool, id:Option<String>) -> TextInput<'a, Message>{
    let mut r = text_input(placeholder, valeur)
    .on_input_maybe(on_input)
    .on_submit(Message::UIMessage(UIMessage::FocusSuivant))
    .size(PETITE_TAILLE_TEXTE)
    .padding([2.0,5.0])
    .style(move |_,_| styles::texte_ok_centre(valide))
    .width(Length::Fill);

    if let Some(idr) = id {
        r = r.id(idr);
    }
    r
}

pub fn champ_libre_gauche<'a, F:Fn(String) -> Message + 'a>(placeholder:&str, valeur:&String, on_input : Option<F>, valide:bool, id:Option<String>) -> TextInput<'a, Message>{
    let mut r = text_input(placeholder, valeur)
    .on_input_maybe(on_input)
    .on_submit(Message::UIMessage(UIMessage::FocusSuivant))
    .size(PETITE_TAILLE_TEXTE)
    .padding([2.0,5.0])
    .style(move |_,_| styles::texte_ok_gauche(valide))
    .width(Length::Fill);

    if let Some(idr) = id {
        r = r.id(idr);
    }
    r
}

pub fn gros_bouton<'a, S:IntoFragment<'a>>(txt:S, action:Message, indication:String) -> Container<'a,Message> {
    iced::widget::Container::new(
        iced::widget::mouse_area(
            iced::widget::button(
                iced::widget::container(
                    texte(txt, true)
                )
            .align_x(iced::Alignment::Center)
            .align_y(iced::Alignment::Center)
            )
            .on_press(action)
        ).on_enter(Message::ChangerMessagePiedDePage(Some(indication)))
        .on_exit(Message::ChangerMessagePiedDePage(None))
    )
}

pub fn bouton<'a, S:IntoFragment<'a>>(txt:S, action:Message, indication:String) -> Container<'a,Message> {
    iced::widget::Container::new(
        iced::widget::mouse_area(
            iced::widget::button(
                iced::widget::container(
                    texte(txt, true)
                )
            .width(Length::Fill)
            .align_x(iced::Alignment::Center)
            .align_y(iced::Alignment::Center)
            )
            .padding(0.0)
            .style(|_,_| styles::bouton_sans_fond())
            .on_press(action)
            .width(Length::Shrink)
            .height(HAUTEUR_LIGNE)
        ).on_enter(Message::ChangerMessagePiedDePage(Some(indication)))
        .on_exit(Message::ChangerMessagePiedDePage(None))
    )
}

pub fn case_a_cocher<'a, S:IntoFragment<'a>, F:Fn(bool) -> Message + 'static>(est_coché:bool, txt:S, action:F) -> Container<'a,Message> {
    iced::widget::Container::new(
        row![
            iced::widget::checkbox(est_coché)
            .on_toggle(action),
            space().width(10.0),
            texte(txt, false),
        ].align_y(iced::Alignment::Center)
    )
}

pub fn bouton_icone<'a>(icone:&str, action:Message, indication:String) -> Container<'a,Message> {
    iced::widget::Container::new(
        iced::widget::mouse_area(
                iced::widget::button(
                iced::widget::Container::new(iced::widget::image(icone)
                .height(HAUTEUR_LIGNE))
                .width(Length::Fill)
                .align_x(iced::Alignment::Center)
                .align_y(iced::Alignment::Center)
            )
            .padding(0.0)
            .style(|_,_| styles::bouton_sans_fond())
            .on_press(action)
            .width(Length::Shrink)
            .height(HAUTEUR_LIGNE)
        ).on_enter(Message::ChangerMessagePiedDePage(Some(indication)))
        .on_exit(Message::ChangerMessagePiedDePage(None))
    )
}

pub fn icone(icone:&str) -> Container<'_,Message> {
    iced::widget::Container::new(iced::widget::image(icone)
    .height(HAUTEUR_LIGNE))
    .width(Length::Fill)
    .align_x(iced::Alignment::Center)
    .align_y(iced::Alignment::Center)
}

pub fn bouton_icone_centré<'a>(icone:&str, action:Message, indication:String) -> Container<'a,Message> {
    iced::widget::Container::new(
        iced::widget::mouse_area(
            iced::widget::button(
                iced::widget::Container::new(iced::widget::image(icone)
                .height(HAUTEUR_LIGNE))
                .width(Length::Fill)
                .align_x(iced::Alignment::Center)
                .align_y(iced::Alignment::Center)
            )
            .padding(0.0)
            .style(|_,_| styles::bouton_sans_fond())
            .on_press(action)
            .width(Length::Fill)
            .height(HAUTEUR_LIGNE)
        ).on_enter(Message::ChangerMessagePiedDePage(Some(indication)))
        .on_exit(Message::ChangerMessagePiedDePage(None))
    )
}

pub fn liste_deroulante<'a, T:Display+Clone+'static, F:Fn(T) -> Message + 'static>(state:&'a combo_box::State<T>, placeholder:&str, selection:Option<&T>, f:F)  -> Container<'a,Message> {
    container(
        combo_box(state,placeholder, selection, f)
        .size(PETITE_TAILLE_TEXTE)
        .input_style(move |_,_| styles::texte_ok_seul(true))
        .menu_style(move |_| styles::menu())
        .padding([2.0,5.0])
    )
}