//#![allow(warnings)]


mod application;
mod corpus;
mod interface;
mod import;
mod projet;
mod message;
mod calculateur;
mod outils;

use application::application::Application;
use std::path::Path;

fn main() {
    let _ = iced::application(Application::creer, Application::actualiser, Application::afficher)
    .title("Pharmakon")
    .window(iced::window::Settings {
        icon:iced::window::icon::from_file(Path::new("./data/icones/pharmakon.png")).ok(),
        ..iced::window::Settings::default()})
    .settings(iced::Settings {
            antialiasing: true,
            ..iced::Settings::default()
        })
    .subscription(Application::souscription)
    .run();
}
