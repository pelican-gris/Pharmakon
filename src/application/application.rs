use crate::corpus::corpus::*;
use crate::projet::projet;
use crate::interface::vue_globale::*;
use crate::message::message::*;

use super::supervisor::*;

use iced::advanced::widget::Operation;
use iced::keyboard::Event::KeyReleased;
use iced::{
    Event,
    event::{self, Status},
    keyboard::{Event::KeyPressed, Key, key::Named},
    window::{Event::Unfocused},
};
use iced::{Task, Color};

/// Les données de l'application, déléguées à un objet supervisor
pub struct Application {
    supervisor:Supervisor,
}

impl Application {
    pub fn creer() -> Self{
        let corpus = Corpus::creer();

        /*corpus.actualiser(CorpusMessage::ImporterModele(projet::modele_individu()));
        corpus.actualiser(CorpusMessage::ImporterModele(projet::modele_entreprise()));
        corpus.actualiser(CorpusMessage::ImporterModele(projet::modele_lien_proprietaire()));
        corpus.actualiser(CorpusMessage::ImporterModele(projet::modele_lien_filiale()));*/

        Application{supervisor:Supervisor::creer(corpus)}
    }

    pub fn actualiser(&mut self, message: Message) -> Task<Message> {
        match message {
            Message::MessagesMultiples(messages) => {
                messages.into_iter().map(|message| self.actualiseur(message)).fold(Task::none(), |a:Task<Message>,b| a.chain(b))
            },
            _ => self.actualiseur(message),
        }
    }

    pub fn actualiseur(&mut self, message: Message) -> Task<Message>{
        self.supervisor.actualiser(message)
    }

    pub fn afficher(&self) -> iced::Element<'_, Message> { 
        iced::widget::container(generer_page(&self.supervisor.etat_vue_globale, &self.supervisor.manager)).style(move |_theme| iced::widget::container::background(Color::from_rgb(0.2,0.2,0.2))).into()
    }

    pub fn souscription(&self) -> iced::Subscription<Message> {
        event::listen_with(|event, status, _| match (event, status) {
            (
                Event::Keyboard(KeyPressed {key,..}),
                Status::Ignored,
            ) => {

                
                Some(Message::ClavierMessage(ClavierMessage::Presse(key)))
            },
            (
                Event::Keyboard(KeyReleased {key,..}),
                Status::Ignored,
            ) => Some(Message::ClavierMessage(ClavierMessage::Relache(key))),
            (Event::Window(Unfocused), Status::Ignored) => {
                Some(Message::MessagesMultiples(vec![
                    Message::ClavierMessage(ClavierMessage::Relache(Key::from(Named::Control))),
                    Message::ClavierMessage(ClavierMessage::Relache(Key::from(Named::Alt))),
                    Message::ClavierMessage(ClavierMessage::Relache(Key::from(Named::Shift))),
                ]))
            },
            
            _ => None,
        })
    }
}