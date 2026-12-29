mod carte_relations_extension;

use iced::border::Radius;
use iced::widget::canvas::Cache;
use iced::widget::combo_box::State;
use iced::{Length, Size, mouse, widget};
use iced::widget::{Row, canvas};
use iced::{Color, Rectangle, Renderer, Theme, Point};
//use iced::border::Radius;
use iced::keyboard::Key;
use serde::{Deserialize, Serialize};


use std::ops::{Sub,Mul};

use crate::application::supervisor::Manager;
use crate::corpus::corpus::{Identifiant, IdNom};
use crate::interface::vue_carte_relations::carte_relations_extension::*;
use crate::interface::vue_locale::*;
use crate::message::message::*;
use crate::corpus::registre::Registrable;
use crate::projet::elements_graphiques::*;
use crate::projet::styles::bouton_sans_fond;

pub struct EtatCarteRelation {
    pub etat_liste_carte : State<IdNom>,
}

impl EtatVueLocale for EtatCarteRelation {
    fn creer() -> Self {
        EtatCarteRelation{etat_liste_carte:State::new(vec![])}
    }

    fn maj(&mut self, manager:&Manager) {
        self.etat_liste_carte = State::new(manager.corpus.cartes().iter().map(|(_,c)| c.nomable()).collect());
    }

    fn actualiser(&mut self, _message:VLMessage) {}
}

#[derive(Clone, Serialize, Deserialize)]
pub struct EtatDurableCarteRelation {
    pub id_carte:Option<usize>,
    // le mode fantome n'affiche que les elements existant à l'instant selectionné
    #[serde(default)]
    pub mode_fantome : bool,
}

impl<'de> EtatDurableVueLocale<'de> for EtatDurableCarteRelation {
    fn creer() -> Self {
        Self{id_carte:None, mode_fantome:false}
    }

    fn maj(&mut self, _manager:&Manager) {}
    
    fn actualiser(&mut self, message:VLMessage) {
        if let VLMessage::CarteRelationMessage(crm) = message {
            match crm {
                CarteRelationMessage::ChoisirCarte(nomable) => self.id_carte = Some(nomable.id),
                CarteRelationMessage::ModeFantome(mf) => self.mode_fantome = mf,
            }
        }
    }

    fn evds(&self) -> EVDS {EVDS::EtatDurableCarteRelation(self.clone())}
    
    fn depuis_evds(evds:EVDS) -> Self {
        if let EVDS::EtatDurableCarteRelation(edcr) = evds {
            return edcr;
        }
        EtatDurableCarteRelation::creer()
    }
}

pub struct MoteurCarteRelation {}

impl<'de> MoteurVL<'de, EtatCarteRelation, EtatDurableCarteRelation> for MoteurCarteRelation {
    fn afficher_tete<'a>(&self, pane:widget::pane_grid::Pane, manager:&'a Manager, etat:&'a EtatCarteRelation, etat_durable:&'a EtatDurableCarteRelation) -> widget::Container<'a, Message> {
        let carte = if let Some(idc) = etat_durable.id_carte {manager.corpus.cartes().get(&idc)} else {None};
        let ref_carte = if let Some(c) = carte {Some(&c.nomable())} else {None};

            let mut ligne = Row::new();

            ligne = ligne.push(liste_deroulante(&etat.etat_liste_carte, 
                "carte...", ref_carte, 
                move |a| Message::VLMessage(pane, VLMessage::CarteRelationMessage(CarteRelationMessage::ChoisirCarte(a))))
            .width(150.0));
            ligne = ligne.push(iced::widget::space().width(10.0));

            /*ligne = ligne.push(widget::button(widget::image(
                if  etat_durable.mode_fantome {"data/icones/fantome_plein.png"}
                else {"data/icones/fantome_vide.png"}).height(25.0))
            .style(|_,_| bouton_sans_fond())
            .padding(0.0)
            .on_press(Message::VLMessage(pane, VLMessage::CarteRelationMessage(CarteRelationMessage::ModeFantome(!etat_durable.mode_fantome)))));*/
            ligne = ligne.push(bouton_icone(if  etat_durable.mode_fantome {"data/icones/fantome_plein.png"} else {"data/icones/fantome_vide.png"},
                 Message::VLMessage(pane, VLMessage::CarteRelationMessage(CarteRelationMessage::ModeFantome(!etat_durable.mode_fantome))), 
                 String::from("Masquer/Afficher les briques passives")));

            if let Some(id_carte) = etat_durable.id_carte {
                ligne = ligne.push(bouton_icone("data/icones/fleche_epaisse_blanche.png", CorpusMessage::AjouterSelectionACarte{id_carte}.en_message(), String::from("Ajouter les briques selectionnées à la carte")));
                /*ligne = ligne.push(widget::button(widget::image("data/icones/fleche_epaisse_blanche_gauche.png"))
                .style(|_,_| bouton_sans_fond())
                .padding(0.0)
                .on_press(CorpusMessage::EnleverSelectionDeLaCarte{id_carte}.en_message()));*/
                    ligne = ligne.push(bouton_icone("data/icones/fleche_epaisse_blanche_gauche.png", CorpusMessage::EnleverSelectionDeLaCarte{id_carte}.en_message(), String::from("Retirer les briques selectionnées de la carte")));


            
            }
        
         widget::container(ligne)
            
    }

    fn afficher_corps<'a>(&self, _pane:widget::pane_grid::Pane, manager:&'a Manager, etat:&'a EtatCarteRelation, etat_durable:&'a EtatDurableCarteRelation) -> widget::Container<'a, Message> {
        widget::container(widget::canvas(CarteRelationProgramme {etat_super: etat, etat_durable_super: etat_durable,manager}).width(Length::Fill).height(Length::Fill))
    }

    fn creer() -> Self {
        Self{}
    }
    
    fn vue_type(&self) -> VueType {
        VueType::CarteRelation
    }
}
/*pub fn contours(c:Color) -> canvas::Stroke {
    canvas::Stroke{width: 2.0,style: canvas::Style::Solid(Color::from_rgb(1.0, 0.0, 0.0)),..canvas::Stroke::default()}
}*/


// ici comme on est dans un canvas, y a un encapsulage supplémentaire avec un etat interne au programme
#[derive(Default)]
pub struct EtatCarteRelationProgramme {
    pub bouton_gauche_presse : bool,
    pub bouton_centre_presse : bool,
    pub ancienne_position : Option<Point>,
    /*pub ctrl_presse : bool,
    pub shift_presse : bool,*/
    pub delta_x:f32,
    pub delta_y:f32,
    // exposant de la vue
    pub zoom_exp:f32,
    pub cache:Cache,
}

pub fn vers_local(souris:&Point, etat:&EtatCarteRelationProgramme, bounds:&Rectangle) -> Point {
    //Point{x:(souris.x-bounds.width/2.0-etat.delta_x)*f32::powf(2.0, -etat.zoom_exp),y:(souris.y-bounds.height/2.0-etat.delta_y)*f32::powf(2.0, -etat.zoom_exp)}
    Point{x:-etat.delta_x+(souris.x-bounds.width/2.0)*f32::powf(2.0, -etat.zoom_exp),y:-etat.delta_y+(souris.y-bounds.height/2.0)*f32::powf(2.0, -etat.zoom_exp)}
}







// ici comme on est dans un canvas, y a un encapsulage supplémentaire
pub struct CarteRelationProgramme<'a> {
    pub manager : &'a Manager,
    pub etat_durable_super:&'a EtatDurableCarteRelation,
    pub etat_super:&'a EtatCarteRelation,
    //pub selection: &'a Vec<usize>,
}


impl<'a> canvas::Program<Message> for CarteRelationProgramme<'a> {
    type State = EtatCarteRelationProgramme;
    // fonction pour reagir aux clics
    // a redispatcher tranquillement entre plein de sous-fonction a l'occasion
    fn update(&self, etat: &mut EtatCarteRelationProgramme,event: &canvas::Event,bounds: Rectangle,cursor: mouse::Cursor) -> Option<widget::Action<Message>> {
        if let Some(id_carte) = self.etat_durable_super.id_carte {

        
            match event {
                canvas::Event::Keyboard(iced::keyboard::Event::KeyPressed {key,modified_key: _,physical_key: _,location: _,modifiers: _,text: _,repeat: _}) => {
                    // on reserve les raccourcis claviers avec ctrl aux fonctions "globales"
                    if let Some(_position) = cursor.position_in(bounds) {
                        if !self.manager.etat_clavier.ctrl_presse {
                            let touche = key.as_ref();
                            match touche {
                                Key::Character("l") => {
                                    if let Some(_position) = cursor.position_in(bounds) {
                                        return Some(widget::Action::publish(Message::CorpusMessage(CorpusMessage::CreerLienEntreBriquesSelectionnees)));
                                    }
                                },
                                Key::Character("m") => {
                                    if let Some(_position) = cursor.position_in(bounds)
                                    && let Some(id_carte) = self.etat_durable_super.id_carte {
                                        return Some(widget::Action::publish(CorpusMessage::EnleverSelectionDeLaCarte{id_carte}.en_message()));
                                    }
                                },
                                /*Key::Named(Named::Delete) => {
                                    return Some(widget::Action::publish(Message::CorpusMessage(CorpusMessage::SupprimerSelection)));
                                },*/
                                _ => {}
                            };
                        }
                    }
                    
                }
                // click gauche
                canvas::Event::Mouse(iced::mouse::Event::ButtonPressed(iced::mouse::Button::Left)) => {
                    if let Some(position) = cursor.position_in(bounds) {
                        etat.bouton_gauche_presse = true;
                        etat.ancienne_position = Some(position.clone());

                        // on regarde si on est sur une tuile
                        if let Some(cic) = self.manager.corpus.relation_carte().connexions_indirectes_de(id_carte){
                            for id_e  in cic {
                                if let Some(e) = self.manager.corpus.entite(*id_e)
                                && let Some(_modele) = self.manager.corpus.modele(e.modele_id()) 
                                && let Some((c_x, c_y)) = self.manager.corpus.position_dans_carte(*id_e, id_carte) {
                                    let largeur = largeur(e, &self.manager.corpus);
                                    let hauteur = hauteur(e, &self.manager.corpus);

                                    let cadre = Rectangle{ 
                                        x: c_x-largeur/2.0, 
                                        y: c_y-hauteur/2.0, 
                                        width: largeur, 
                                        height: hauteur };

                                    if cadre.contains(vers_local(&position,etat,&bounds)) {
                                        if self.manager.etat_clavier.shift_presse {
                                            return Some(widget::Action::publish(Message::CorpusMessage(CorpusMessage::AjouterSelectionOuDeselectionner(Identifiant::Entite(e.id())))));
                                        }else{
                                            return Some(widget::Action::publish(Message::CorpusMessage(CorpusMessage::Selectionner(Identifiant::Entite(e.id())))));
                                        }
                                    }
                                }
                            }
                        }
                        // on regarde si on est sur un lien
                        for (id_a, id_b) in self.manager.corpus.liens() {
                            let oe1 = self.manager.corpus.entite(id_a);
                            let oe2 = self.manager.corpus.entite(id_b);

                            if let Some(_e1) = oe1 && let Some(_e2) = oe2 
                            && let Some((x_e1, y_e1)) = self.manager.corpus.position_dans_carte(id_a, id_carte)
                            && let Some((x_e2, y_e2)) = self.manager.corpus.position_dans_carte(id_b, id_carte) {

                            
                                // extremités du lien
                                let pe1 = Point::new(*x_e1, *y_e1);
                                let pe2 = Point::new(*x_e2, *y_e2);

                                // point a étudier
                                let pr = vers_local(&position,etat,&bounds);
                                
                                // et la juste un peu de math (un produit scalaire rédigé de maniere un peu moisie)
                                let diag = iced::Vector{x:pe2.x-pe1.x,y:pe2.y-pe1.y};
                                let lcurs = iced::Vector{x:pr.x-pe1.x,y:pr.y-pe1.y};

                                let scal = (diag.x*lcurs.x+diag.y*lcurs.y)/(diag.x*diag.x+diag.y*diag.y);

                                let residu = diag.mul(scal).sub(lcurs);
                                let taille_residu = residu.x*residu.x + residu.y*residu.y;

                                let mut taille_tot = 0.0;
                                if let Some(l) = self.manager.corpus.lien(id_a,id_b) {taille_tot+=l.len() as f32;}
                                if let Some(l) = self.manager.corpus.lien(id_b,id_a) {taille_tot+=l.len() as f32;}

                                if scal >= 0.0 && scal <= 1.0 && taille_residu.sqrt() <= 5.0*taille_tot {
                                    if self.manager.etat_clavier.shift_presse {
                                        return Some(widget::Action::publish(Message::MessagesMultiples(vec![
                                        Message::CorpusMessage(CorpusMessage::AjouterSelectionOuDeselectionner(Identifiant::Lien(id_a, id_b))),
                                        Message::CorpusMessage(CorpusMessage::AjouterSelectionOuDeselectionner(Identifiant::Lien(id_b, id_a)))])));
                                    }
                                    else {
                                        return Some(widget::Action::publish(Message::MessagesMultiples(vec![
                                        Message::CorpusMessage(CorpusMessage::Selectionner(Identifiant::Lien(id_a, id_b))),
                                        Message::CorpusMessage(CorpusMessage::AjouterSelectionOuDeselectionner(Identifiant::Lien(id_b, id_a)))])));
                                    }
                                }
                            }
                        }
                        
                        // sinon si ctrl on crée une nouvelle entite
                        if self.manager.etat_clavier.ctrl_presse {
                            let pos_l = vers_local(&position,etat,&bounds);
                            return Some(widget::Action::publish(Message::CorpusMessage(CorpusMessage::CreerBriqueEtAjouterACarte {id_carte, x:pos_l.x, y:pos_l.y})));
                        }
                        // et sinon on deselectionne tout
                        else{
                            return Some(widget::Action::publish(Message::CorpusMessage(CorpusMessage::ToutDeselectionner)));
                        }
                        
                    }
                },
                canvas::Event::Mouse(iced::mouse::Event::ButtonPressed(iced::mouse::Button::Middle)) => {
                    etat.bouton_centre_presse = true;
                }
                canvas::Event::Mouse(iced::mouse::Event::ButtonReleased(iced::mouse::Button::Left)) => {
                    etat.bouton_gauche_presse = false;
                    etat.ancienne_position = None;
                },
                canvas::Event::Mouse(iced::mouse::Event::ButtonReleased(iced::mouse::Button::Middle)) => {
                    etat.bouton_centre_presse = false;
                    etat.ancienne_position = None;
                },
                // glissé
                canvas::Event::Mouse(iced::mouse::Event::CursorMoved{..}) => {
                    if let Some(position) = cursor.position_in(bounds) {
                        if let Some(a_pos) = etat.ancienne_position {
                            let dx = (position.x - a_pos.x)*f32::powf(2.0, -etat.zoom_exp);
                            let dy = (position.y - a_pos.y)*f32::powf(2.0, -etat.zoom_exp);

                            if etat.bouton_gauche_presse {
                                // si le premier est bien une entite/brique
                                if let Some(Identifiant::Entite(id_selec)) = self.manager.corpus.selection().premier(){

                                    // on regarde si on est sur la tuile active
                                    let e_opt = self.manager.corpus.entites().get(id_selec);

                                    if let Some(e) = e_opt && e.id() == *id_selec
                                    && let Some(_modele) = self.manager.corpus.modele(e.modele_id())
                                    && let Some((c_x, c_y)) = self.manager.corpus.position_dans_carte(*id_selec, id_carte) {
                                        
                                        let largeur = largeur(e, &self.manager.corpus);
                                        let hauteur = hauteur(e, &self.manager.corpus);

                                        let cadre = Rectangle{ 
                                        x: c_x-largeur/2.0, 
                                        y: c_y-hauteur/2.0, 
                                        width: largeur, 
                                        height: hauteur };

                                        // si l'ancienne position etait bien sur id_selec
                                        if cadre.contains(vers_local(&a_pos,etat,&bounds)) {
                                            etat.ancienne_position = Some(position.clone());

                                            return Some(widget::Action::publish(Message::CorpusMessage(CorpusMessage::DeplacerDansCarte{id_entite:*id_selec, id_carte, x:c_x+dx, y:c_y+dy}))); 
                                        }
                                    }
                                }
                            }
                            if etat.bouton_centre_presse {
                                etat.ancienne_position = Some(position.clone());
                                etat.delta_x += dx;
                                etat.delta_y += dy;
                                return Some(widget::Action::request_redraw());
                            }
                        }

                        etat.ancienne_position = Some(position.clone());
                    }
                },
                // scroll / zoom
                canvas::Event::Mouse(iced::mouse::Event::WheelScrolled{delta:iced::mouse::ScrollDelta::Lines{y,..}}) => {
                    if let Some(_) = cursor.position_in(bounds) {
                        etat.zoom_exp += y/10.0;
                        return Some(widget::Action::request_redraw());
                    }
                },
                _ => {}
            }
        }
        None
    }

    fn draw(&self, etat: &EtatCarteRelationProgramme,renderer: &Renderer,_theme: &Theme,bounds: Rectangle,_cursor: mouse::Cursor) -> Vec<canvas::Geometry> {
        // creation d'un nouveau cadre
        let mut frame = canvas::Frame::new(renderer, bounds.size());

        if let Some(id_carte) = self.etat_durable_super.id_carte {
            // fond blanc
            let peinture_fond = canvas::Fill::from(Color::from_rgb(1.0,1.0,1.0));
            frame.fill_rectangle(Point::new(0.0,0.0),bounds.size(), peinture_fond);

            
            frame.translate(iced::Vector{x:bounds.width/2.0,y:bounds.height/2.0});
            frame.scale(f32::powf(2.0,etat.zoom_exp));
            frame.translate(iced::Vector{x:etat.delta_x,y:etat.delta_y});

            // on genere les liens
            for (id_a, id_b) in self.manager.corpus.liens() {
                dessiner_lien(id_a, id_b, id_carte, &self.manager.corpus, &mut frame, self.etat_durable_super.mode_fantome);
            }
            //on genere maintenant les entites
            for (id_e,_) in self.manager.corpus.entites() {
                dessiner_entite(*id_e, id_carte, &self.manager.corpus, &mut frame, self.etat_durable_super.mode_fantome);
            }

            
        }
        else {
            // fond blanc
            let peinture_fond = canvas::Fill::from(Color::from_rgb(0.8,0.8,0.8));
            frame.fill_rectangle(Point::new(0.0,0.0),bounds.size(), peinture_fond);
        }
        // enfin on transforme en geometrie
        vec![frame.into_geometry()]
    }
}


