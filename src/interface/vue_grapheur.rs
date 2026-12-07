use iced::border::Radius;
use iced::widget::canvas::{self, Path};
use iced::{Color, Length, Point, Rectangle, Renderer, Size, Theme, mouse, widget};

use crate::calculateur::donnee_calc::DonneeCalc;
use crate::corpus::corpus::Identifiant;
use crate::corpus::donnee::Donnee;
use crate::corpus::donnee::dcourbe::PointCourbe;
use crate::corpus::donnee::ddate::DDate;
use crate::corpus::donnee::ddonnee::DDonnee;
use crate::projet::elements_graphiques::*;
use crate::projet::styles;
use crate::application::supervisor::Manager;
use crate::interface::vue_locale::{EtatDurableVide, EtatVide, MoteurVL, VueType}; 
use crate::message::message::{CorpusMessage, LAttributSelection, Message};

const MARGE_GAUCHE:f32 = 0.0;

pub struct MoteurVueGraphe {


}

impl<'de> MoteurVL<'de, EtatVide, EtatDurableVide> for MoteurVueGraphe {
    fn afficher_tete<'a>(&self, _pane:iced::widget::pane_grid::Pane, manager:&'a crate::application::supervisor::Manager, _etat:&'a EtatVide, _etat_durable:&'a EtatDurableVide) -> iced::widget::Container<'a, crate::message::message::Message> {
        widget::container(widget::row![
            //texte_blanc("date actuelle", false),
            champ_libre_seul("date actuelle", &manager.corpus.date_actuelle.synthese(&manager.corpus.bibliotheque_unite, manager.corpus.date_actuelle.clone()), Some(|s| Message::CorpusMessage(CorpusMessage::ChangerDateActuelle(s))), manager.corpus.date_actuelle.valide()),
            espace(),
            champ_libre_gauche("début", &manager.corpus.date_debut.synthese(&manager.corpus.bibliotheque_unite, manager.corpus.date_actuelle.clone()), Some(|s| Message::CorpusMessage(CorpusMessage::ChangerDateDebut(s))), manager.corpus.date_debut.valide()),
            champ_libre_droite("fin", &manager.corpus.date_fin.synthese(&manager.corpus.bibliotheque_unite, manager.corpus.date_actuelle.clone()), Some(|s| Message::CorpusMessage(CorpusMessage::ChangerDateFin(s))), manager.corpus.date_fin.valide()),
            espace(),
            champ_libre_gauche("pas", &manager.corpus.pas_de_temps.texte_valeur(), Some(|s| Message::CorpusMessage(CorpusMessage::ChangerValeurPas(s))), manager.corpus.date_actuelle.valide()),
            champ_libre_droite("unite de pas", &manager.corpus.pas_de_temps.texte_unite(), Some(|s| Message::CorpusMessage(CorpusMessage::ChangerUnitePas(s))), manager.corpus.date_actuelle.valide()),

        ])
    }

    fn afficher_corps<'a>(&self, _pane:iced::widget::pane_grid::Pane, manager:&'a crate::application::supervisor::Manager, _etat:&'a EtatVide, _etat_durable:&'a EtatDurableVide) -> iced::widget::Container<'a, crate::message::message::Message> {
                widget::container(widget::canvas(GrapheProgramme {manager}).width(Length::Fill).height(Length::Fill))

    }

    fn creer() -> Self {
        Self{}
    }

    fn vue_type(&self) -> VueType {
        VueType::Grapheur
    }
}


#[derive(Default)]
pub struct EtatGrapheProgamme {
    pub bouton_gauche_presse : bool,
    pub scroll_vert : f32,
    pub zoom_exp : f32,
    pub scroll_horiz : f32,
}

impl EtatGrapheProgamme {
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
    type State = EtatGrapheProgamme;

    fn draw(&self, etat: &EtatGrapheProgamme,renderer: &Renderer,_theme: &Theme,bounds: Rectangle,_cursor: mouse::Cursor) -> Vec<canvas::Geometry> {
        let mut frame = canvas::Frame::new(renderer, bounds.size());
        let peinture_fond = canvas::Fill::from(Color::from_rgb(1.0,1.0,1.0));
        frame.fill_rectangle(Point::new(0.0,0.0),bounds.size(), peinture_fond);

        let gris = canvas::Stroke{
                            width: 1.0,
                            style: canvas::Style::Solid(styles::GRIS_CLAIR),
                            ..canvas::Stroke::default()};
        
        frame.stroke(&Path::line(Point{x:0.0,y:bounds.height/2.0},Point{x:bounds.width,y:bounds.height/2.0}), gris);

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

                    /*if let Identifiant::EntiteDeLien(id_a, id_b, id_e) = id_parent.as_ref() {
                        println!("A");
                    }
                    if let Identifiant::EntiteDeLien(id_a, id_b, id_e) = id_parent.as_ref()
                    && let Some(btm) = self.manager.corpus.relations_entre_entites().attribut(*id_a, *id_b){
                        println!("B");
                    }
                    if let Identifiant::EntiteDeLien(id_a, id_b, id_e) = id_parent.as_ref()
                    && let Some(btm) = self.manager.corpus.relations_entre_entites().attribut(*id_a, *id_b)
                    && let Some(e) = btm.get(id_e) {
                        println!("C {} {} {}", id_a, id_b, id_e);
                    }
                    if let Identifiant::EntiteDeLien(id_a, id_b, id_e) = id_parent.as_ref()
                    && let Some(btm) = self.manager.corpus.relations_entre_entites().attribut(*id_a, *id_b)
                    && let Some(e) = btm.get(id_e)
                    && let Some(ce_ref) = e.acceder_attribut(LAttributSelection::ParID(*id_a)){
                        println!("D");
                    }*/

                    if let Some(ce) = ceo{
                        let couleur = canvas::Stroke{
                            width: 1.0,
                            style: canvas::Style::Solid(styles::COULEUR_COURBES[index_couleur%styles::COULEUR_COURBES.len()]),
                            ..canvas::Stroke::default()};
                        
                        if let Some(t_debut) = self.manager.corpus.date_debut.en_nombre()
                        && let Some(t_fin) = self.manager.corpus.date_fin.en_nombre() {

                            let mut chemin = Vec::new();

                            match ce.valeur() {
                                Donnee::Nombre(dnombre) => {
                                    if let Some(v) = dnombre.valeur() {
                                        /*let chemin =  canvas::Path::line(
                                            Point{x:0.0, y:bounds.height/2.0 - etat.zoom() * v - etat.scroll_vert},
                                            Point{x:bounds.width, y:bounds.height/2.0 - etat.zoom() * v - etat.scroll_vert});
                                        frame.stroke(&chemin, couleur);*/
                                        chemin.push((t_debut, *v));
                                        chemin.push((t_fin, *v));
                                    }
                                },
                                Donnee::Courbe(dcourbe_l) => {
                                    let mut dcourbe = dcourbe_l.clone();
                                    if dcourbe_l.enregistrement().len() == 0 
                                    && let Some (ref_cal) = ce.ref_calc() {
                                        if let Some(DonneeCalc::Simple(_, Donnee::Courbe(dc))) = self.manager.calc.acceder(ref_cal) {
                                            //println!("proxy : {} #{}", dc.enregistrement().len(), ref_cal);
                                            dcourbe = dc.clone();
                                        }
                                    }
                                    let mut o_precedent: Option<&PointCourbe> = None;
                                    for (_, point_courbe) in dcourbe.enregistrement() {
                                        //println!("{} - {}", point_courbe.texte_date(), point_courbe.valeur);
                                        if let Some(precedent) = o_precedent {
                                            /*let x1 = bounds.width * (precedent.timestamp - t_debut) as f32 / (t_fin - t_debut) as f32;
                                            let y1 = bounds.height/2.0 - etat.zoom() * precedent.valeur - etat.scroll_vert;

                                            let x2 = bounds.width * (point_courbe.timestamp - t_debut) as f32 / (t_fin - t_debut) as f32;
                                            let y2 = bounds.height/2.0 - etat.zoom() * point_courbe.valeur - etat.scroll_vert;*/

                                            match precedent.interpolation {
                                                crate::corpus::donnee::dcourbe::Interpolation::Constant => {
                                                    chemin.push((point_courbe.timestamp, precedent.valeur));
                                                    chemin.push((point_courbe.timestamp, point_courbe.valeur));
                                                    //let chemin =  canvas::Path::line(Point{x:x1, y:y1}, Point{x:x1, y:y2});
                                                    //frame.stroke(&chemin, couleur);
                                                    //frame.fill_rectangle(Point{x:x1-2.0,y:y1-2.0}, Size { width: 4.0, height: 4.0 }, styles::BLEU_ROI);
                                                },
                                                crate::corpus::donnee::dcourbe::Interpolation::Lineaire => {
                                                    chemin.push((point_courbe.timestamp, point_courbe.valeur));
                                                    //let chemin =  canvas::Path::line(Point{x:x1, y:y1}, Point{x:x2, y:y2});
                                                    //frame.stroke(&chemin, couleur);
                                                    //frame.fill_rectangle(Point{x:x1-2.0,y:y1-2.0}, Size { width: 4.0, height: 4.0 }, styles::BLEU_ROI);

                                                },
                                                crate::corpus::donnee::dcourbe::Interpolation::Pente => {
                                                    chemin.push((point_courbe.timestamp, precedent.valeur + precedent.pente * (point_courbe.timestamp - precedent.timestamp) as f32));
                                                    chemin.push((point_courbe.timestamp, point_courbe.valeur));

                                                    //let x3 = x1 + pente * (point_courbe.timestamp - precedent.timestamp) as f32;
                                                    //let chemin =  canvas::Path::line(Point{x:x1, y:y1}, Point{x:x3, y:y2});
                                                    //frame.stroke(&chemin, couleur);
                                                    //frame.fill_rectangle(Point{x:x1-2.0,y:y1-2.0}, Size { width: 4.0, height: 4.0 }, styles::BLEU_ROI);
                                                },
                                            }
                                            
                                        }
                                        else{
                                            chemin.push((point_courbe.timestamp, point_courbe.valeur));
                                        }
                                        o_precedent = Some(point_courbe);
                                    }
                                },
                                _ => {},
                            }

                            let mut old_p = None;

                            let mut v_max = chemin.iter().map(|(_,v)| *v).fold(f32::MIN, |a,b| a.max(b));
                            let mut v_min = chemin.iter().map(|(_,v)| *v).fold(f32::MAX, |a,b| a.min(b));

                            let mut echelle =bounds.height*0.8/ (v_max-v_min);

                            if echelle.is_infinite() {
                                echelle = 1.0;
                            }

                            let mediane: f32 = (v_min + v_max)/2.0;
                            
                            for p in chemin {
                                if let Some((ante_x, ante_y)) = old_p {
                                    let (px,py) = p;

                                    let x1 = bounds.width * (ante_x - t_debut) as f32 / (t_fin - t_debut) as f32;
                                    let y1:f32 = bounds.height/2.0 - (ante_y - mediane) *echelle;

                                    let x2 = bounds.width * (px - t_debut) as f32 / (t_fin - t_debut) as f32;
                                    let y2:f32 = bounds.height/2.0 - (py - mediane) *echelle;

                                    if y1.is_finite() && y2.is_finite() {
                                        let chemin =  canvas::Path::line(Point{x:x1, y:y1}, Point{x:x2, y:y2});
                                        frame.stroke(&chemin, couleur);
                                    }
                                    

                                    //frame.fill_rectangle(Point{x:x1-2.0,y:y1-2.0}, Size { width: 4.0, height: 4.0 }, styles::BLEU_ROI);
                                    //frame.fill_rectangle(Point{x:x2-2.0,y:y2-2.0}, Size { width: 4.0, height: 4.0 }, styles::BLEU_ROI);
                                }
                                old_p = Some(p);
                            }
                        }
                    }

                    index_couleur+=1;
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
                Point{x:MARGE_GAUCHE +(bounds.width-MARGE_GAUCHE)*p,y:bounds.height-2.0});
                let peinture_ligne = canvas::Stroke{width: 2.0,style: canvas::Style::Solid(styles::ROUGE_SANG),..canvas::Stroke::default()};

                frame.stroke(&ligne, peinture_ligne);
            }
        }
        

        //frame.fill_rectangle(Point{x:0.0,y:bounds.height-30.0}, Size{width:bounds.width, height:30.0}, styles::GRIS_FONCE);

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
                        println!("TODO SCROLL GRAPHE ?");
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