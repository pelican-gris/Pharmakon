use iced::widget::canvas;
use iced::{Color, Point, Rectangle, Size};
use iced::border::Radius;
use iced::advanced::image::{Image};

use std::ops::{Add,Mul};
//use std::fmt;

use crate::corpus::corpus::{Corpus, Identifiant};
use crate::corpus::entite::Entite;


pub fn dessiner_lien(id_a:usize, id_b:usize, id_carte:usize, corpus:&Corpus, frame:&mut canvas::Frame, mode_fantome:bool) {
    let oe1 = corpus.entite(id_a);
    let oe2 = corpus.entite(id_b);

    let oes = corpus.lien(id_a, id_b);

    let est_selection = corpus.selection().contient(&Identifiant::Lien(id_a, id_b));
    
    if let Some(es) = oes && let Some(e1) = oe1 && let Some(e2) = oe2 {
        // on n'affiche pas les liens en mode fantome (mais on laisse l'espace)
        if /*let Some(m1) = corpus.modele(e1.modele_id())
        && let Some(m2) = corpus.modele(e2.modele_id())
        && (*/!mode_fantome
        || (corpus.vivant_a_linstant(e1, &corpus.date_actuelle.contenu()) 
        && corpus.vivant_a_linstant(e2, &corpus.date_actuelle.contenu()))/* )*/ {
            // pour laisser de la place pour le sens inverse
            let ecart_autre = match corpus.lien(id_b, id_a) {
                Some(btm) => btm.len() as f32,
                None => 0.0,
            };

            // ca fonctionne toujours bien car "en sen inverse" donc 
            let mut ecart = -(es.len() as f32 -1.0 + ecart_autre)/2.0 + ecart_autre;
            
            
            // les centres "reels" (ensuite on decale en fonction du nombre de lien !)
            let oc1_r = corpus.position_dans_carte(e1.id(), id_carte);
            let oc2_r = corpus.position_dans_carte(e2.id(), id_carte);

            if let Some(ac1_r) = oc1_r && let Some(ac2_r) = oc2_r {
                let c1_r = Point::new(ac1_r.0, ac1_r.1);
                let c2_r = Point::new(ac2_r.0, ac2_r.1);

                // le vecteur normalisé (pour la fleche et "ecarter")
                let vecteur = iced::Vector{x:c2_r.x-c1_r.x,y:c2_r.y-c1_r.y};
                // petit risque de division par zero, on trouve un subterfuge
                let mut vect_norm = vecteur.mul(1.0/((vecteur.x*vecteur.x+vecteur.y*vecteur.y).sqrt()));
                if (vecteur.x*vecteur.x+vecteur.y*vecteur.y) == 0.0 {
                    vect_norm =iced::Vector{x:1.0,y:0.0};
                }
                let vect_orth = iced::Vector{x:-vect_norm.y, y:vect_norm.x};

                // tous les sous liens
                for (_id_e, e) in es {
                    let om = corpus.modele(e.modele_id());

                    if let Some(modele) = om {
                        let mut peinture_contours = canvas::Stroke{width: 2.0,style: canvas::Style::Solid(modele.couleur()),..canvas::Stroke::default()};
                    
                        if est_selection {
                            peinture_contours = canvas::Stroke{width: 4.0,style: canvas::Style::Solid(modele.couleur()),..canvas::Stroke::default()};
                        }

                        // les centres
                        let c1 = c1_r-vect_orth*10.0*ecart;
                        let c2 = c2_r-vect_orth*10.0*ecart;

                        let ligne = canvas::Path::line(c1.clone(),c2.clone());

                        // petite fleche au centre
                        let centre = Point{x:(c1.x+c2.x)/2.0,y:(c1.y+c2.y)/2.0};

                        let fleche = canvas::Path::new(|b_fleche| {
                            b_fleche.move_to(centre.add(vect_orth.mul(5.0)));
                            b_fleche.line_to(centre.add(vect_norm.mul(5.0)));
                            b_fleche.line_to(centre.add(vect_orth.mul(-5.0)));
                        });

                        frame.stroke(&ligne, peinture_contours);
                        frame.stroke(&fleche, peinture_contours);
                        
                        ecart+=1.0;
                    }
                    
                }
            }
        }
    }
    
    
}

pub fn largeur(e:&Entite, corpus:&Corpus) -> f32 {
    let texte_principal = corpus.champ_principal_entite(e);
    let texte_secondaire = corpus.champ_secondaire_entite(e);
    let largeur_texte = ((20*texte_principal.len()).max(15*texte_secondaire.len()) as f32)*0.6;
    60.0 + largeur_texte
}

pub fn hauteur(_e:&Entite, _corpus:&Corpus) -> f32 {
    55.0
}

// a refactorer severe !
pub fn dessiner_entite(id_e:usize, id_carte:usize, corpus:&Corpus, frame:&mut canvas::Frame, mode_fantome:bool) {
    let oe = corpus.entite(id_e);
    if let Some(e) = oe {
        let om = corpus.modele(e.modele_id());

        if let Some(modele) = om {
            if !mode_fantome 
            || corpus.vivant_a_linstant(e, corpus.date_actuelle.contenu()) {
                let est_selection = corpus.selection().contient(&Identifiant::Entite(id_e));

                let texte_principal = corpus.champ_principal_entite(e);
                let texte_secondaire = corpus.champ_secondaire_entite(e);

                let largeur = largeur(e, corpus);
                let hauteur = hauteur(e, corpus);

                if let Some((pos_x, pos_y)) = corpus.position_dans_carte(id_e, id_carte) {
                    // on dessine les contours
                    let coin_x = *pos_x-largeur/2.0;
                    let coin_y = *pos_y-hauteur/2.0;

                    let contours = canvas::Path::rounded_rectangle(
                        Point::new(coin_x, coin_y), 
                        Size::new(largeur, hauteur), Radius::new(5.0));

                    let mut peinture_contours = canvas::Stroke{width: 2.0,style: canvas::Style::Solid(modele.couleur()),..canvas::Stroke::default()};
                    
                    if est_selection {
                        peinture_contours = canvas::Stroke{width: 4.0,style: canvas::Style::Solid(modele.couleur()),..canvas::Stroke::default()};
                    }
                    
                    let peinture_fond = canvas::Fill::from(Color::from_rgba(1.0,1.0,1.0,1.0));

                    frame.fill(&contours, peinture_fond);
                    frame.stroke(&contours, peinture_contours);

                    //on dessine l'image
                    if let Some(image_handle) = &modele.icone() {
                        frame.draw_image(Rectangle {
                            x:coin_x+10.0,
                            y:coin_y+10.0,
                            width:35.0,
                            height:35.0},Image::new(image_handle));
                    }
                    // on ecrit les titres
                    frame.fill_text(canvas::Text {
                        content: texte_principal,
                        position: Point { x: coin_x+50.0, y:coin_y+5.0 }, 
                        size: iced::Pixels(20.0),
                        font: iced::Font::MONOSPACE,
                        ..canvas::Text::default()});
                    
                    

                    frame.fill_text(canvas::Text {
                        content: texte_secondaire,
                        position: Point { x: coin_x+50.0, y:coin_y+30.0 }, 
                        size: iced::Pixels(15.0),
                        font:iced::Font{
                            weight: iced::font::Weight::Bold,
                            ..iced::Font::MONOSPACE
                        },
                        ..canvas::Text::default()});
                }
            }
        }
    }
}