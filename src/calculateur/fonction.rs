use crate::calculateur::operateur::Operateur;
use crate::calculateur::operations::ooperateur::OOperateur;
use crate::corpus::donnee::TypeDonnee;

use super::donnee_calc::TypeDonneeCalc;
use super::operations::*;
use super::operations::ofonction::*;

#[derive(Clone)]
pub struct Fonction {
    pub nom : String,
    pub args : Vec<TypeDonneeCalc>,
    pub resultats:Vec<TypeDonneeCalc>,
    pub operation:Operation,

}
impl Fonction {
    pub(crate) fn basiques() -> Vec<Fonction> {
        vec![Fonction{
                nom:String::from("somme"), 
                args:vec![TypeDonneeCalc::Liste(Box::new(TypeDonneeCalc::Simple(TypeDonnee::Nombre)))],
                operation : Operation::Fonction(OFonction::Somme),
                resultats:vec![TypeDonneeCalc::Simple(TypeDonnee::Nombre)]},
            Fonction{
                nom:String::from("somme"), 
                args:vec![TypeDonneeCalc::Liste(Box::new(TypeDonneeCalc::Simple(TypeDonnee::Courbe)))],
                operation : Operation::Fonction(OFonction::Somme),
                resultats:vec![TypeDonneeCalc::Simple(TypeDonnee::Courbe)]},
            // si un seul element, ça se rapproche d'une egalité
            Fonction{
                nom:String::from("somme"), 
                args:vec![TypeDonneeCalc::Simple(TypeDonnee::Courbe)],
                operation : Operation::Fonction(OFonction::Somme),
                resultats:vec![TypeDonneeCalc::Simple(TypeDonnee::Courbe)]},
            Fonction{
                nom:String::from("int"), 
                args:vec![TypeDonneeCalc::Simple(TypeDonnee::Courbe)],
                operation : Operation::Fonction(OFonction::Int),
                resultats:vec![TypeDonneeCalc::Simple(TypeDonnee::Courbe)]},
            Fonction{
                nom:String::from("retard"), 
                args:vec![TypeDonneeCalc::Simple(TypeDonnee::Courbe)],
                operation : Operation::Fonction(OFonction::Retard),
                resultats:vec![TypeDonneeCalc::Simple(TypeDonnee::Courbe)]}]
        
    }
}