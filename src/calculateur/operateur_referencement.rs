use super::signe::*;

#[derive(Clone, Eq, PartialEq)]
pub enum ActionReferencement {
    Enfant,
    Parent,
    // vraiment pertinent ?! pas plus simple de faire des parentheses
    // utile pour maintenir un etat stable, pas comme operateur de referencement
    Constant,
}
pub struct OperateurReferencement {
    pub signe:Signe,
    pub action:ActionReferencement,
}

impl OperateurReferencement {
    pub(crate) fn basiques() -> Vec<OperateurReferencement> {
        vec![
            //OperateurReferencement{signe:Signe::creer('!'), action:ActionReferencement::Constant},
            OperateurReferencement{signe:Signe::creer(':'), action:ActionReferencement::Enfant},
            OperateurReferencement{signe:Signe::creer('!'), action:ActionReferencement::Parent}]

    }
}