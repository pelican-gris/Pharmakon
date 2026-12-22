mod etat_clavier;
pub mod metadonnees;
pub mod infos_pied_de_page;

use etat_clavier::*;

use metadonnees::MetaDonnees;
use crate::application::supervisor::infos_pied_de_page::InfosPiedDePage;
use crate::calculateur::calculateur::Calculateur;
use crate::calculateur::parser;
use crate::corpus::corpus::Corpus;

use crate::corpus::donnee::typedonnee::TypeDonnee;
use crate::import::io::{self, Sauvegarde};
use crate::interface::vue_globale::*;
use crate::message::message::*;

use iced::keyboard::Key;
use iced::keyboard::key::Named;
use iced::Task;
//use iced::widget::operation::focus;
use iced::widget::pane_grid;

// ici c'est l'ensemble des informations "générales"
pub struct Supervisor {
    pub etat_vue_globale:EtatVueGlobale,
    pub manager:Manager,
    pub metadonnees: MetaDonnees,
    //pub suivi_focus: Count,
}


impl Supervisor {
    pub fn creer(corpus:Corpus) -> Self {
        let mut r= Self{etat_vue_globale:EtatVueGlobale::creer(), manager:Manager::creer(corpus), metadonnees:MetaDonnees::creer()/* , suivi_focus:Count::default()*/};
        r.maj();
        r
    }

    pub fn actualiser(&mut self, message:Message)  -> Task<Message>{
        match message.clone() {
            Message::SansAction => {},
            Message::Todo => {panic!("Action non définie.")},
            Message::MessagesMultiples(_) => {panic!("Message mal fléché.")},
            Message::CorpusMessage(corpus_message) => {
                let r = self.manager.actualiser(message);
                // les actions qui meritent de faire un petit
                match corpus_message {
                    CorpusMessage::ModeleMessage(_, ModeleMessage::ChangerNom {..}) => {self.maj();},
                    CorpusMessage::CreerModele => {self.maj();},
                    CorpusMessage::CreerCarte => {self.maj();},
                    CorpusMessage::CarteMessage(_, CarteMessage::Renommer(_)) => {self.maj();},
                    /*CorpusMessage::EntiteMessage(_, EntiteMessage::RegistreMessage(RegistreMessage::AttributMessage(_, AttributMessage::ChangerType(TypeDonnee::Probabilité(_))))) => {
                        self.maj();
                    },*/
                    _ => {}
                }
                return r;
            },
            Message::UIMessage(uimessage) => {
                return self.actualiser_ui(uimessage);
            },
            Message::VLMessage(pane, vlm) => {
                if let Some(panneau) = self.etat_vue_globale.panneaux.get_mut(pane) {
                    panneau.vue.actualiser(vlm);
                }
            }
            Message::IOMessage(iom) => {self.actualiser_io(iom)},
            Message::ClavierMessage(_) => {return self.manager.actualiser(message);},
            Message::ChangerCalc(c) => {
                self.manager.infos_pied_de_page.calcul_en_cours = false;
                self.manager.calc = c;
            },
            Message::ChangerMessagePiedDePage(ms) => {self.manager.infos_pied_de_page.texte = ms},
            Message::Erreur(e) => println!("Message d'erreur : {}", e),
        }
        Task::none()
    }

    fn actualiser_ui(&mut self, message:UIMessage)   -> Task<Message> {
        match message {
            UIMessage::RedimensionnerPanneau(pane_grid::ResizeEvent { split, ratio }) => {
                self.etat_vue_globale.panneaux.resize(split, ratio);
            },
            UIMessage::SeparerPanneauVertical(pane) => {self.etat_vue_globale.panneaux.split(pane_grid::Axis::Vertical, pane, Panneau::creer_base());self.maj();},
            UIMessage::SeparerPanneauHorizontal(pane) => {self.etat_vue_globale.panneaux.split(pane_grid::Axis::Horizontal, pane, Panneau::creer_base());self.maj();},
            UIMessage::FermerPanneau(pane) => {self.etat_vue_globale.panneaux.close(pane);},
            UIMessage::ChangerVue(pane,vuetype) => {
                if let Some(panneau) = self.etat_vue_globale.panneaux.get_mut(pane) {
                    panneau.changer_vue_locale(vuetype);
                    self.maj();
                }
                
            },
            UIMessage::FocusChamp(_s) => {
                //return focus(s);
                println!("FocusChamp ne devrait plus être utilisé");
            },
            UIMessage::FocusSuivant => {
                return iced::widget::operation::focus_next();
            }
        }
        Task::none()
    }

    fn actualiser_io(&mut self, message:IOMessage) {
        match message {
            IOMessage::Enregistrer => {
                let sauvegarde = Sauvegarde{corpus:self.manager.corpus.clone(), config_ecran:self.etat_vue_globale.configuration(), metadonnees:self.metadonnees.clone()};
                io::sauvegarder(&sauvegarde);
            },
            IOMessage::Ouvrir => {if let Some(sauvegarde) = io::ouvrir() {
                self.manager.corpus = sauvegarde.corpus;
                self.etat_vue_globale.charger(sauvegarde.config_ecran, &self.manager);
                self.maj();
            }},
        }
        
    }

    // mettre à jour certains champs ui dependant du corpus
    pub fn maj(&mut self) {
        for (_,p) in &mut self.etat_vue_globale.panneaux.panes {
            p.vue.maj(&self.manager);
        }
    }
}
pub struct Manager {
    pub etat_clavier:EtatClavier,
    pub corpus:Corpus,
    pub calc:Calculateur,
    pub infos_pied_de_page:InfosPiedDePage,
}

impl Manager {
    pub fn creer(corpus:Corpus) -> Self {
        Self{corpus, etat_clavier:EtatClavier::creer(), calc:Calculateur::creer(), infos_pied_de_page:InfosPiedDePage::creer()}
    }

    pub fn actualiser(&mut self, message:Message)  -> Task<Message>{
        match message {
            Message::CorpusMessage(corpus_message) => {
                return self.corpus.actualiser(corpus_message.clone());
            },
            Message::ClavierMessage(cm) => {
                match cm {
                    ClavierMessage::Presse(key) => {
                        match key {
                            Key::Named(Named::F5) => {
                                self.infos_pied_de_page.calcul_en_cours = true;
                                let calc = parser::generer_calculateur(&mut self.corpus);
                                return Task::perform(parser::calculer_calculateur(calc, self.corpus.date_debut.contenu().clone(), self.corpus.date_fin.contenu().clone(), self.corpus.pas(), self.corpus.bibliotheque_unite.clone()), |c|{
                                    Message::ChangerCalc(c)
                                });
                            },
                            Key::Named(Named::Control) => {self.etat_clavier.ctrl_presse = true;},
                            Key::Named(Named::Alt) => {self.etat_clavier.alt_presse = true;},
                            Key::Named(Named::Shift) => {self.etat_clavier.shift_presse = true;},
                            Key::Named(Named::Escape) => {return Task::done(Message::CorpusMessage(CorpusMessage::ToutDeselectionner));},
                            Key::Character(c) => {
                                let t = c.as_str();
                                if self.etat_clavier.ctrl_presse {
                                    match t {
                                        "s" => {return Task::done(Message::IOMessage(IOMessage::Enregistrer));},
                                        "o" => {return Task::done(Message::IOMessage(IOMessage::Ouvrir));},
                                        "a" => {return Task::done(Message::CorpusMessage(CorpusMessage::ToutSelectionner));}
                                        _ => {},
                                    }
                                }
                            },

                            Key::Named(Named::Delete) => {
                                return Task::done(Message::CorpusMessage(CorpusMessage::SupprimerSelection));
                            },
                            _ => {}
                        }
                    },
                    ClavierMessage::Relache(key) => {
                        match key {
                            Key::Named(Named::Control) => {self.etat_clavier.ctrl_presse = false;},
                            Key::Named(Named::Alt) => {self.etat_clavier.alt_presse = false;},
                            Key::Named(Named::Shift) => {self.etat_clavier.shift_presse = false;},
                            _ => {}
                        }
                    },
                }
            }
            _ => {},
        }
        Task::none()
    }
}