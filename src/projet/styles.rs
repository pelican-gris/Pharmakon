use iced::Color;

pub const GRIS_FONCE:Color = Color{ r: 0.3, g: 0.3, b: 0.3, a: 1.0 };
pub const GRIS_CLAIR:Color = Color{ r: 0.8, g: 0.8, b: 0.8, a: 1.0 };

pub const ROUGE_SANG:Color = Color{ r: 0.7, g: 0.0, b: 0.1, a: 1.0 };
pub const BLEU_ROI:Color = Color{ r: 0.0, g: 0.1, b: 0.7, a: 1.0 };
pub const ORANGE:Color = Color{ r: 0.7, g: 0.3, b: 0.1, a: 1.0 };

pub const COULEUR_COURBES:[Color;4] = [Color{ r: 0.0, g: 0.1, b: 0.7, a: 1.0 },
                                        Color{ r: 0.0, g: 0.7, b: 0.4, a: 1.0 },
                                        Color{ r: 0.3, g: 0.8, b: 0.2, a: 1.0 },
                                        Color{ r: 0.7, g: 0.3, b: 0.0, a: 1.0 }];

pub fn bouton_sans_fond() -> iced::widget::button::Style {
    iced::widget::button::Style {
        background:None,
        text_color:iced::Color::BLACK,
        border:iced::Border{color:iced::Color::BLACK, width:0.0, radius:iced::border::Radius::new(0.0)},
        shadow:iced::Shadow::default(),
        snap:false,
    }
}

pub fn texte_ok(ok:bool) -> iced::widget::text_input::Style {
    iced::widget::text_input::Style {
        border: iced::Border{color:GRIS_CLAIR, width:1.0, radius:iced::border::Radius::new(0.0)},
        icon: Color::WHITE,
        placeholder: Color::from_rgb(0.7, 0.7, 0.7),
        value: if ok {Color::BLACK} else {ROUGE_SANG},
        selection: Color::from_rgb(0.7, 0.7, 0.7),
        background: iced::Background::Color(Color::WHITE),
    }
}

pub fn texte_ok_seul(ok:bool) -> iced::widget::text_input::Style {
    iced::widget::text_input::Style {
        border: iced::Border{color:GRIS_CLAIR, width:1.0, radius:iced::border::Radius::new(6.0)},
        icon: Color::WHITE,
        placeholder: Color::from_rgb(0.7, 0.7, 0.7),
        value: if ok {Color::BLACK} else {ROUGE_SANG},
        selection: Color::from_rgb(0.7, 0.7, 0.7),
        background: iced::Background::Color(Color::WHITE),
    }
}

pub fn texte_ok_droite(ok:bool) -> iced::widget::text_input::Style {
    iced::widget::text_input::Style {
        border: iced::Border{color:GRIS_CLAIR, width:1.0, radius:iced::border::Radius::new(0.0).right(6.0)},
        icon: Color::WHITE,
        placeholder: Color::from_rgb(0.7, 0.7, 0.7),
        value: if ok {Color::BLACK} else {ROUGE_SANG},
        selection: Color::from_rgb(0.7, 0.7, 0.7),
        background: iced::Background::Color(Color::WHITE),
    }
}

pub fn texte_ok_centre(ok:bool) -> iced::widget::text_input::Style {
    iced::widget::text_input::Style {
        border: iced::Border{color:GRIS_CLAIR, width:1.0, radius:iced::border::Radius::new(0.0)},
        icon: Color::WHITE,
        placeholder: Color::from_rgb(0.7, 0.7, 0.7),
        value: if ok {Color::BLACK} else {ROUGE_SANG},
        selection: Color::from_rgb(0.7, 0.7, 0.7),
        background: iced::Background::Color(Color::WHITE),
    }
}

pub fn texte_ok_gauche(ok:bool) -> iced::widget::text_input::Style {
    iced::widget::text_input::Style {
        border: iced::Border{color:GRIS_CLAIR, width:1.0, radius:iced::border::Radius::new(0.0).left(6.0)},
        icon: Color::WHITE,
        placeholder: Color::from_rgb(0.7, 0.7, 0.7),
        value: if ok {Color::BLACK} else {ROUGE_SANG},
        selection: Color::from_rgb(0.7, 0.7, 0.7),
        background: iced::Background::Color(Color::WHITE),
    }
}

pub(crate) fn menu() -> iced::overlay::menu::Style {
    iced::overlay::menu::Style {
        background: iced::Background::Color(Color::WHITE),
        border: iced::Border{color:iced::Color::BLACK, width:0.0, radius:iced::border::Radius::new(0.0)},
        text_color: Color::BLACK,
        selected_text_color: ORANGE,
        selected_background: iced::Background::Color(Color::WHITE),
        shadow: iced::Shadow::default(),
    }
}

