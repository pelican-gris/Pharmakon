use iced::widget::canvas::{self, Path};
use iced::{Color, Length, Point, Rectangle, Renderer, Theme, mouse, widget};

use crate::calculateur::donnee_calc::DonneeCalc;
use crate::corpus::corpus::Identifiant;
use crate::corpus::donnee::dcourbe::DCourbe;
use crate::corpus::donnee::dcourbe::pointcourbe::PointCourbe;
use crate::corpus::donnee::ddate::DDate;
use crate::corpus::donnee::ddonnee::DDonneeBrut;
use crate::corpus::donnee::donneebrut::DonneeBrut;
use crate::corpus::donnee::typedonnee::TypeDonnee;
use crate::corpus::registre::Registrable;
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
            champ_libre_seul("date actuelle", &manager.corpus.date_actuelle.texte(), Some(|s| Message::CorpusMessage(CorpusMessage::ChangerDateActuelle(s))), manager.corpus.date_actuelle.defini()),
            espace(),
            champ_libre_gauche("début", &manager.corpus.date_debut.texte(), Some(|s| Message::CorpusMessage(CorpusMessage::ChangerDateDebut(s))), manager.corpus.date_debut.defini(), None),
            champ_libre_droite("fin", &manager.corpus.date_fin.texte(), Some(|s| Message::CorpusMessage(CorpusMessage::ChangerDateFin(s))), manager.corpus.date_fin.defini(), None),
            espace(),
            champ_libre_gauche("pas", &manager.corpus.pas_de_temps.texte(), Some(|s| Message::CorpusMessage(CorpusMessage::ChangerValeurPas(s))), manager.corpus.date_actuelle.defini(), None),
            //champ_libre_droite("unite de pas", &manager.corpus.pas_de_temps.texte_unite(), Some(|s| Message::CorpusMessage(CorpusMessage::ChangerUnitePas(s))), manager.corpus.date_actuelle.valide(), None),

        ])
    }

    fn afficher_corps<'a>(&self, _pane:iced::widget::pane_grid::Pane, manager:&'a crate::application::supervisor::Manager, _etat:&'a EtatVide, _etat_durable:&'a EtatDurableVide) -> iced::widget::Container<'a, crate::message::message::Message> {
        let mut liste_courbes_textes = Vec::new();

        for i in manager.corpus.selection.selection() {
            match i {
                crate::corpus::corpus::Identifiant::Attribut(id_parent, id_attr) => {
                    let mut nom = Vec::new();
                     if let Identifiant::Entite(id_e) = id_parent.as_ref() 
                     && let Some(e) = manager.corpus.entite(*id_e) 
                     && let Some(ce_ref) = e.acceder_attribut(LAttributSelection::ParID(*id_attr)){
                        nom.push(manager.corpus.champ_principal_entite(e));
                        nom.push(ce_ref.clef().clone());
                        liste_courbes_textes.push(nom);
                     }

                     else if let Identifiant::EntiteDeLien(id_a, id_b, id_e) = id_parent.as_ref() 
                     && let Some(btm) = manager.corpus.relations_entre_entites().attribut(*id_a, *id_b)
                     && let Some(e) = btm.get(id_e)
                     && let Some(ce_ref) = e.acceder_attribut(LAttributSelection::ParID(*id_attr)){
                        let oe_a = manager.corpus.entite(*id_a);
                        let oe_b = manager.corpus.entite(*id_b);

                        if let Some(e_a) = oe_a && let Some(e_b) = oe_b {
                            nom.push(manager.corpus.champ_principal_entite(e_a)+" - "+&manager.corpus.champ_principal_entite(e_b));
                        }
                        nom.push(ce_ref.clef().clone());
                        liste_courbes_textes.push(nom);
                     }
                },
                _ => {}
            }
        }

        let mut liste_courbes = widget::Column::new().spacing(10.0);

        let mut index_couleur = 0;
        for ct in liste_courbes_textes {
            let mut ligne = widget::Row::new().width(Length::Shrink);
            ligne = ligne.push(widget::text("■  ").width(Length::Shrink).color(styles::COULEUR_COURBES[index_couleur%styles::COULEUR_COURBES.len()]));
            let mut idx = 0;
            for a in ct {
                if idx > 0 {
                    ligne = ligne.push(icone("data/icones/fleche.png").width(Length::Shrink));
                }
                ligne = ligne.push(texte(a, false).width(Length::Shrink));
                idx+=1;
            }
            liste_courbes = liste_courbes.push(ligne);
            index_couleur+=1;
        }
        widget::container(
            widget::row![
                widget::container(liste_courbes)
                .width(Length::FillPortion(1))
                .height(Length::Fill)
                .padding(5.0)
                .style(|_theme| iced::widget::container::background(Color::WHITE)),
                widget::canvas(GrapheProgramme {manager}).width(Length::Fill).height(Length::Fill).width(Length::FillPortion(3))
            ].spacing(1.0)
        )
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

    fn draw(&self, _etat: &EtatGrapheProgamme,renderer: &Renderer,_theme: &Theme,bounds: Rectangle,_cursor: mouse::Cursor) -> Vec<canvas::Geometry> {
        let mut frame = canvas::Frame::new(renderer, bounds.size());
        let peinture_fond = canvas::Fill::from(Color::from_rgb(1.0,1.0,1.0));
        frame.fill_rectangle(Point::new(0.0,0.0),bounds.size(), peinture_fond);

        let gris = canvas::Stroke{
                            width: 1.0,
                            style: canvas::Style::Solid(styles::GRIS_CLAIR),
                            ..canvas::Stroke::default()};
        
        frame.stroke(&Path::line(Point{x:0.0,y:bounds.height/2.0},Point{x:bounds.width,y:bounds.height/2.0}), gris);

        let _dec = 0.0;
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
                        ceo = Some(ce_ref);
                     }


                    if let Some(ce) = ceo{
                        let couleur = canvas::Stroke{
                            width: 1.0,
                            style: canvas::Style::Solid(styles::COULEUR_COURBES[index_couleur%styles::COULEUR_COURBES.len()]),
                            ..canvas::Stroke::default()};
                        
                        if let Some(t_debut_d) = self.manager.corpus.date_debut.contenu()
                        && let Some(t_fin_d) = self.manager.corpus.date_fin.contenu() {
                            let t_debut = t_debut_d.en_nombre();
                            let t_fin = t_fin_d.en_nombre();
                            let mut chemin = Vec::new();

                            match ce.valeur().type_donnee() {

                                TypeDonnee::Nombre => {
                                    if let Some(DonneeBrut::Nombre(dnombre)) = ce.valeur().contenu() {
                                        let v = dnombre.valeur();
                                            /*let chemin =  canvas::Path::line(
                                                Point{x:0.0, y:bounds.height/2.0 - etat.zoom() * v - etat.scroll_vert},
                                                Point{x:bounds.width, y:bounds.height/2.0 - etat.zoom() * v - etat.scroll_vert});
                                            frame.stroke(&chemin, couleur);*/
                                        chemin.push((t_debut_d.clone(), v));
                                        chemin.push((t_fin_d.clone(), v));
                                    }
                                    
                                },
                                TypeDonnee::Courbe => {
                                    let mut dcourbe = DCourbe::creer();

                                    if let Some(DonneeBrut::Courbe(dcourbe_l)) = ce.valeur().contenu() {
                                        dcourbe = dcourbe_l.clone();
                                    }

                                    if !ce.valeur().defini()
                                    && let Some (ref_cal) = ce.ref_calc() {
                                        if let Some(DonneeCalc::Simple(_, db)) = self.manager.calc.acceder(ref_cal) 
                                        && let Some(DonneeBrut::Courbe(dc)) = db.contenu(){
                                            dcourbe = dc.clone();
                                        }
                                    }

                                    let mut o_precedent: Option<&PointCourbe> = None;
                                    for (_, ids) in dcourbe.ordre() {
                                        if let Some(id) = ids.get(0)
                                        && let Some(point_courbe) = dcourbe.enregistrement().get(id) {
                                            if let Some(precedent) = o_precedent {
                                                if let Some(pcd) = point_courbe.date.contenu().clone()
                                                && let Some(prd) = precedent.date.contenu().clone()
                                                && let Some(prv) = precedent.valeur.contenu().clone()
                                                && let Some(pcv) = point_courbe.valeur.contenu().clone() {
                                                    match precedent.interpolation {
                                                    
                                                        crate::corpus::donnee::dcourbe::Interpolation::Constant => {
                                                            
                                                                chemin.push((pcd.clone(), prv.valeur()));
                                                                chemin.push((pcd.clone(), pcv.valeur()));
                                                            
                                                            
                                                            //let chemin =  canvas::Path::line(Point{x:x1, y:y1}, Point{x:x1, y:y2});
                                                            //frame.stroke(&chemin, couleur);
                                                            //frame.fill_rectangle(Point{x:x1-2.0,y:y1-2.0}, Size { width: 4.0, height: 4.0 }, styles::BLEU_ROI);
                                                        },
                                                        crate::corpus::donnee::dcourbe::Interpolation::Lineaire => {
                                                            chemin.push((pcd.clone(), pcv.valeur()));
                                                        },
                                                        crate::corpus::donnee::dcourbe::Interpolation::Pente => {
                                                            chemin.push((pcd.clone(), prv.valeur() + precedent.pente * (pcd.clone().en_nombre() - prd.en_nombre()) as f32));
                                                            chemin.push((pcd.clone(), pcv.valeur()));

                                                            //let x3 = x1 + pente * (point_courbe.timestamp - precedent.timestamp) as f32;
                                                            //let chemin =  canvas::Path::line(Point{x:x1, y:y1}, Point{x:x3, y:y2});
                                                            //frame.stroke(&chemin, couleur);
                                                            //frame.fill_rectangle(Point{x:x1-2.0,y:y1-2.0}, Size { width: 4.0, height: 4.0 }, styles::BLEU_ROI);
                                                        },
                                                    }
                                                }
                                                
                                            }
                                            else{
                                                if let Some(pcd) = point_courbe.date.contenu()
                                                && let Some(pcv) = point_courbe.valeur.contenu() {
                                                    chemin.push((pcd.clone(), pcv.valeur()));
                                                }
                                            }
                                            o_precedent = Some(point_courbe);
                                        }
                                    }
                                },
                                _ => {},
                            }

                            let mut old_p: Option<(DDate, f32)> = None;

                            let v_max = chemin.iter().map(|(_,v)| *v).fold(f32::MIN, |a,b| a.max(b));
                            let v_min = chemin.iter().map(|(_,v)| *v).fold(f32::MAX, |a,b| a.min(b));

                            let mut echelle =bounds.height*0.8/ (v_max-v_min);

                            if echelle.is_infinite() {
                                echelle = 1.0;
                            }

                            let mediane: f32 = (v_min + v_max)/2.0;
                            
                            for p in chemin {
                                if let Some((ante_x_d, ante_y)) = old_p {
                                    let ante_x = ante_x_d.en_nombre();

                                    let (px_d,py) = p.clone();
                                    let px = px_d.en_nombre();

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
                                old_p = Some(p.clone());
                            }
                        }
                    }

                    index_couleur+=1;
                },
                _ => {}
            }


            
        }

        if let Some(t_debut_d) = self.manager.corpus.date_debut.contenu()
        && let Some(t_fin_d) = self.manager.corpus.date_fin.contenu()
        && let Some(d_d) = self.manager.corpus.date_actuelle.contenu(){
            let t_debut = t_debut_d.en_nombre();
            let t_fin = t_fin_d.en_nombre();
            let d = d_d.en_nombre();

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
                        if let Some(t_0_d) = self.manager.corpus.date_debut.contenu()
                        && let Some(t_f_d) = self.manager.corpus.date_fin.contenu() {
                            let t_0 = t_0_d.en_nombre();
                            let t_f = t_f_d.en_nombre();

                            if t_0 < t_f {
                                let ddate = DDate::depuis_nombre(t_0+((t_f-t_0) as f32*proportion) as i64);
                                return Some(widget::Action::publish(Message::CorpusMessage(CorpusMessage::ChangerDateActuelle(ddate.synthese(None).clone()))));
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
                        if let Some(t_0_d) = self.manager.corpus.date_debut.contenu()
                        && let Some(t_f_d) = self.manager.corpus.date_fin.contenu() {
                            let t_0 = t_0_d.en_nombre();
                            let t_f = t_f_d.en_nombre();
                            if t_0 < t_f {
                                let ddate = DDate::depuis_nombre(t_0+((t_f-t_0) as f32*proportion) as i64);
                                return Some(widget::Action::publish(Message::CorpusMessage(CorpusMessage::ChangerDateActuelle(ddate.synthese(None).clone()))));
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