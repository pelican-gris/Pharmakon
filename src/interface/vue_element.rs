use crate::application::supervisor::Manager;
use crate::corpus::corpus::{IdNom, Identifiant, Nomable, ONomable};
use crate::corpus::donnee::dcourbe::Interpolation;
use crate::corpus::donnee::ddonnee::DDonnee;
use crate::corpus::entite::Entite;
use crate::corpus::registre::Registrable;
use crate::corpus::donnee::{self, TypeDonnee, dcourbe};
use crate::interface::vue_locale::*;
use crate::interface::widget::affichable;
//use crate::message::message::CorpusMessage::EntiteMessage;
//use crate::interface::vue_globale::Affichable;
use crate::message::message::*;
use crate::corpus::modele::*;
use crate::projet::styles::*;
use crate::projet::elements_graphiques::*;

use iced::{Length, Color};
use iced::widget::combo_box::State;
use iced::widget::pane_grid;


/*#[derive(Clone)]
pub struct VueDetaillee {
    pub etat_vue_detaillee:EtatVueElement,
}

impl VueDetaillee {
    pub fn creer(manager: &Manager) -> Self {
        Self{etat_vue_detaillee:EtatVueElement::creer(manager)}
    }

    pub fn actualiser(&mut self, message:VueElementMessage) {
        match message {
            VueElementMessage::AfficherSourceAttribut { id_entite, id_attribut } => {
                if self.etat_vue_detaillee.attributs_detailles.contains(&(id_entite, id_attribut)) {
                    self.etat_vue_detaillee.attributs_detailles.retain(|u| *u!=(id_entite, id_attribut));
                }
                else {
                    self.etat_vue_detaillee.attributs_detailles.push((id_entite, id_attribut));
                }
            },
        }
    }

    pub fn maj(&mut self, manager:&Manager){
        self.etat_vue_detaillee = self.etat_vue_detaillee.maj(&manager.corpus);
    }
}
*/
#[derive(Clone)]
pub struct EtatVueElement {
    pub etat_liste_modele_entites : State<IdNom>,
    pub etat_liste_modele_liens : State<IdNom>,
    pub etat_liste_type_modele : State<TypeModele>,
    pub etat_liste_type_donnee : State<TypeDonnee>,
    pub etat_liste_interpolation : State<Interpolation>,
    pub attributs_detailles : Vec<Identifiant>,
}

impl EtatVueLocale for EtatVueElement {
    fn creer() -> Self {
        let liste_tm = vec![TypeModele::Entite, TypeModele::Lien];
        EtatVueElement{
            etat_liste_modele_entites:State::new(Vec::new()),
            etat_liste_modele_liens:State::new(Vec::new()),
            etat_liste_type_modele:State::new(liste_tm),
            etat_liste_type_donnee:State::new(Vec::new()),
            etat_liste_interpolation:State::new(dcourbe::interpolations()),
            attributs_detailles:Vec::new()
        }

    }

    fn maj(&mut self, manager:&Manager) {
        let liste_me = manager.corpus.modeles().iter().filter(|(_,v)| v.type_modele() == TypeModele::Entite ).map(|(_,v)| v.nomable()).collect::<Vec<IdNom>>();
        let liste_ml = manager.corpus.modeles().iter().filter(|(_,v)| v.type_modele() == TypeModele::Lien ).map(|(_,v)| v.nomable()).collect::<Vec<IdNom>>();

        /*let mut liste_ml = manager.corpus.modeles().iter().map(|(_,v)| v.nomable()).collect::<Vec<Nomable>>();
        liste_ml.retain(|v| v.type_modele() == TypeModele::Lien);*/
        
        let liste_tm = vec![TypeModele::Entite, TypeModele::Lien];
        self.etat_liste_type_donnee = State::new(donnee::types_donnees(manager.corpus.compte_maillage));
        self.etat_liste_modele_entites = State::new(liste_me);
        self.etat_liste_modele_liens = State::new(liste_ml);
        self.etat_liste_type_modele = State::new(liste_tm);
    }

    fn actualiser(&mut self, message:VLMessage) {
        match message {
            VLMessage::VueElementMessage(m) => {
                match m {
                    VueElementMessage::AfficherSourceAttribut (identite_attr) => {
                        if self.attributs_detailles.contains(&identite_attr) {
                            self.attributs_detailles.retain(|u| *u!=identite_attr);
                        }
                        else {
                            self.attributs_detailles.push(identite_attr);
                        }
                    },
                }
            },
            _ => {}
        }
    }
}
/*impl EtatVueElement{
    pub fn creer(manager: &Manager) -> Self{
        let mut liste_me = manager.corpus.modeles().iter().map(|(_,v)| v.clone()).collect::<Vec<Modele>>();
        liste_me.retain(|v| v.type_modele() == TypeModele::Entite);

        let mut liste_ml = manager.corpus.modeles().iter().map(|(_,v)| v.clone()).collect::<Vec<Modele>>();
        liste_ml.retain(|v| v.type_modele() == TypeModele::Lien);
        
        let liste_tm = vec![TypeModele::Entite, TypeModele::Lien];
        
        EtatVueElement{etat_liste_modele_entites:State::new(liste_me),etat_liste_modele_liens:State::new(liste_ml),etat_liste_type_modele:State::new(liste_tm),attributs_detailles:Vec::new()}
    }

    pub fn maj(&self, corpus: &Corpus) -> Self {
        let mut liste_me = corpus.modeles().iter().map(|(_,v)| v.clone()).collect::<Vec<Modele>>();
        liste_me.retain(|v| v.type_modele() == TypeModele::Entite);

        let mut liste_ml = corpus.modeles().iter().map(|(_,v)| v.clone()).collect::<Vec<Modele>>();
        liste_ml.retain(|v| v.type_modele() == TypeModele::Lien);
        
        let liste_tm = vec![TypeModele::Entite, TypeModele::Lien];
        
        EtatVueElement{etat_liste_modele_entites:State::new(liste_me),etat_liste_modele_liens:State::new(liste_ml),etat_liste_type_modele:State::new(liste_tm),attributs_detailles:self.attributs_detailles.clone()}
    }
}*/

pub struct MoteurVueElement {}

impl<'de> MoteurVL<'de, EtatVueElement, EtatDurableVide> for MoteurVueElement {
    fn afficher_tete<'a>(&self, _pane:pane_grid::Pane, _manager:&'a Manager, _etat:&'a EtatVueElement, _etat_durable:&'a EtatDurableVide) -> iced::widget::Container<'a, Message> {
        iced::widget::container(iced::widget::space())
    }

    fn afficher_corps<'a>(&self, pane:pane_grid::Pane, manager:&'a Manager, etat:&'a EtatVueElement, _etat_durable:&'a EtatDurableVide) -> iced::widget::Container<'a, Message> {
         //let mut colonne = iced::widget::Column::new();
        if let Some(id_entite) = manager.corpus.selection().premier() {
            //let element = manager.corpus.element(*id_entite);

            match id_entite {
                Identifiant::Lien(id_a, id_b) => return afficher_lien(pane, *id_a,*id_b,etat,manager),
                Identifiant::Modele(id_m) => return afficher_modele(pane, *id_m,etat,manager),
                Identifiant::Entite(id_e) => return afficher_entite(pane, *id_e,etat,manager),
                Identifiant::Carte(id_c) => return afficher_carte(pane, *id_c, etat, manager),
                _ => {}
            }
        }
        iced::widget::container("Aucun element selectionné.")
        .align_x(iced::Alignment::Center)
        .align_y(iced::Alignment::Center)
        .width(Length::Fill)
        .height(Length::Fill)
        .style(|_theme| iced::widget::container::background(Color::WHITE))
    //iced::widget::container(colonne).style(|theme| iced::widget::container::background(Color::from_rgb(1.0,1.0,1.0)))
    }

    fn creer() -> Self {
        Self{}
    }
    
    fn vue_type(&self) -> VueType {
        VueType::DetailElement
    }
}
/*pub fn afficher_vue_detaillee<'a>(pane:pane_grid::Pane, etat_vue_detaillee:&'a EtatVueElement, manager:&'a Manager) -> iced::widget::Container<'a, Message> {
    
    //let mut colonne = iced::widget::Column::new();
    if let Some(id_entite) = manager.corpus.selection().premier() {
        let element = manager.corpus.element(*id_entite);

        match element {
            Idefiable::Entite(e) => return afficher_entite(pane, e,etat_vue_detaillee,manager),
            Idefiable::Lien(l) => return afficher_lien(pane, l,etat_vue_detaillee,manager),
            Idefiable::Modele(m) => return afficher_modele(pane, m,etat_vue_detaillee,manager),
            _ => {}
        }
    }
    iced::widget::container("Aucun element selectionné.")
    .align_x(iced::Alignment::Center)
    .align_y(iced::Alignment::Center)
    .style(|_theme| iced::widget::container::background(Color::WHITE))
    //iced::widget::container(colonne).style(|theme| iced::widget::container::background(Color::from_rgb(1.0,1.0,1.0)))
}*/

fn ajouter_ligne_clef_fixe_valeur<'a>(colonne:iced::widget::Column<'a,Message>, clef:String, valeur:&String, f:impl Fn(String)->Message +'a) -> iced::widget::Column<'a,Message> {
    colonne.push(iced::widget::row![
        iced::widget::text(clef.clone()).width(150.0),
        iced::widget::text_input(&clef, valeur)
        .on_input(f)
        ])
}

fn afficher_carte<'a>(_pane:pane_grid::Pane, id_c:usize,_etat_vue_detaillee:&'a EtatVueElement, manager:&'a Manager) -> iced::widget::Container<'a, Message> {
    let mut colonne:iced::widget::Column<'a,Message> = iced::widget::Column::new().spacing(5.0).padding(5.0);

    let oc = manager.corpus.cartes().get(&id_c);
    if let Some(carte) = oc {
        colonne = ajouter_ligne_clef_fixe_valeur(colonne, "nom".to_string(), carte.nom(), |s| {CarteMessage::Renommer(s).en_message(carte.id())});
    }

    iced::widget::container(iced::widget::scrollable(colonne))
    .style(|_theme| iced::widget::container::background(Color::WHITE))
    .width(Length::Fill)
    .height(Length::Fill)
}

fn afficher_modele<'a>(_pane:pane_grid::Pane, id_modele:usize,etat_vue_detaillee:&'a EtatVueElement, manager:&'a Manager) -> iced::widget::Container<'a, Message> {
    let om = manager.corpus.modele(id_modele);
    let mut colonne:iced::widget::Column<'a,Message> = iced::widget::Column::new().spacing(5.0).padding(5.0);


    if let Some(m) = om {
        // le selectionneur de type de modele
        /*colonne = colonne.push(iced::widget::row![
            iced::widget::text("Type")
            .width(150.0),
            iced::widget::combo_box(&etat_vue_detaillee.etat_liste_type_modele,"Type...", Some(&m.type_modele()), 
            move |type_modele| Message::CorpusMessage(CorpusMessage::ModeleMessage(id_modele, ModeleMessage::ChangerType(type_modele))))
            ]);*/
        colonne = colonne.push(titre(Some("data/icones/modele.png"), "Modeles"));

        colonne = colonne.push(
            liste_deroulante(&etat_vue_detaillee.etat_liste_type_modele,"Type...", Some(&m.type_modele()), 
            move |type_modele| Message::CorpusMessage(CorpusMessage::ModeleMessage(id_modele, ModeleMessage::ChangerType(type_modele)))));
        // le nom du modele
        /*colonne = colonne.push(iced::widget::row![
                            iced::widget::text_input("nom...", &m.nom())
                            .on_input(move |nouveau_nom| mess_cm(id_modele,ModeleMessage::ChangerNom{nouveau_nom}))
                            ]);*/

        colonne = colonne.push(iced::widget::space().height(20.0));
        colonne = ajouter_ligne_clef_fixe_valeur(colonne, "nom".to_string(), m.nom(), move |nouveau_nom| ModeleMessage::ChangerNom{nouveau_nom}.en_message(id_modele));
        colonne = ajouter_ligne_clef_fixe_valeur(colonne, "champ principal".to_string(), &m.nom_champ_principal().unwrap_or(String::new()), move |nom_clef| ModeleMessage::ChangerChampPrincipal{nom_clef}.en_message(id_modele));
        colonne = ajouter_ligne_clef_fixe_valeur(colonne, "champ secondaire".to_string(), &m.nom_champ_secondaire().unwrap_or(String::new()), move |nom_clef| ModeleMessage::ChangerChampSecondaire{nom_clef}.en_message(id_modele));
        colonne = ajouter_ligne_clef_fixe_valeur(colonne, "debut".to_string(), &m.nom_debut().unwrap_or(String::new()), move |nom_clef| ModeleMessage::ChangerChampDebut{nom_clef}.en_message(id_modele));
        colonne = ajouter_ligne_clef_fixe_valeur(colonne, "fin".to_string(), &m.nom_fin().unwrap_or(String::new()), move |nom_clef| ModeleMessage::ChangerChampFin{nom_clef}.en_message(id_modele));
        colonne = colonne.push(iced::widget::space().height(20.0));

        colonne = colonne.push(iced::widget::row![
                            iced::widget::text("rouge").width(150.0),
                            iced::widget::slider(0.0..=255.0, 255.0*m.rouge(), move |f| {ModeleMessage::ChangerCouleur { canal: 0, valeur: f/255.0 }.en_message(id_modele)})
                            ]);


        colonne = colonne.push(iced::widget::row![
                            iced::widget::text("vert").width(150.0),
                            iced::widget::slider(0.0..=255.0, 255.0*m.vert(), move |f| ModeleMessage::ChangerCouleur { canal: 1, valeur: f/255.0 }.en_message(id_modele))
                            ]);

        colonne = colonne.push(iced::widget::row![
                            iced::widget::text("bleu").width(150.0),
                            iced::widget::slider(0.0..=255.0, 255.0*m.bleu(), move |f| ModeleMessage::ChangerCouleur { canal: 2, valeur: f/255.0 }.en_message(id_modele))
                            ]);

        let eltd = &etat_vue_detaillee.etat_liste_type_donnee;
        colonne = colonne.push(titre(Some("data/icones/attribut.png"), "Attributs"));
        for id_atr in m.champs().ordre_attributs() {
            
            let idat = *id_atr;
            let o_atr = m.champs().acceder_attribut(LAttributSelection::ParID(*id_atr));

            if let Some(atr) = o_atr {
                colonne = colonne.push(ligne_selectionnable(None, iced::widget::row![
                    champ_libre_gauche("nom", &atr.clef, Some(move |c| AttributMessage::ChangerClef(c).en_message_depuis_modele(idat, id_modele)), true),
                    liste_deroulante(eltd, "type", Some(&atr.type_valeur), move |t| AttributMessage::ChangerType(t).en_message_depuis_modele(idat, id_modele)),
                    bouton_icone("data/icones/croix.png",Message::SansAction),
                ]));
            }
        }


        
        /*iced::widget::Container::new(
            iced::widget::button(
                iced::widget::Container::new(iced::widget::image("data/icones/plus.png").height(25.0))
                .width(Length::Fill)
                .align_x(iced::Alignment::Center)
            )
            .padding(0.0)
            .style(|_,_| bouton_sans_fond())
            .on_press(f(id_entite,EntiteMessage::RegistreMessage(RegistreMessage::AjouterAttribut(String::new())))).width(Length::Fill)
        )*/
        colonne = colonne.push(bouton_icone_centré("data/icones/plus.png", RegistreMessage::AjouterAttribut(String::new()).en_message_depuis_modele(id_modele)));

        // les formules
        colonne = colonne.push(titre(Some("data/icones/formule.png"), "Formules"));

        let mut id_formule = 0;
        for f in m.formules() {
            let action = Some(move |nouvelle_formule| ModeleMessage::ChangerFormule(id_formule, nouvelle_formule).en_message(id_modele));
            colonne = colonne.push(ligne_selectionnable(None, iced::widget::row![
                champ_libre_seul("formule", f.formule(), action, true),
                bouton_icone("data/icones/croix.png",ModeleMessage::SupprimerFormule(id_formule).en_message(id_modele))
            ]));

            id_formule+=1;
        }

        colonne = colonne.push(bouton_icone_centré("data/icones/plus.png",ModeleMessage::AjouterFormule.en_message(id_modele)));



        
        /*iced::widget::Container::new(
            iced::widget::button(
                iced::widget::Container::new(iced::widget::image("data/icones/plus.png").height(25.0))
                .width(Length::Fill)
                .align_x(iced::Alignment::Center)
            )
            .padding(0.0)
            .style(|_,_| bouton_sans_fond())
            .on_press(f(id_entite,EntiteMessage::RegistreMessage(RegistreMessage::AjouterAttribut(String::new())))).width(Length::Fill)
        )*/
        //colonne = colonne.push(bouton_icone_centré("data/icones/plus.png", RegistreMessage::AjouterAttribut(String::new()).en_message_depuis_modele(id_modele)));

    }
    iced::widget::container(iced::widget::scrollable(colonne))
    .style(|_theme| iced::widget::container::background(Color::WHITE))
    .width(Length::Fill)
    .height(Length::Fill)
}

fn afficher_lien<'a>(pane:pane_grid::Pane, id_a:usize, id_b:usize,etat_vue_detaillee:&'a EtatVueElement, manager:&'a Manager) -> iced::widget::Container<'a, Message> {
    let mut colonne = iced::widget::Column::new().spacing(5.0).padding(5.0);

    let oes = manager.corpus.lien(id_a, id_b);

    if let Some(es) = oes {
        for (id_e, e) in es {
            let omodele = manager.corpus.modele(e.modele_id());
            let nom_mod = match omodele {
                Some(m) => Some(&m.nomable()),
                None => None,
            };
            let id_entite = e.id();

            // le selectionneur de modele
            colonne = colonne.push(titre(Some("data/icones/modele.png"), "Modeles"));

            colonne = colonne.push(liste_deroulante(&etat_vue_detaillee.etat_liste_modele_liens,"Modele...", nom_mod, 
                    move |nouveau_modele| EntiteMessage::ChangerModele{id_modele:nouveau_modele.id}.en_message_depuis_lien(id_a, id_b, id_entite)));

            // les attributs
            colonne = colonne.push(iced::widget::space().height(10.0));
            colonne = colonne.push(titre(Some("data/icones/attribut.png"), "Attributs"));
            colonne = ajouter_attribut_dans_colonne(pane, colonne, e,Identifiant::EntiteDeLien(id_a, id_b, *id_e), etat_vue_detaillee, manager, move |me| {me.en_message_depuis_lien(id_a, id_b, id_entite)});
        
            // les formules
            colonne = colonne.push(iced::widget::space().height(10.0));
            colonne = colonne.push(titre(Some("data/icones/formule.png"), "Formules"));

        
            let mut id_formule = 0;
            for f in e.formules() {
                let action = Some(move |nouvelle_formule| EntiteMessage::ChangerFormule(id_formule, nouvelle_formule).en_message_depuis_lien(id_a, id_b, *id_e));
                colonne = colonne.push(ligne_selectionnable(None, iced::widget::row![
                    champ_libre_seul("formule", f.formule(), action, true),
                    bouton_icone("data/icones/croix.png",EntiteMessage::SupprimerFormule(id_formule).en_message_depuis_lien(id_a, id_b, *id_e))
                ]));

                id_formule+=1;
            }
            colonne = colonne.push(bouton_icone_centré("data/icones/plus.png",EntiteMessage::AjouterFormule.en_message_depuis_lien(id_a, id_b, *id_e)));

            colonne = colonne.push(titre(Some("data/icones/formule.png"), "Formules héritées"));

        
            if let Some(m) = manager.corpus.modele(e.modele_id()){
                let mut id_formule = 0;
                for f in m.formules() {
                    //let action = Some(move |nouvelle_formule| EntiteMessage::ChangerFormule(id_formule, nouvelle_formule).en_message_depuis_brique(id_brique));
                    colonne = colonne.push(ligne_selectionnable(None, iced::widget::row![
                        champ_libre_seul("formule", f.formule(), None as Option<Box<dyn Fn(String) -> Message + 'a>>, true)
                    ]));

                    id_formule+=1;
                }
            }
        }
    }
    
    iced::widget::container(iced::widget::scrollable(colonne))
            .style(|_theme| iced::widget::container::background(Color::WHITE))
            .width(Length::Fill)
            .height(Length::Fill)
}

fn afficher_entite<'a>(pane:pane_grid::Pane, id_brique:usize,etat_vue_detaillee:&'a EtatVueElement, manager:&'a Manager) -> iced::widget::Container<'a, Message> {
    let mut colonne = iced::widget::Column::new().spacing(5.0).padding(5.0);

    let oe = manager.corpus.entite(id_brique);

    if let Some(e) = oe {
        let omodele = manager.corpus.modele(e.modele_id());
        let nom_mod = match omodele {
                Some(m) => Some(&m.nomable()),
                None => None,
            };

        // ajout modele
        /*colonne = colonne.push(iced::widget::row![iced::widget::image("data/icones/modele.png").height(25.0),
        iced::widget::text("Modeles").font(iced::Font { weight: iced::font::Weight::Bold, ..Default::default() })]);*/
        colonne = colonne.push(titre(Some("data/icones/modele.png"), "Modeles"));

             // le selectionneur de modele
        colonne = colonne.push(liste_deroulante(&etat_vue_detaillee.etat_liste_modele_entites,"Modele...", nom_mod, 
                move |nouveau_modele| EntiteMessage::ChangerModele{id_modele:nouveau_modele.id}.en_message_depuis_brique(id_brique)));

        // les attributs
        colonne = colonne.push(iced::widget::space().height(10.0));
        
        /*colonne = colonne.push(iced::widget::row![iced::widget::image("data/icones/attribut.png").height(25.0),
        iced::widget::text("Attributs").font(iced::Font { weight: iced::font::Weight::Bold, ..Default::default() })]); */
        colonne = colonne.push(titre(Some("data/icones/attribut.png"), "Attributs"));
        //colonne = colonne.push(iced::widget::text("Attributs").font(iced::Font { weight: iced::font::Weight::Bold, ..Default::default() }));
        colonne = ajouter_attribut_dans_colonne(pane, colonne, e, Identifiant::Entite(id_brique), etat_vue_detaillee, manager, move | me| me.en_message_depuis_brique(id_brique));
    
        // les formules
        colonne = colonne.push(iced::widget::space().height(10.0));
        colonne = colonne.push(titre(Some("data/icones/formule.png"), "Formules"));

    
        let mut id_formule = 0;
        for f in e.formules() {
            let action = Some(move |nouvelle_formule| EntiteMessage::ChangerFormule(id_formule, nouvelle_formule).en_message_depuis_brique(id_brique));
            colonne = colonne.push(ligne_selectionnable(None, iced::widget::row![
                champ_libre_seul("formule", f.formule(), action, true),
                bouton_icone("data/icones/croix.png",EntiteMessage::SupprimerFormule(id_formule).en_message_depuis_brique(id_brique))
            ]));

            id_formule+=1;
        }
        colonne = colonne.push(bouton_icone_centré("data/icones/plus.png",EntiteMessage::AjouterFormule.en_message_depuis_brique(id_brique)));

        colonne = colonne.push(titre(Some("data/icones/formule.png"), "Formules héritées"));

    
        if let Some(m) = manager.corpus.modele(e.modele_id()){
            let mut id_formule = 0;
            for f in m.formules() {
                //let action = Some(move |nouvelle_formule| EntiteMessage::ChangerFormule(id_formule, nouvelle_formule).en_message_depuis_brique(id_brique));
                colonne = colonne.push(ligne_selectionnable(None, iced::widget::row![
                    champ_libre_seul("formule", f.formule(), None as Option<Box<dyn Fn(String) -> Message + 'a>>, true)
                ]));

                id_formule+=1;
            }
        }
        /*colonne = colonne.push(
            iced::widget::Container::new(
                iced::widget::button(
                    iced::widget::Container::new(iced::widget::image("data/icones/plus.png").height(25.0))
                    .width(Length::Fill)
                    .align_x(iced::Alignment::Center)
                )
                .padding(0.0)
                .style(|_,_| bouton_sans_fond())
                .on_press(EntiteMessage::AjouterFormule.en_message_depuis_brique(id_brique)).width(Length::Fill)
            )
        );*/


    }
    iced::widget::container(iced::widget::scrollable(colonne))
    .style(|_theme| iced::widget::container::background(Color::WHITE))
    .width(Length::Fill)
    .height(Length::Fill)
}

// f est la fonction qui permet de former le message de sorte que ça atteingne l'attribut
pub fn ajouter_attribut_dans_colonne<'a, F:Fn(EntiteMessage) -> Message + 'static + Copy> (pane:pane_grid::Pane, 
    colonne_entree: iced::widget::Column<'a,Message>, e:&'a Entite, identifiant_e : Identifiant,
    etat_vue_detaillee:&'a EtatVueElement, manager:&'a Manager, f : F) -> iced::widget::Column<'a,Message>{
    let mut colonne = colonne_entree;

    //println!("affichage des champs de {:#?}", identifiant_e);
    let _modele = manager.corpus.modele(e.modele_id());
    //let id_entite = e.id();

    let mut ligne_idx = 0;
    // on liste les champs
    for i in 0..e.ordre_attributs().len() {
        let id_attribut = &e.ordre_attributs()[i];
        let o_attribut = e.acceder_attribut(LAttributSelection::ParID(*id_attribut));


        if let Some(attribut) = o_attribut {
            /*let mut id_prochain:Option<usize> = None;
            if i < e.ordre_attributs().len()-1 {
                id_prochain = Some(e.ordre_attributs()[i+1]);
            }*/

            let editable = attribut.editable();
            let clef = attribut.clef();
            let val_texte = attribut.texte(&manager.corpus.bibliotheque_unite, &manager.calc, manager.corpus.date_actuelle.clone());

            let action_clef = Some(move |nouvelle_clef| f(AttributMessage::ChangerClef(nouvelle_clef).en_entite_message( *id_attribut)));
            let action_valeur = if editable {
                    Some(move |texte| f(AttributMessage::ChangerTexte(texte).en_entite_message( *id_attribut)))
                }
                else {None};
            //let source = attribut.source();

            //if attribut.visible(){
                ligne_idx+=1;
                let _rgb:f32 = 0.9 + if (ligne_idx%2) == 0 {0.1} else {0.0};

                colonne = colonne.push(
                    ligne_selectionnable(Some(Message::CorpusMessage(CorpusMessage::AjouterSelection(
                        Identifiant::Attribut(Box::new(identifiant_e.clone()), *id_attribut)))),
                        iced::widget::row![
                            champ_libre_gauche("clef", clef, action_clef, true),
                            champ_libre_droite("valeur", &val_texte, action_valeur, attribut.valeur().valide()),
                            bouton_icone("data/icones/source.png", Message::VLMessage(pane, VLMessage::VueElementMessage(VueElementMessage::AfficherSourceAttribut(Identifiant::Attribut(Box::new(identifiant_e.clone()), *id_attribut))))),
                            bouton_icone("data/icones/croix.png", f(EntiteMessage::RegistreMessage(RegistreMessage::SupprimerAttribut{id_attribut:*id_attribut}))),

                        ].align_y(iced::Alignment::Center)).width(Length::Fill)
                );

                if etat_vue_detaillee.attributs_detailles.contains(&Identifiant::Attribut(Box::new(identifiant_e.clone()),*id_attribut)) {
                    colonne = colonne.push(iced::widget::row![espace(), affichable::afficher_champ_entite(
                        identifiant_e.clone(),attribut, &etat_vue_detaillee.etat_liste_type_donnee, 
                        &etat_vue_detaillee.etat_liste_interpolation, f)]);
                }
            //}
        }
        else {
            panic!("Erreur, on doit pas se trouver dans cette configuration...");
        }
        
    }

    
    colonne = colonne.push(
        bouton_icone_centré("data/icones/plus.png", f(EntiteMessage::RegistreMessage(RegistreMessage::AjouterAttribut(String::new()))))
    );

    /*colonne = colonne.push(iced::widget::text_input("Commentaire", &e.commentaire())
        .on_input(move |texte| mess_ce(id_entite, EntiteMessage::ChangerCommentaire{ texte})));*/

    colonne
}

