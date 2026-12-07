use iced::border::Radius;
use iced::widget::canvas::{self, Path};
use iced::{Color, Length, Point, Rectangle, Renderer, Size, Theme, mouse, widget};

use crate::calculateur::donnee_calc::DonneeCalc;
use crate::corpus::corpus::Identifiant;
use crate::corpus::donnee::Donnee;
use crate::corpus::donnee::dcourbe::PointCourbe;
use crate::corpus::donnee::ddate::DDate;
use crate::corpus::donnee::ddonnee::DDonnee;
use crate::outils::listefloat::EnsembleOrdonneeFloat;
use crate::projet::elements_graphiques::*;
use crate::projet::styles;
use crate::application::supervisor::Manager;
use crate::interface::vue_locale::{EtatDurableVide, EtatVide, MoteurVL, VueType}; 
use crate::message::message::{CorpusMessage, LAttributSelection, Message};

const MARGE_GAUCHE:f32 = 0.0;

pub struct MoteurVueProba {


}

impl<'de> MoteurVL<'de, EtatVide, EtatDurableVide> for MoteurVueProba {
    fn afficher_tete<'a>(&self, _pane:iced::widget::pane_grid::Pane, manager:&'a crate::application::supervisor::Manager, _etat:&'a EtatVide, _etat_durable:&'a EtatDurableVide) -> iced::widget::Container<'a, crate::message::message::Message> {
        widget::container(widget::row![])
    }

    fn afficher_corps<'a>(&self, _pane:iced::widget::pane_grid::Pane, manager:&'a crate::application::supervisor::Manager, _etat:&'a EtatVide, _etat_durable:&'a EtatDurableVide) -> iced::widget::Container<'a, crate::message::message::Message> {
                widget::container(widget::canvas(GrapheProgramme {manager}).width(Length::Fill).height(Length::Fill))

    }

    fn creer() -> Self {
        Self{}
    }

    fn vue_type(&self) -> VueType {
        VueType::Proba
    }
}


#[derive(Default)]
pub struct EtatProbaProgamme {
    pub bouton_gauche_presse : bool,
    pub scroll_vert : f32,
    pub zoom_exp : f32,
    pub scroll_horiz : f32,
}

impl EtatProbaProgamme {
    pub fn zoom(&self) -> f32 {
        f32::powf(2.0, self.zoom_exp)
    }
}
// ici comme on est dans un canvas, y a un encapsulage supplémentaire
pub struct GrapheProgramme<'a> {
    pub manager : &'a Manager,
    //pub etat_durable_super:&'a EtatDurableCarteRelation,
    //pub etat_super:&'a EtatChrono,
    //pub selection: &'a Vec<usize>,
}


impl<'a> canvas::Program<Message> for GrapheProgramme<'a> {
    type State = EtatProbaProgamme;

    fn draw(&self, etat: &EtatProbaProgamme,renderer: &Renderer,_theme: &Theme,bounds: Rectangle,_cursor: mouse::Cursor) -> Vec<canvas::Geometry> {
        let mut frame = canvas::Frame::new(renderer, bounds.size());
        let peinture_fond = canvas::Fill::from(Color::from_rgb(1.0,1.0,1.0));
        frame.fill_rectangle(Point::new(0.0,0.0),bounds.size(), peinture_fond);

        let gris = canvas::Stroke{
                            width: 1.0,
                            style: canvas::Style::Solid(styles::GRIS_CLAIR),
                            ..canvas::Stroke::default()};
        
        frame.stroke(&Path::line(Point{x:0.0,y:3.0*bounds.height/4.0},Point{x:bounds.width,y:3.0*bounds.height/4.0}), gris);

        let mut dec = 0.0;
        let mut index_couleur = 0;

        for i in self.manager.corpus.selection.selection() {
            match i {
                crate::corpus::corpus::Identifiant::Attribut(id_parent, id_attr) => {
                    let mut ceo = None;
                     if let Identifiant::Entite(id_e) = id_parent.as_ref() 
                     && let Some(e) = self.manager.corpus.entite(*id_e) 
                     && let Some(ce_ref) = e.acceder_attribut(LAttributSelection::ParID(*id_attr)){
                        ceo = Some(ce_ref);
                     }

                     if let Identifiant::EntiteDeLien(id_a, id_b, id_e) = id_parent.as_ref() 
                     && let Some(btm) = self.manager.corpus.relations_entre_entites().attribut(*id_a, *id_b)
                     && let Some(e) = btm.get(id_e)
                     && let Some(ce_ref) = e.acceder_attribut(LAttributSelection::ParID(*id_attr)){
                        //println!("success !!");
                        ceo = Some(ce_ref);
                     }

                    if let Some(ce) = ceo{
                        let couleur = canvas::Stroke{
                            width: 1.0,
                            style: canvas::Style::Solid(styles::COULEUR_COURBES[index_couleur%styles::COULEUR_COURBES.len()]),
                            ..canvas::Stroke::default()};
                        
                        if let Some(t_debut) = self.manager.corpus.date_debut.en_nombre()
                        && let Some(t_fin) = self.manager.corpus.date_fin.en_nombre() {
                            match ce.valeur() {
                                Donnee::Probabilité(dproba) => {
                                    let o_cumul = dproba.cumul_distrib();

                                    if let Some(moyenne) = dproba.moyenne()
                                    && let Some(e_t) = dproba.ecart_type()
                                    && let Some(cumul) = o_cumul { 
                                        let zoom_x = bounds.width/(5.0*e_t);

                                        let courbe = cumul.courbe();

                                        let zoom_y = bounds.height/(2.0*courbe.valeurs().iter().fold(0.0 as f32, |a,(_,b)|a.max(*b)));

                                        let mut old_xy = None::<(f32,f32)>;

                                        
                                        for (x,y) in courbe.valeurs() {
                                            if let Some((old_x, old_y)) = old_xy {
                                                let chemin =  canvas::Path::line(
                                                    Point{x:bounds.width/2.0+(old_x-moyenne)*zoom_x, y:3.0*bounds.height/4.0-old_y*zoom_y}, 
                                                    Point{x:bounds.width/2.0+(x-moyenne)*zoom_x, y:3.0*bounds.height/4.0-y*zoom_y});

                                            frame.stroke(&chemin, couleur);
                                            }
                                            old_xy = Some((x,y));
                                        }
                                    }
                                
                                },
                                _ => {}

                            }
                        }
                    }
                },
                _ => {}
            }
    }
    
    vec![frame.into_geometry()]

}
}