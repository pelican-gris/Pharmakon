use iced::widget::*;
use iced::Color;

use crate::application::supervisor::Manager;
use crate::corpus::corpus::Identifiant;
use crate::interface::vue_locale::*;
//use crate::interface::vue_globale::Affichable;
use crate::message::message::*;
use crate::projet::elements_graphiques::*
;


#[derive(Clone)]
pub struct EtatOutliner {
    pub champ_recherche:String,
}

impl EtatVueLocale for EtatOutliner {
    fn creer() -> Self {
        Self{champ_recherche:String::new()}
    }

    fn maj(&mut self, _manager:&Manager) {}

    fn actualiser(&mut self, gm:VLMessage) {
        match gm {
            VLMessage::OutlinerMessage(message) => {
                match message {
                    OutlinerMessage::ModifierRecherche(texte) => {
                        self.champ_recherche = texte;
                    },
                }
            }
            _=> {}
        }
    }
}


pub struct MoteurOutliner {}

impl<'de> MoteurVL<'de, EtatOutliner, EtatDurableVide> for MoteurOutliner {
    fn afficher_tete<'a>(&self, _pane:pane_grid::Pane, _manager:&'a Manager, _etat:&'a EtatOutliner, _etat_durable:&'a EtatDurableVide) -> Container<'a, Message> {
        iced::widget::container(space())
    }

    fn afficher_corps<'a>(&self, pane:pane_grid::Pane, manager:&'a Manager, etat:&'a EtatOutliner, _etat_durable:&'a EtatDurableVide) -> Container<'a, Message> {
        let mut colonne = Column::new().spacing(5.0);

        /*colonne = colonne.push(row![image("data/icones/modele.png").height(25.0),
        text("Modeles").font(iced::Font { weight: iced::font::Weight::Bold, ..Default::default() }),
        space().width(Length::Fill),
        button(image("data/icones/plus.png"))
        .on_press(Message::CorpusMessage(CorpusMessage::CreerModele))
        .style(|_,_| bouton_sans_fond()).height(25.0).padding(0.0),
        space().width(10)]
        .align_y(iced::Alignment::Center));*/
        colonne = colonne.push(titre_avec_bouton_icone(
            Some("data/icones/modele.png"), 
            "Modèles",
            "data/icones/plus.png", 
            Message::CorpusMessage(CorpusMessage::CreerModele), String::from("Ajouter un modèle")));


        for (id_m,m) in manager.corpus.modeles() {
            let nom = m.nom();
            let action = if manager.etat_clavier.shift_presse {
                        Message::CorpusMessage(CorpusMessage::AjouterSelectionOuDeselectionner(Identifiant::Modele(*id_m)))}
                        else {Message::CorpusMessage(CorpusMessage::Selectionner(Identifiant::Modele(*id_m)))};
            let selectionne = manager.corpus.selection().contient(&Identifiant::Modele(*id_m));

            if nom.to_lowercase().contains(&etat.champ_recherche.to_lowercase()){
                /*colonne = colonne.push(button(row![
                space().width(10.0),
                image("data/icones/fleche.png").height(25.0),
                text(nom).font(iced::Font { weight: if manager.corpus.selection().contient(&Identifiant::Modele(*id_m)) {iced::font::Weight::Bold} else {iced::font::Weight::Normal}, ..Default::default() })])
                .on_press(
                    if manager.etat_clavier.shift_presse {
                        Message::CorpusMessage(CorpusMessage::AjouterSelection(Identifiant::Modele(*id_m)))
                    }
                    else {
                        Message::CorpusMessage(CorpusMessage::Selectionner(Identifiant::Modele(*id_m)))
                    })
                .style(|_,_| bouton_sans_fond()));*/
                colonne = colonne.push(ligne_selectionnable(Some(action), iced::widget::row![
                    texte(nom.clone(), selectionne)
                ], manager.corpus.selection.contient(&&Identifiant::Modele(*id_m))));
            }
        }

        colonne = colonne.push(space().height(10.0));
        /*colonne = colonne.push(row![image("data/icones/entite.png").height(25.0),
        text("Entités").font(iced::Font { weight: iced::font::Weight::Bold, ..Default::default() }),
        button(image("data/icones/plus.png"))
        .on_press(Message::CorpusMessage(CorpusMessage::CreerBrique))
        .style(|_,_| bouton_sans_fond()).height(25.0).padding(0.0),
        space().width(10)]
        .align_y(iced::Alignment::Center));*/
        colonne = colonne.push(titre_avec_bouton_icone(
            Some("data/icones/entite.png"), 
            "Entités",
            "data/icones/plus.png", 
            Message::CorpusMessage(CorpusMessage::CreerBrique), String::from("Ajouter une brique")));

        for (id_e,e) in manager.corpus.entites() {
            //if let Some(modele) = manager.corpus.modele(e.modele_id()) {
                let nom = manager.corpus.entite_en_texte(e);
                let selectionne = manager.corpus.selection().contient(&Identifiant::Entite(*id_e));
                let action = if manager.etat_clavier.shift_presse {
                                Message::CorpusMessage(CorpusMessage::AjouterSelectionOuDeselectionner(Identifiant::Entite(*id_e)))}
                            else {Message::CorpusMessage(CorpusMessage::Selectionner(Identifiant::Entite(*id_e)))};
                if nom.to_lowercase().contains(&etat.champ_recherche.to_lowercase()){
                    /*colonne = colonne.push(button(row![
                        space().width(10.0),
                        image("data/icones/fleche.png").height(25.0),
                        text(nom)
                        .wrapping(text::Wrapping::None)
                        .font(iced::Font { weight: if manager.corpus.selection().contient(&Identifiant::Entite(*id_e)) {iced::font::Weight::Bold} else {iced::font::Weight::Normal}, ..Default::default() })])
                        .width(iced::Length::Fill)
                        .on_press(
                            if manager.etat_clavier.shift_presse {
                                Message::CorpusMessage(CorpusMessage::AjouterSelection(Identifiant::Entite(*id_e)))
                            }
                            else {
                                Message::CorpusMessage(CorpusMessage::Selectionner(Identifiant::Entite(*id_e)))
                            })
                        .style(|_,_| bouton_sans_fond()));*/
                    colonne = colonne.push(ligne_selectionnable(Some(action), iced::widget::row![
                        texte(nom, selectionne)
                        ], manager.corpus.selection.contient(&Identifiant::Entite(*id_e))));
                }
            //}
        }

        colonne = colonne.push(space().height(10.0));
        /*colonne = colonne.push(row![image("data/icones/lien.png").height(25.0),
        text("Liens").font(iced::Font { weight: iced::font::Weight::Bold, ..Default::default() }),
        space().width(Length::Fill),
        button(image("data/icones/plus.png"))
        .on_press(Message::CorpusMessage(CorpusMessage::CreerLienEntreBriquesSelectionnees))
        .style(|_,_| bouton_sans_fond()).height(25.0).padding(0.0),
        space().width(10)]
        .align_y(iced::Alignment::Center));*/

        colonne = colonne.push(titre_avec_bouton_icone(
            Some("data/icones/lien.png"), 
            "Liens",
            "data/icones/plus.png", 
            Message::CorpusMessage(CorpusMessage::CreerLienEntreBriquesSelectionnees), String::from("Créer un lien entre les briques selectionnnées")));

        for (id_a,id_b) in manager.corpus.liens() {
            let oe_a = manager.corpus.entite(id_a);
            let oe_b = manager.corpus.entite(id_b);

            if let Some(e_a) = oe_a && let Some(e_b) = oe_b 
            /*&& let Some(modele_a) = manager.corpus.modele(e_a.modele_id()) 
            && let Some(modele_b) = manager.corpus.modele(e_b.modele_id())*/ {
                //let nom = modele_a.champ_principal(e_a)+&" - "+&modele_b.champ_principal(e_b)/*+&" ("+&manager.corpus.modele(l.modele_id()).nom()+&")"*/;
                let nom = manager.corpus.champ_principal_entite(e_a)+" - "+&manager.corpus.champ_principal_entite(e_b);
                let selectionne = manager.corpus.selection().contient(&Identifiant::Lien(id_a, id_b));
                let action = if manager.etat_clavier.shift_presse {
                                Message::CorpusMessage(CorpusMessage::AjouterSelectionOuDeselectionner(Identifiant::Lien(id_a, id_b)))}
                            else {Message::CorpusMessage(CorpusMessage::Selectionner(Identifiant::Lien(id_a, id_b)))};
                if nom.to_lowercase().contains(&etat.champ_recherche.to_lowercase()){
                    /*colonne = colonne.push(button(row![
                        space().width(10.0),
                        image("data/icones/fleche.png").height(25.0),
                        text(nom)
                        .wrapping(text::Wrapping::None)
                        .font(iced::Font { weight: if manager.corpus.selection().contient(&Identifiant::Lien(id_a, id_b)) {iced::font::Weight::Bold} else {iced::font::Weight::Normal}, ..Default::default() })])
                        .width(iced::Length::Fill)
                        .on_press(
                            if manager.etat_clavier.shift_presse {
                                Message::CorpusMessage(CorpusMessage::AjouterSelection(Identifiant::Lien(id_a, id_b)))
                            }
                            else {
                                Message::CorpusMessage(CorpusMessage::Selectionner(Identifiant::Lien(id_a, id_b)))
                            })
                        .style(|_,_| bouton_sans_fond()));*/
                    colonne = colonne.push(ligne_selectionnable(Some(action), iced::widget::row![
                        texte(nom, selectionne)
                        ], manager.corpus.selection.contient(&Identifiant::Lien(id_a, id_b))));
                }
            }
        }

        /*colonne = colonne.push(row![image("data/icones/carte.png").height(25.0),
        text("Cartes").font(iced::Font { weight: iced::font::Weight::Bold, ..Default::default() }),
        space().width(Length::Fill),
        button(image("data/icones/plus.png"))
        .on_press(Message::CorpusMessage(CorpusMessage::CreerCarte))
        .style(|_,_| bouton_sans_fond()).height(25.0).padding(0.0),
        space().width(10)]
        .align_y(iced::Alignment::Center));*/
        colonne = colonne.push(titre_avec_bouton_icone(
            Some("data/icones/carte.png"), 
            "Cartes",
            "data/icones/plus.png", 
            Message::CorpusMessage(CorpusMessage::CreerCarte), String::from("Ajouter une carte relationnelle")));

        for (id_c,c) in manager.corpus.cartes() {
            let nom = c.nom();
            let selectionne = manager.corpus.selection().contient(&Identifiant::Carte(*id_c));
            let action = if manager.etat_clavier.shift_presse {
                                Message::CorpusMessage(CorpusMessage::AjouterSelectionOuDeselectionner(Identifiant::Carte(*id_c)))}
                            else {Message::CorpusMessage(CorpusMessage::Selectionner(Identifiant::Carte(*id_c)))};
            if nom.to_lowercase().contains(&etat.champ_recherche.to_lowercase()){
                /*colonne = colonne.push(button(row![
                    space().width(10.0),
                    image("data/icones/fleche.png").height(25.0),
                    text(nom)
                    .wrapping(text::Wrapping::None)
                    .font(iced::Font { weight: if manager.corpus.selection().contient(&Identifiant::Carte(*id_c)) {iced::font::Weight::Bold} else {iced::font::Weight::Normal}, ..Default::default() })])
                    .width(iced::Length::Fill)
                    .on_press(
                            if manager.etat_clavier.shift_presse {
                                Message::CorpusMessage(CorpusMessage::AjouterSelection(Identifiant::Carte(*id_c)))
                            }
                            else {
                                Message::CorpusMessage(CorpusMessage::Selectionner(Identifiant::Carte(*id_c)))
                            })
                    .style(|_,_| bouton_sans_fond()));*/
                colonne = colonne.push(ligne_selectionnable(Some(action), iced::widget::row![
                        texte(nom.clone(), selectionne)
                        ], manager.corpus.selection.contient(&Identifiant::Carte(*id_c))));
            }
        }

        /*colonne = colonne.push(row![image("data/icones/bdd.png").height(25.0),
        text("Sources").font(iced::Font { weight: iced::font::Weight::Bold, ..Default::default() })]);*/
        colonne = colonne.push(titre(
            Some("data/icones/bdd.png"), 
            "Sources"));

        container(iced::widget::column![
            row![/*text_input("recherche...", &etat.champ_recherche).on_input(move |a| Message::VLMessage(pane, VLMessage::OutlinerMessage(OutlinerMessage::ModifierRecherche(a)))),
            button(image("data/icones/croix.png").height(25.0))
            .style(|_,_| bouton_sans_fond())
            .on_press(Message::VLMessage(pane, VLMessage::OutlinerMessage( OutlinerMessage::ModifierRecherche(String::new()))))*/
            champ_libre_seul("recherche...", &etat.champ_recherche, Some(move |a| Message::VLMessage(pane, VLMessage::OutlinerMessage(OutlinerMessage::ModifierRecherche(a)))), true),
            bouton_icone("data/icones/croix.png", Message::VLMessage(pane, VLMessage::OutlinerMessage( OutlinerMessage::ModifierRecherche(String::new()))), String::from("Effacer la recherche")),
            space().width(10.0)],
            scrollable(colonne)])
        .width(iced::Length::Fill)
        .height(iced::Length::Fill)
        .padding(5.0)
        .style(|_theme| iced::widget::container::background(Color::from_rgb(1.0,1.0,1.0)))
        
    }

    fn creer() -> Self {
        Self{}
    }
    
    fn vue_type(&self) -> VueType {
        VueType::Outliner
    }
}

/*#[derive(Clone)]
pub struct Outliner {
    etat_outliner:EtatOutliner,
}

impl Outliner {
    pub fn creer() -> Self {
        Self{etat_outliner:EtatOutliner::creer()}
    }

    pub fn actualiser(&mut self, message:OutlinerMessage) {
        match message {
            OutlinerMessage::ModifierRecherche(texte) => {
                self.etat_outliner.champ_recherche = texte;
            },
        }
    }
}*/

/*impl<'a> Outliner {
    pub fn afficher_corps(&self, pane:iced::widget::pane_grid::Pane, manager:&Manager) -> iced::widget::Container<'a, Message> {
        let mut colonne = Column::new();

    colonne = colonne.push(row![image("data/icones/modele.png").height(25.0),
    text("Modeles").font(iced::Font { weight: iced::font::Weight::Bold, ..Default::default() }),
    space().width(Length::Fill),
    button(image("data/icones/plus.png")).style(|_,_| bouton_sans_fond()).height(25.0).padding(0.0)]
    .align_y(iced::Alignment::Center));

    for (id_m,m) in manager.corpus.modeles() {
        let nom = m.nom();
        if nom.to_lowercase().contains(&self.etat_outliner.champ_recherche.to_lowercase()){
            colonne = colonne.push(button(row![
            space().width(10.0),
            image("data/icones/fleche.png").height(25.0),
            text(nom).font(iced::Font { weight: if manager.corpus.selection().contient(id_m) {iced::font::Weight::Bold} else {iced::font::Weight::Normal}, ..Default::default() })])
            .on_press(Message::CorpusMessage(CorpusMessage::Selectionner(*id_m)))
            .style(|_,_| bouton_sans_fond()));
        }
    }

    colonne = colonne.push(space().height(10.0));
    colonne = colonne.push(row![image("data/icones/entite.png").height(25.0),
    text("Entités").font(iced::Font { weight: iced::font::Weight::Bold, ..Default::default() })]);

    for (id_e,e) in manager.corpus.entites() {
        let nom = manager.corpus.modele(e.modele_id()).en_texte(e);
        if nom.to_lowercase().contains(&self.etat_outliner.champ_recherche.to_lowercase()){
            colonne = colonne.push(button(row![
                space().width(10.0),
                image("data/icones/fleche.png").height(25.0),
                text(nom)
                .wrapping(text::Wrapping::None)
                .font(iced::Font { weight: if manager.corpus.selection().contient(id_e) {iced::font::Weight::Bold} else {iced::font::Weight::Normal}, ..Default::default() })])
                .width(iced::Length::Fill)
                .on_press(Message::CorpusMessage(CorpusMessage::Selectionner(*id_e)))
                .style(|_,_| bouton_sans_fond()));
        }
    }

    colonne = colonne.push(space().height(10.0));
    colonne = colonne.push(row![image("data/icones/lien.png").height(25.0),
    text("Liens").font(iced::Font { weight: iced::font::Weight::Bold, ..Default::default() })]);

    for (id_l,l) in manager.corpus.liens() {
        let e_a = manager.corpus.entite(l.entite_a());
        let e_b = manager.corpus.entite(l.entite_b());

        let nom = manager.corpus.modele(e_a.modele_id()).champ_principal(e_a)+&" - "+&manager.corpus.modele(e_b.modele_id()).champ_principal(e_b)+&" ("+&manager.corpus.modele(l.modele_id()).nom()+&")";
        
        if nom.to_lowercase().contains(&self.etat_outliner.champ_recherche.to_lowercase()){
            colonne = colonne.push(button(row![
                space().width(10.0),
                image("data/icones/fleche.png").height(25.0),
                text(nom)
                .wrapping(text::Wrapping::None)
                .font(iced::Font { weight: if manager.corpus.selection().contient(id_l) {iced::font::Weight::Bold} else {iced::font::Weight::Normal}, ..Default::default() })])
                .width(iced::Length::Fill)
                .on_press(Message::CorpusMessage(CorpusMessage::Selectionner(*id_l)))
                .style(|_,_| bouton_sans_fond()));
        }
    }

    colonne = colonne.push(row![image("data/icones/carte.png").height(25.0),
    text("Cartes").font(iced::Font { weight: iced::font::Weight::Bold, ..Default::default() })]);

    colonne = colonne.push(row![image("data/icones/bdd.png").height(25.0),
    text("Sources").font(iced::Font { weight: iced::font::Weight::Bold, ..Default::default() })]);

    container(iced::widget::column![
        row![text_input("recherche...", &self.etat_outliner.champ_recherche).on_input(move |a| Message::OutlinerMessage(pane,OutlinerMessage::ModifierRecherche(a))),
        button(image("data/icones/croix.png").height(25.0))
        .style(|_,_| bouton_sans_fond())
        .on_press(Message::OutlinerMessage(pane, OutlinerMessage::ModifierRecherche(String::new())))],
        scrollable(colonne)])
    .width(iced::Length::Fill)
    .padding(5.0)
    .style(|_theme| iced::widget::container::background(Color::from_rgb(1.0,1.0,1.0)))
    }
}*/


/*pub fn afficher_outliner<'a>(pane:pane_grid::Pane, etat:&EtatOutliner,manager:&'a Manager) -> iced::widget::Container<'a, Message> {
    
}*/