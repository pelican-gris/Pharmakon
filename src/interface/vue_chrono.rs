use iced::border::Radius;
use iced::widget::canvas;
use iced::{Color, Length, Point, Rectangle, Renderer, Size, Theme, mouse, widget};

use crate::corpus::donnee::ddate::DDate;
use crate::corpus::donnee::ddonnee::DDonnee;
use crate::projet::elements_graphiques::*;
use crate::projet::styles;
use crate::application::supervisor::Manager;
use crate::interface::vue_locale::{EtatDurableVide, EtatVide, MoteurVL, VueType}; 
use crate::message::message::{Message, CorpusMessage};

const MARGE_GAUCHE:f32 = 150.0;

pub struct MoteurVueChrono {


}

impl<'de> MoteurVL<'de, EtatVide, EtatDurableVide> for MoteurVueChrono {
    fn afficher_tete<'a>(&self, _pane:iced::widget::pane_grid::Pane, manager:&'a crate::application::supervisor::Manager, _etat:&'a EtatVide, _etat_durable:&'a EtatDurableVide) -> iced::widget::Container<'a, crate::message::message::Message> {
        widget::container(widget::row![
            //texte_blanc("date actuelle", false),
            champ_libre_seul("date actuelle", &manager.corpus.date_actuelle.synthese(&manager.corpus.bibliotheque_unite, manager.corpus.date_actuelle.clone()), Some(|s| Message::CorpusMessage(CorpusMessage::ChangerDateActuelle(s))), manager.corpus.date_actuelle.valide()),
            espace(),
            champ_libre_gauche("début", &manager.corpus.date_debut.synthese(&manager.corpus.bibliotheque_unite, manager.corpus.date_actuelle.clone()), Some(|s| Message::CorpusMessage(CorpusMessage::ChangerDateDebut(s))), manager.corpus.date_debut.valide(), None),
            champ_libre_droite("fin", &manager.corpus.date_fin.synthese(&manager.corpus.bibliotheque_unite, manager.corpus.date_actuelle.clone()), Some(|s| Message::CorpusMessage(CorpusMessage::ChangerDateFin(s))), manager.corpus.date_fin.valide(), None),
            ])
    }

    fn afficher_corps<'a>(&self, _pane:iced::widget::pane_grid::Pane, manager:&'a crate::application::supervisor::Manager, _etat:&'a EtatVide, _etat_durable:&'a EtatDurableVide) -> iced::widget::Container<'a, crate::message::message::Message> {
                widget::container(widget::canvas(ChronoProgramme {manager}).width(Length::Fill).height(Length::Fill))

    }

    fn creer() -> Self {
        Self{}
    }

    fn vue_type(&self) -> VueType {
        VueType::Chrono
    }
}


#[derive(Default)]
pub struct EtatChronoProgamme {
    pub bouton_gauche_presse : bool,
    pub scroll_vert : i32,
    pub zoom_exp : f32,
    pub scroll_horiz : f32,
}

impl EtatChronoProgamme {
    pub fn zoom(&self) -> f32 {
        f32::powf(2.0, self.zoom_exp)
    }
}
// ici comme on est dans un canvas, y a un encapsulage supplémentaire
pub struct ChronoProgramme<'a> {
    pub manager : &'a Manager,
    //pub etat_durable_super:&'a EtatDurableCarteRelation,
    //pub etat_super:&'a EtatChrono,
    //pub selection: &'a Vec<usize>,
}


impl<'a> canvas::Program<Message> for ChronoProgramme<'a> {
    type State = EtatChronoProgamme;

    fn draw(&self, _etat: &EtatChronoProgamme,renderer: &Renderer,_theme: &Theme,bounds: Rectangle,_cursor: mouse::Cursor) -> Vec<canvas::Geometry> {
        let mut frame = canvas::Frame::new(renderer, bounds.size());
        let peinture_fond = canvas::Fill::from(Color::from_rgb(1.0,1.0,1.0));
        frame.fill_rectangle(Point::new(0.0,0.0),bounds.size(), peinture_fond);

        let mut dec = 0.0;
        for i in self.manager.corpus.selection.selection() {
            match i {
                crate::corpus::corpus::Identifiant::Entite(id) => {
                    if let Some(e) = self.manager.corpus.entite(*id) 
                    && let Some(m) = self.manager.corpus.modele(e.modele_id()){
                        let couleur_pleine = m.couleur();
                        let couleur_pale = Color{ r: 0.5 + m.rouge()/2.0, g: 0.5 + m.vert()/2.0, b : 0.5 + m.bleu()/2.0, a: 1.0 };

                        let contours_nom = canvas::Path::rounded_rectangle(Point{x:2.0,y:30.0*dec+2.0},Size::new(MARGE_GAUCHE-4.0, 26.0), Radius::new(5.0));
                        frame.fill( &contours_nom, couleur_pleine);
                        frame.fill_text(canvas::Text {
                            content: self.manager.corpus.champ_principal_entite(e),
                            position: Point { x: 26.0, y: 30.0*dec+5.0 }, 
                            size: iced::Pixels(14.0),
                            font: iced::Font::MONOSPACE,
                            color: if Color::WHITE.is_readable_on(couleur_pleine) {Color::WHITE} else {Color::BLACK},
                            ..canvas::Text::default()});

                        // le debut / fin (en pourcentage)
                        let mut debut = 0.0;
                        let mut fin = 1.0;

                        /*println!("{:#?}",self.manager.corpus.date_debut.en_nombre());
                        println!("{:#?}",self.manager.corpus.date_debut.en_nombre());
                        
                        if let Some(d) = m.debut(e) {
                            println!("{:#?}",d.en_nombre());
                        }
                        else {
                            println!("erreur de la lecture du début");
                        }*/
                        

                        if let Some(t_debut) = self.manager.corpus.date_debut.en_nombre()
                        && let Some(t_fin) = self.manager.corpus.date_fin.en_nombre()
                        && let Some(d) = self.manager.corpus.debut_entite(e)
                        && let Some(e_debut) = d.en_nombre() {
                            debut = ((e_debut-t_debut) as f32/(t_fin -t_debut) as f32).min(1.0).max(0.0);
                            //println!("debut : {}",debut);
                        }

                        if let Some(t_debut) = self.manager.corpus.date_debut.en_nombre()
                        && let Some(t_fin) = self.manager.corpus.date_fin.en_nombre()
                        && let Some(d) = self.manager.corpus.fin_entite(e)
                        && let Some(e_fin) = d.en_nombre() {
                            fin = ((e_fin-t_debut) as f32/(t_fin -t_debut) as f32).min(1.0).max(debut);
                            //println!("fin : {}",fin);
                        }

                        let contours_bloc_principal = canvas::Path::rounded_rectangle(Point{x:MARGE_GAUCHE + (bounds.width-MARGE_GAUCHE)*debut,y:30.0*dec+2.0},Size::new((bounds.width-MARGE_GAUCHE) * (fin - debut), 26.0), Radius::new(5.0));
                        frame.fill( &contours_bloc_principal, couleur_pale);
                    }
                    dec +=1.0;
                },
                _ => {}
            }


            
        }

         if let Some(t_debut) = self.manager.corpus.date_debut.en_nombre()
        && let Some(t_fin) = self.manager.corpus.date_fin.en_nombre()
        && let Some(d) = self.manager.corpus.date_actuelle.en_nombre(){
            let p  = (d-t_debut) as f32/(t_fin -t_debut) as f32 ;

            if p >= 0.0 && p <1.0 {
                let ligne = canvas::Path::line(Point{x:MARGE_GAUCHE +(bounds.width-MARGE_GAUCHE)*p,y:2.0}, 
                Point{x:MARGE_GAUCHE +(bounds.width-MARGE_GAUCHE)*p,y:bounds.height-32.0});
                let peinture_ligne = canvas::Stroke{width: 2.0,style: canvas::Style::Solid(styles::ROUGE_SANG),..canvas::Stroke::default()};

                frame.stroke(&ligne, peinture_ligne);
            }
        }
        

        frame.fill_rectangle(Point{x:0.0,y:bounds.height-30.0}, Size{width:bounds.width, height:30.0}, styles::GRIS_FONCE);

        vec![frame.into_geometry()]
    }
    
    fn update(
        &self,
        etat: &mut Self::State,
        event: &iced::Event,
        bounds: iced::Rectangle,
        cursor: iced::advanced::mouse::Cursor,
    ) -> Option<widget::Action<Message>> {
        match event {
            canvas::Event::Mouse(iced::mouse::Event::ButtonPressed(iced::mouse::Button::Left)) => {
                if let Some(position) = cursor.position_in(bounds) {
                    etat.bouton_gauche_presse = true;
                    let proportion = (position.x - MARGE_GAUCHE)/(bounds.width - MARGE_GAUCHE);
                    if proportion >= 0.0 && proportion <= 1.0 {
                        if let Some(t_0) = self.manager.corpus.date_debut.en_nombre()
                        && let Some(t_f) = self.manager.corpus.date_fin.en_nombre()
                        && t_0 < t_f {
                            if let Some(ddate) = DDate::depuis_nombre(t_0+((t_f-t_0) as f32*proportion) as i64){
                                return Some(widget::Action::publish(Message::CorpusMessage(CorpusMessage::ChangerDateActuelle(ddate.synthese(&self.manager.corpus.bibliotheque_unite, self.manager.corpus.date_actuelle.clone()).clone()))));
                            }
                        }
                    }
                }
            },
            // glissé
            canvas::Event::Mouse(iced::mouse::Event::CursorMoved{..}) => {
                if let Some(position) = cursor.position_in(bounds) 
                && etat.bouton_gauche_presse {
                    let proportion = (position.x - MARGE_GAUCHE)/(bounds.width - MARGE_GAUCHE);
                    if proportion >= 0.0 && proportion <= 1.0 {
                        if let Some(t_0) = self.manager.corpus.date_debut.en_nombre()
                        && let Some(t_f) = self.manager.corpus.date_fin.en_nombre()
                        && t_0 < t_f {
                            if let Some(ddate) = DDate::depuis_nombre(t_0+((t_f-t_0) as f32*proportion) as i64){
                                return Some(widget::Action::publish(Message::CorpusMessage(CorpusMessage::ChangerDateActuelle(ddate.synthese(&self.manager.corpus.bibliotheque_unite, self.manager.corpus.date_actuelle.clone()).clone()))));
                            }
                        }
                    }
                }
            },
            canvas::Event::Mouse(iced::mouse::Event::ButtonReleased(iced::mouse::Button::Left)) => {
                etat.bouton_gauche_presse = false;
            },
            canvas::Event::Mouse(iced::mouse::Event::WheelScrolled{delta:iced::mouse::ScrollDelta::Lines{y: _,..}}) => {
                    if let Some(_) = cursor.position_in(bounds) {
                        println!("TODO SCROLL CHRONO");
                    }
                }
            _ => {}
        }
        None
    }
    
    fn mouse_interaction(
        &self,
        _state: &Self::State,
        _bounds: iced::Rectangle,
        _cursor: iced::advanced::mouse::Cursor,
    ) -> iced::advanced::mouse::Interaction {
        iced::advanced::mouse::Interaction::default()
    }
}