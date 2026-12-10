mod compte;
pub use compte::{valider_identifiant, valider_mot_de_passe, Role};

/// Les étapes de la vie d'une commande.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Statut {
    EnAttente,
    EnPreparation,
    Prete,
    Remise,
}

impl Statut {
    /// L'étape suivante, ou `None` si la commande est terminée.
    pub fn suivant(self) -> Option<Statut> {
        match self {
            Statut::EnAttente => Some(Statut::EnPreparation),
            Statut::EnPreparation => Some(Statut::Prete),
            Statut::Prete => Some(Statut::Remise),
            Statut::Remise => None,
        }
    }

    pub fn libelle(self) -> &'static str {
        match self {
            Statut::EnAttente => "En attente",
            Statut::EnPreparation => "En préparation",
            Statut::Prete => "Prête",
            Statut::Remise => "Remise",
        }
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct Produit {
    pub id: i64,
    pub nom: String,
    pub prix_centimes: i64, // 450 = 4,50 €
    pub categorie: String,
}

#[derive(Debug, Clone, PartialEq)]
pub struct LigneCommande {
    pub produit: Produit,
    pub quantite: u32,
}

impl LigneCommande {
    pub fn sous_total(&self) -> i64 {
        self.produit.prix_centimes * self.quantite as i64
    }
}

#[derive(Debug, Clone)]
pub struct Commande {
    pub numero: u32,
    pub nom_client: String,
    pub statut: Statut,
    pub lignes: Vec<LigneCommande>,
}

impl Commande {
    pub fn total_centimes(&self) -> i64 {
        self.lignes.iter().map(|l| l.sous_total()).sum()
    }
}

/// 1100 -> "11,00 €"
pub fn formater_prix(centimes: i64) -> String {
    format!("{},{:02} €", centimes / 100, centimes % 100)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn burger() -> Produit {
        Produit { id: 1, nom: "Cheeseburger".into(), prix_centimes: 450, categorie: "Burgers".into() }
    }

    #[test]
    fn le_total_est_correct() {
        let commande = Commande {
            numero: 1,
            nom_client: "Awa".into(),
            statut: Statut::EnAttente,
            lignes: vec![LigneCommande { produit: burger(), quantite: 2 }],
        };
        assert_eq!(commande.total_centimes(), 900);
        assert_eq!(formater_prix(900), "9,00 €");
    }

    #[test]
    fn les_statuts_s_enchainent() {
        assert_eq!(Statut::EnAttente.suivant(), Some(Statut::EnPreparation));
        assert_eq!(Statut::Remise.suivant(), None);
    }
}