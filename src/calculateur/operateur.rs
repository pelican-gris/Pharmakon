use crate::corpus::donnee::typedonnee::TypeDonnee;

use super::donnee_calc::TypeDonneeCalc;
use super::operations::*;
use super::operations::ooperateur::*;

use super::signe::*;

pub struct Operateur {
    pub signe : Signe,
    pub gauche:Vec<TypeDonneeCalc>,
    pub droite:Vec<TypeDonneeCalc>,
    pub resultats:Vec<TypeDonneeCalc>,
    pub priorite : usize,
    pub operation:Operation,
}
impl Operateur {
    pub(crate) fn basiques() -> Vec<Operateur> {
        vec![Operateur{
            priorite:1, 
            signe:Signe::creer('+'), 
            gauche:vec![TypeDonneeCalc::Simple(TypeDonnee::Nombre)], 
            droite:vec![TypeDonneeCalc::Simple(TypeDonnee::Nombre)],
            resultats:vec![TypeDonneeCalc::Simple(TypeDonnee::Nombre)],
            operation:Operation::Operateur(OOperateur::Addition)},
            /*Operateur{
            priorite:1, 
            signe:Signe::creer('+'), 
            gauche:vec![TypeDonneeCalc::Simple(TypeDonnee::Nombre)], 
            droite:vec![TypeDonneeCalc::Nombre],
            resultats:vec![TypeDonneeCalc::Simple(TypeDonnee::Nombre)],
            operation:Operation::Operateur(OOperateur::Addition)},
            Operateur{
            priorite:1, 
            signe:Signe::creer('+'), 
            gauche:vec![TypeDonneeCalc::Nombre], 
            droite:vec![TypeDonneeCalc::Simple(TypeDonnee::Nombre)],
            resultats:vec![TypeDonneeCalc::Simple(TypeDonnee::Nombre)],
            operation:Operation::Operateur(OOperateur::Addition)},
            Operateur{
            priorite:1, 
            signe:Signe::creer('+'), 
            gauche:vec![TypeDonneeCalc::Nombre], 
            droite:vec![TypeDonneeCalc::Nombre],
            resultats:vec![TypeDonneeCalc::Nombre],
            operation:Operation::Operateur(OOperateur::Addition)},*/
            Operateur{
            priorite:1, 
            signe:Signe::creer('+'), 
            gauche:vec![TypeDonneeCalc::Simple(TypeDonnee::Courbe)], 
            droite:vec![TypeDonneeCalc::Simple(TypeDonnee::Courbe)],
            resultats:vec![TypeDonneeCalc::Simple(TypeDonnee::Courbe)],
            operation:Operation::Operateur(OOperateur::Addition)},
            Operateur{
            priorite:1, 
            signe:Signe::creer('+'), 
            gauche:vec![TypeDonneeCalc::Simple(TypeDonnee::Nombre)], 
            droite:vec![TypeDonneeCalc::Simple(TypeDonnee::Courbe)],
            resultats:vec![TypeDonneeCalc::Simple(TypeDonnee::Courbe)],
            operation:Operation::Operateur(OOperateur::Addition)},
            Operateur{
            priorite:1, 
            signe:Signe::creer('+'), 
            gauche:vec![TypeDonneeCalc::Simple(TypeDonnee::Courbe)], 
            droite:vec![TypeDonneeCalc::Simple(TypeDonnee::Nombre)],
            resultats:vec![TypeDonneeCalc::Simple(TypeDonnee::Courbe)],
            operation:Operation::Operateur(OOperateur::Addition)},
            Operateur{
            priorite:2, 
            signe:Signe::creer('='), 
            gauche:vec![TypeDonneeCalc::Simple(TypeDonnee::Nombre)], 
            droite:vec![TypeDonneeCalc::Simple(TypeDonnee::Nombre)],
            resultats:vec![],
            operation:Operation::Operateur(OOperateur::Egalite)},
            Operateur{
            priorite:2, 
            signe:Signe::creer('='), 
            gauche:vec![TypeDonneeCalc::Nombre], 
            droite:vec![TypeDonneeCalc::Nombre],
            resultats:vec![],
            operation:Operation::Operateur(OOperateur::Egalite)},
            Operateur{
            priorite:2, 
            signe:Signe::creer('='), 
            gauche:vec![TypeDonneeCalc::Simple(TypeDonnee::Courbe)], 
            droite:vec![TypeDonneeCalc::Simple(TypeDonnee::Courbe)],
            resultats:vec![],
            operation:Operation::Operateur(OOperateur::Egalite)},
            /*Operateur{
            priorite:2, 
            signe:Signe::creer('='), 
            gauche:vec![TypeDonneeCalc::Simple(TypeDonnee::Probabilité(GenerateurTypeDonnee::SansGenerateur))], 
            droite:vec![TypeDonneeCalc::Simple(TypeDonnee::Probabilité(GenerateurTypeDonnee::SansGenerateur))],
            resultats:vec![],
            operation:Operation::Operateur(OOperateur::Egalite)},*/
            Operateur{
            priorite:1, 
            signe:Signe::creer('-'), 
            gauche:vec![TypeDonneeCalc::Simple(TypeDonnee::Nombre)], 
            droite:vec![TypeDonneeCalc::Simple(TypeDonnee::Nombre)],
            resultats:vec![TypeDonneeCalc::Simple(TypeDonnee::Nombre)],
            operation:Operation::Operateur(OOperateur::Soustraction)},
            Operateur{
            priorite:1, 
            signe:Signe::creer('-'), 
            gauche:vec![TypeDonneeCalc::Simple(TypeDonnee::Courbe)], 
            droite:vec![TypeDonneeCalc::Simple(TypeDonnee::Courbe)],
            resultats:vec![TypeDonneeCalc::Simple(TypeDonnee::Courbe)],
            operation:Operation::Operateur(OOperateur::Soustraction)},
            Operateur{
            priorite:1, 
            signe:Signe::creer('-'), 
            gauche:vec![TypeDonneeCalc::Simple(TypeDonnee::Date)], 
            droite:vec![TypeDonneeCalc::Simple(TypeDonnee::Date)],
            resultats:vec![TypeDonneeCalc::Simple(TypeDonnee::Nombre)],
            operation:Operation::Operateur(OOperateur::Soustraction)},
            Operateur{
            priorite:0, 
            signe:Signe::creer('*'), 
            gauche:vec![TypeDonneeCalc::Simple(TypeDonnee::Nombre)], 
            droite:vec![TypeDonneeCalc::Simple(TypeDonnee::Nombre)],
            resultats:vec![TypeDonneeCalc::Simple(TypeDonnee::Nombre)],
            operation:Operation::Operateur(OOperateur::Multiplication)},
            Operateur{
            priorite:0, 
            signe:Signe::creer('*'), 
            gauche:vec![TypeDonneeCalc::Simple(TypeDonnee::Nombre)], 
            droite:vec![TypeDonneeCalc::Nombre],
            resultats:vec![TypeDonneeCalc::Simple(TypeDonnee::Nombre)],
            operation:Operation::Operateur(OOperateur::Multiplication)},
            Operateur{
            priorite:0, 
            signe:Signe::creer('*'), 
            gauche:vec![TypeDonneeCalc::Nombre], 
            droite:vec![TypeDonneeCalc::Simple(TypeDonnee::Nombre)],
            resultats:vec![TypeDonneeCalc::Simple(TypeDonnee::Nombre)],
            operation:Operation::Operateur(OOperateur::Multiplication)},
            Operateur{
            priorite:0, 
            signe:Signe::creer('*'), 
            gauche:vec![TypeDonneeCalc::Nombre], 
            droite:vec![TypeDonneeCalc::Nombre],
            resultats:vec![TypeDonneeCalc::Nombre],
            operation:Operation::Operateur(OOperateur::Multiplication)},
            Operateur{
            priorite:0, 
            signe:Signe::creer('*'), 
            gauche:vec![TypeDonneeCalc::Simple(TypeDonnee::Courbe)], 
            droite:vec![TypeDonneeCalc::Simple(TypeDonnee::Courbe)],
            resultats:vec![TypeDonneeCalc::Simple(TypeDonnee::Courbe)],
            operation:Operation::Operateur(OOperateur::Multiplication)},
            Operateur{
            priorite:0, 
            signe:Signe::creer('*'), 
            gauche:vec![TypeDonneeCalc::Simple(TypeDonnee::Nombre)], 
            droite:vec![TypeDonneeCalc::Simple(TypeDonnee::Courbe)],
            resultats:vec![TypeDonneeCalc::Simple(TypeDonnee::Courbe)],
            operation:Operation::Operateur(OOperateur::Multiplication)},
            Operateur{
            priorite:0, 
            signe:Signe::creer('*'), 
            gauche:vec![TypeDonneeCalc::Simple(TypeDonnee::Courbe)], 
            droite:vec![TypeDonneeCalc::Simple(TypeDonnee::Nombre)],
            resultats:vec![TypeDonneeCalc::Simple(TypeDonnee::Courbe)],
            operation:Operation::Operateur(OOperateur::Multiplication)},
            Operateur{
            priorite:0, 
            signe:Signe::creer('/'), 
            gauche:vec![TypeDonneeCalc::Simple(TypeDonnee::Courbe)], 
            droite:vec![TypeDonneeCalc::Simple(TypeDonnee::Nombre)],
            resultats:vec![TypeDonneeCalc::Simple(TypeDonnee::Courbe)],
            operation:Operation::Operateur(OOperateur::Division)},
            Operateur{
            priorite:0, 
            signe:Signe::creer('/'), 
            gauche:vec![TypeDonneeCalc::Simple(TypeDonnee::Courbe)], 
            droite:vec![TypeDonneeCalc::Simple(TypeDonnee::Courbe)],
            resultats:vec![TypeDonneeCalc::Simple(TypeDonnee::Courbe)],
            operation:Operation::Operateur(OOperateur::Division)},
            Operateur{
            priorite:0, 
            signe:Signe::creer('/'), 
            gauche:vec![TypeDonneeCalc::Simple(TypeDonnee::Nombre)], 
            droite:vec![TypeDonneeCalc::Simple(TypeDonnee::Courbe)],
            resultats:vec![TypeDonneeCalc::Simple(TypeDonnee::Courbe)],
            operation:Operation::Operateur(OOperateur::Division)},
            Operateur{
            priorite:0, 
            signe:Signe::creer('/'), 
            gauche:vec![TypeDonneeCalc::Simple(TypeDonnee::Nombre)], 
            droite:vec![TypeDonneeCalc::Simple(TypeDonnee::Nombre)],
            resultats:vec![TypeDonneeCalc::Simple(TypeDonnee::Nombre)],
            operation:Operation::Operateur(OOperateur::Division)},
            
        /*Operateur{priorite:1, signe:Signe::creer('-'), gauche:vec![TypeAtome::Texte], droite:vec![TypeAtome::Texte]},
        Operateur{priorite:0, signe:Signe::creer('='), gauche:vec![TypeAtome::Texte], droite:vec![TypeAtome::Texte]},
        Operateur{priorite:2, signe:Signe::creer('*'), gauche:vec![TypeAtome::Texte], droite:vec![TypeAtome::Texte]},
        Operateur{priorite:2, signe:Signe::creer('/'), gauche:vec![TypeAtome::Texte], droite:vec![TypeAtome::Texte]}*/]
    }
}