
//use crate::interface::vue_detaillee::{VueDetaillee, afficher_vue_detaillee};
use crate::{interface::vue_pied_de_page::PiedDePage, message::message::*, projet::elements_graphiques::*};
use super::vue_locale::*;
use crate::application::supervisor::Manager;

use iced::{wgpu::naga::MathFunction::Length, widget};
use iced::widget::pane_grid::Configuration;
use serde::{Deserialize, Serialize};


pub struct EtatVueGlobale {
    pub panneaux: widget::pane_grid::State<Panneau>,
}

impl EtatVueGlobale {
    pub fn creer() -> Self {
        let (panneaux,_) = widget::pane_grid::State::new(Panneau::creer_base());
        EtatVueGlobale{panneaux}
    }

    // pour pouvoir serializer / deserializer
    pub fn configuration(&self) -> ConfigEVG {
        self.node_en_config_evg(self.panneaux.layout())
    }

    pub fn charger(&mut self, config:ConfigEVG, manager:&Manager) {
        let config_iced = config.en_configuration(manager);
        self.panneaux = widget::pane_grid::State::with_configuration(config_iced);
    }

    fn node_en_config_evg(&self, node:&iced::widget::pane_grid::Node) -> ConfigEVG {
        return match node {
            widget::pane_grid::Node::Split { id:_, axis, ratio, a, b } => {
                ConfigEVG::Separation{ratio:*ratio,
                    axe:Axe::depuis(axis),
                    a:Box::new(self.node_en_config_evg(a)), 
                    b:Box::new(self.node_en_config_evg(b))}
            },
            widget::pane_grid::Node::Pane(pane) => {
                if let Some(panneau) = self.panneaux.get(pane.clone()) {
                     ConfigEVG::Panneau(panneau.vue.vue_type(), panneau.vue.evds())
                }
                else {
                    ConfigEVG::PanneauVide
                }
               
            },
        }
    }
}

// pour pouvoir serializer / deserializer
#[derive(Clone, Serialize, Deserialize)]
pub enum ConfigEVG {
    Separation{ratio:f32,axe:Axe,a:Box<ConfigEVG>,b:Box<ConfigEVG>},
    Panneau(VueType, EVDS),
    PanneauVide,
}

impl ConfigEVG {
    pub fn en_configuration(&self, manager:&Manager) -> iced::widget::pane_grid::Configuration<Panneau> {
        match self {
            ConfigEVG::Separation { ratio, axe, a, b } => {
                Configuration::Split { 
                    axis: axe.vers(),
                     ratio:*ratio, 
                     a: Box::new(a.en_configuration(manager)), 
                     b: Box::new(b.en_configuration(manager)) }
            },
            ConfigEVG::Panneau(vt, evds) => {
                Configuration::Pane(Panneau::creer(Vue::creer_avec_etat_durable(vt.clone(), evds.clone())))
            },
            ConfigEVG::PanneauVide => {
                Configuration::Pane(Panneau::creer(Vue::creer(VueType::defaut())))
            },
        }
    }
}
#[derive(Clone, Serialize, Deserialize)]
pub enum Axe{
    Vertical,
    Horizontal,
}

impl Axe {
    pub fn depuis(axe:&iced::widget::pane_grid::Axis) -> Self {
        match axe {
            widget::pane_grid::Axis::Horizontal => Axe::Horizontal,
            widget::pane_grid::Axis::Vertical => Axe::Vertical,
        }
    }

    pub fn vers(&self) -> iced::widget::pane_grid::Axis {
        match self {
            Axe::Horizontal => widget::pane_grid::Axis::Horizontal,
            Axe::Vertical => widget::pane_grid::Axis::Vertical,
        }
    }
}

//#[derive(Clone)]
pub struct Panneau {
    //pub(super) panneau_contenu:PanneauContenu,
    // on gere ici l'Etat global de la vue locale et les elements contenu dans la vue c'est à dire
    //1. la vue locale
    pub vue:Vue,
    //2. la liste de tous les panneaux affichables pour le widget de changement de vue
    pub etat_liste_panneau : widget::combo_box::State<VueType>,
}

impl Panneau {
    pub fn creer(vue:Vue) -> Self {
        Self{vue, etat_liste_panneau:widget::combo_box::State::new(VueType::tous())}
    }

    pub fn changer_vue_locale(&mut self, vt:VueType) {
        self.vue = Vue::creer(vt);
    }

    pub(crate) fn creer_base() -> Panneau {
        Self{vue:Vue::creer(VueType::CarteRelation),
            etat_liste_panneau:widget::combo_box::State::new(VueType::tous())}
    }
}


pub fn generer_page<'a>(etat:&'a EtatVueGlobale, manager:&'a Manager)  -> iced::Element<'a, Message>  {
    widget::column![
        widget::pane_grid(&etat.panneaux, |pane, panneau, _is_maximized| {
            widget::pane_grid::Content::new(
                widget::container(
                    widget::column![
                        // la barre du haut
                        widget::container(
                            widget::row![
                                liste_deroulante(&panneau.etat_liste_panneau,"Vue...",Some(&panneau.vue.vue_type()),move |pt| {Message::UIMessage(UIMessage::ChangerVue(pane,pt))})
                                .width(100.0),
                                widget::space().width(20.0),
                                widget::row![
                                    panneau.vue.afficher_tete(pane, manager),
                                    widget::space().width(20.0)]
                                .width(iced::Length::Fill),
                                widget::row![
                                    bouton_icone("data/icones/separation_verticale.png", Message::UIMessage(UIMessage::SeparerPanneauVertical(pane)), String::from("Séparer verticalement")),
                                    bouton_icone("data/icones/separation_horizontale.png", Message::UIMessage(UIMessage::SeparerPanneauHorizontal(pane)), String::from("Séparer horizontalement")),
                                    bouton_icone("data/icones/croix_blanche.png", Message::UIMessage(UIMessage::FermerPanneau(pane)), String::from("Fermer le panneau")),
                                ]
                            ].width(iced::Length::Fill)
                        ).height(30.0)
                        .style(move |_theme| iced::widget::container::background(iced::Color::from_rgb(0.2,0.2,0.2)))
                        .align_y(iced::Alignment::Center)
                        .width(iced::Length::Fill)
                        .padding(5.0),
                        panneau.vue.afficher_corps(pane, manager)
                    ]
                )
            )
        })
        .spacing(2.0)
        .on_resize(10, |pane_grid| Message::UIMessage(UIMessage::RedimensionnerPanneau(pane_grid))),
        PiedDePage::afficher(manager)]
        .into()
}

