//! ============================================================================
//!  DONNÉES ET STATISTIQUES DU MANAGER
//! ============================================================================
//!
//! Ce fichier contient :
//!   1. Les STRUCTURES qui décrivent l'historique (commandes passées, services des employés).
//!   2. Un GÉNÉRATEUR de données de démonstration (`Donnees::demo`).
//!   3. Les CALCULS de statistiques (chiffre d'affaires, top produits, heures de service...).
//!   4. L'EXPORT CSV.
//!
//! Il ne contient AUCUN code de dessin : c'est de la pure logique, donc facile à TESTER
//! (voir le module `tests` en bas : `cargo test -p manager`).
//!
//! PLUS TARD, avec Neo4j : `Donnees::demo()` sera remplacée par une fonction qui lit la base
//! (crate `db`). Tous les calculs de statistiques resteront identiques.

use std::collections::BTreeMap;

use domain::{Commande, LigneCommande, Produit, Statut};

// ============================================================================
//  LES STRUCTURES
// ============================================================================

/// La période sur laquelle on regarde les statistiques.
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Periode {
    Aujourdhui,
    Semaine,
}

impl Periode {
    /// Le jour `jour` fait-il partie de la période ?
    /// Convention : jour 0 = aujourd'hui, 1 = hier, 2 = avant-hier, etc.
    pub fn contient(self, jour: u32) -> bool {
        match self {
            Periode::Aujourdhui => jour == 0,
            Periode::Semaine => jour < 7,
        }
    }

    /// Le texte affiché sur les boutons.
    pub fn libelle(self) -> &'static str {
        match self {
            Periode::Aujourdhui => "Aujourd'hui",
            Periode::Semaine => "7 derniers jours",
        }
    }
}

/// Une commande TERMINÉE (déjà remise au client), avec ses informations de suivi.
pub struct CommandeArchivee {
    /// La commande elle-même (numéro, prénom, lignes...). Type venant de la crate `domain`.
    pub commande: Commande,
    /// 0 = aujourd'hui, 1 = hier...
    pub jour: u32,
    /// Heure d'arrivée, en minutes depuis minuit (13h30 = 13 * 60 + 30 = 810).
    pub minute: u32,
    /// Minutes écoulées entre l'arrivée de la commande et sa remise au client.
    pub attente_min: u32,
    /// L'employé qui a traité la commande.
    pub employe: String,
}

/// Une période de travail d'un employé (du pointage de début au pointage de fin).
pub struct Service {
    pub employe: String,
    pub jour: u32,
    /// Minutes depuis minuit.
    pub debut: u32,
    pub fin: u32,
}

/// Les statistiques d'UN employé sur une période (résultat de `stats_employes`).
pub struct StatEmploye {
    pub nom: String,
    pub minutes_service: u32,
    pub commandes: u32,
    /// Attente moyenne (en minutes) des commandes qu'il a traitées.
    pub attente_moyenne: f64,
}

/// Toutes les données dont le manager a besoin.
pub struct Donnees {
    pub commandes: Vec<CommandeArchivee>,
    pub services: Vec<Service>,
}

// ============================================================================
//  PETITS OUTILS D'AFFICHAGE
// ============================================================================

/// 75 -> "01:15"
pub fn heure(minute: u32) -> String {
    format!("{:02}:{:02}", minute / 60, minute % 60)
}

/// 1935 -> "32 h 15"
pub fn duree(minutes: u32) -> String {
    format!("{} h {:02}", minutes / 60, minutes % 60)
}

/// 0 -> "Aujourd'hui", 1 -> "Hier", 2 -> "J-2"...
pub fn libelle_jour(jour: u32) -> String {
    match jour {
        0 => "Aujourd'hui".to_string(),
        1 => "Hier".to_string(),
        n => format!("J-{n}"),
    }
}

// ============================================================================
//  GÉNÉRATEUR DE DONNÉES DE DÉMONSTRATION
// ============================================================================

/// Générateur de nombres « au hasard » minuscule.
/// On évite d'ajouter une bibliothèque : une petite formule suffit pour une démo.
/// Avantage : avec la même graine (`Alea(42)`), on obtient TOUJOURS les mêmes données.
struct Alea(u64);

impl Alea {
    /// Nombre pseudo-aléatoire suivant.
    fn suivant(&mut self) -> u64 {
        // Formule classique « générateur congruentiel linéaire ».
        // `wrapping_mul` / `wrapping_add` : calcul qui « reboucle » au lieu de planter en cas de dépassement.
        self.0 = self.0.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
        self.0 >> 33
    }

    /// Un entier au hasard entre `min` et `max` inclus.
    fn entre(&mut self, min: u32, max: u32) -> u32 {
        min + (self.suivant() % u64::from(max - min + 1)) as u32
    }
}

/// Le menu utilisé pour fabriquer les commandes de démonstration.
fn menu_demo() -> Vec<Produit> {
    let p = |id, nom: &str, prix, cat: &str| Produit {
        id,
        nom: nom.to_string(),
        prix_centimes: prix,
        categorie: cat.to_string(),
    };
    vec![
        p(1, "Cheeseburger", 450, "Burgers"),
        p(2, "Double Burger", 600, "Burgers"),
        p(3, "Burger Végé", 550, "Burgers"),
        p(4, "Nuggets x6", 500, "Poulet"),
        p(5, "Chicken Burger", 520, "Poulet"),
        p(6, "Wrap Poulet", 480, "Poulet"),
        p(7, "Coca", 200, "Boissons"),
        p(8, "Eau", 150, "Boissons"),
        p(9, "Jus d'orange", 250, "Boissons"),
        p(10, "Glace", 300, "Desserts"),
        p(11, "Brownie", 350, "Desserts"),
        p(12, "Milkshake", 400, "Desserts"),
    ]
}

impl Donnees {
    /// Fabrique 7 jours d'activité fictive : services des employés puis commandes.
    pub fn demo() -> Self {
        let mut alea = Alea(42);
        let menu = menu_demo();
        let mut services: Vec<Service> = Vec::new();
        let mut commandes: Vec<CommandeArchivee> = Vec::new();

        // « Maintenant » aujourd'hui = 14h30 (870 minutes). Les jours passés vont jusqu'à minuit.
        let maintenant = 14 * 60 + 30;

        // --- 1. Les services (qui travaille quand) ---
        for jour in 0..7u32 {
            let fin_de_journee = if jour == 0 { maintenant } else { 24 * 60 };

            // (nom, début, fin, travaille ce jour-là ?)
            let horaires = [
                ("marc", 10 * 60, 18 * 60, true),
                ("lea", 11 * 60, 19 * 60, jour % 4 != 2), // lea est absente certains jours
                ("sara", 17 * 60, 23 * 60, jour % 3 != 1), // sara travaille le soir
            ];
            for (nom, debut, fin, travaille) in horaires {
                // On ignore les services absents ou qui n'ont pas encore commencé.
                if !travaille || debut >= fin_de_journee {
                    continue;
                }
                services.push(Service {
                    employe: nom.to_string(),
                    jour,
                    debut,
                    // `.min(...)` : aujourd'hui, un service en cours s'arrête à « maintenant ».
                    fin: fin.min(fin_de_journee),
                });
            }
        }

        // --- 2. Les commandes ---
        let mut numero_par_jour: BTreeMap<u32, u32> = BTreeMap::new();

        for jour in 0..7u32 {
            let limite = if jour == 0 { maintenant } else { 23 * 60 };
            let nombre = alea.entre(70, 130);

            for _ in 0..nombre {
                // Heure d'arrivée : 45 % au déjeuner, 35 % au dîner, 20 % le reste de la journée.
                let tirage = alea.entre(1, 100);
                let minute = if tirage <= 45 {
                    alea.entre(11 * 60 + 30, 14 * 60) // 11h30 - 14h00
                } else if tirage <= 80 {
                    alea.entre(18 * 60 + 30, 21 * 60 + 30) // 18h30 - 21h30
                } else {
                    alea.entre(10 * 60, 22 * 60)
                };
                if minute > limite {
                    continue; // commande « dans le futur » pour aujourd'hui : on l'ignore
                }

                // Qui travaille à cette heure-là ? On choisit l'un d'eux au hasard.
                let presents: Vec<&Service> = services
                    .iter()
                    .filter(|s| s.jour == jour && s.debut <= minute && minute < s.fin)
                    .collect();
                let employe = if presents.is_empty() {
                    "marc".to_string()
                } else {
                    presents[alea.entre(0, presents.len() as u32 - 1) as usize].employe.clone()
                };

                // Le contenu : 1 à 4 produits, 1 à 3 exemplaires chacun.
                let mut lignes: Vec<LigneCommande> = Vec::new();
                for _ in 0..alea.entre(1, 4) {
                    let produit = menu[alea.entre(0, menu.len() as u32 - 1) as usize].clone();
                    // Si le produit est déjà dans la commande, on ne le remet pas.
                    if lignes.iter().any(|l| l.produit.id == produit.id) {
                        continue;
                    }
                    lignes.push(LigneCommande { produit, quantite: alea.entre(1, 3) });
                }

                // Aux heures de pointe, l'attente est plus longue.
                let pointe = (11 * 60 + 30..14 * 60).contains(&minute) || (18 * 60 + 30..21 * 60 + 30).contains(&minute);
                let attente_min = alea.entre(2, 7) + if pointe { alea.entre(1, 6) } else { 0 };

                // Numéro de commande : repart de 1 chaque jour.
                let compteur = numero_par_jour.entry(jour).or_insert(0);
                *compteur += 1;

                const PRENOMS: [&str; 10] = [
                    "Awa", "Kofi", "Sara", "Paul", "Léa", "Moussa", "Inès", "Hugo", "Fatou", "Noah",
                ];
                commandes.push(CommandeArchivee {
                    commande: Commande {
                        numero: *compteur,
                        nom_client: PRENOMS[alea.entre(0, 9) as usize].to_string(),
                        statut: Statut::Remise,
                        lignes,
                    },
                    jour,
                    minute,
                    attente_min,
                    employe,
                });
            }
        }

        // On trie : les plus récentes d'abord (jour 0 avant jour 1, et heure décroissante).
        commandes.sort_by(|a, b| a.jour.cmp(&b.jour).then(b.minute.cmp(&a.minute)));

        Donnees { commandes, services }
    }
}

// ============================================================================
//  LES STATISTIQUES
// ============================================================================

impl Donnees {
    /// Les commandes d'une période.
    /// `impl Iterator<...>` : on renvoie « quelque chose qu'on peut parcourir »,
    /// sans fabriquer de nouvelle liste (c'est plus économe).
    pub fn commandes_periode(&self, periode: Periode) -> impl Iterator<Item = &CommandeArchivee> {
        self.commandes.iter().filter(move |c| periode.contient(c.jour))
    }

    /// Nombre de commandes.
    pub fn nombre_commandes(&self, periode: Periode) -> usize {
        self.commandes_periode(periode).count()
    }

    /// Chiffre d'affaires en centimes.
    pub fn chiffre_affaires(&self, periode: Periode) -> i64 {
        self.commandes_periode(periode).map(|c| c.commande.total_centimes()).sum()
    }

    /// Montant moyen d'une commande, en centimes (0 s'il n'y a aucune commande).
    pub fn panier_moyen(&self, periode: Periode) -> i64 {
        let nombre = self.nombre_commandes(periode) as i64;
        if nombre == 0 {
            0 // on évite la division par zéro
        } else {
            self.chiffre_affaires(periode) / nombre
        }
    }

    /// Attente moyenne en minutes.
    pub fn attente_moyenne(&self, periode: Periode) -> f64 {
        let nombre = self.nombre_commandes(periode);
        if nombre == 0 {
            return 0.0;
        }
        let total: u32 = self.commandes_periode(periode).map(|c| c.attente_min).sum();
        f64::from(total) / nombre as f64
    }

    /// Chiffre d'affaires de chacun des 7 derniers jours, du plus ancien au plus récent.
    /// Résultat : liste de (jour, centimes).
    pub fn ca_par_jour(&self) -> Vec<(u32, i64)> {
        (0..7u32)
            .rev() // 6, 5, 4, ... 0 : l'ordre chronologique
            .map(|jour| {
                let ca = self
                    .commandes
                    .iter()
                    .filter(|c| c.jour == jour)
                    .map(|c| c.commande.total_centimes())
                    .sum();
                (jour, ca)
            })
            .collect()
    }

    /// Nombre de commandes reçues pour chaque heure de la journée (0h à 23h).
    pub fn commandes_par_heure(&self, periode: Periode) -> [u32; 24] {
        let mut resultat = [0u32; 24];
        for c in self.commandes_periode(periode) {
            resultat[(c.minute / 60) as usize] += 1;
        }
        resultat
    }

    /// Chiffre d'affaires par catégorie, du plus grand au plus petit.
    pub fn ca_par_categorie(&self, periode: Periode) -> Vec<(String, i64)> {
        // `BTreeMap` : un dictionnaire (clé -> valeur) trié par clé.
        let mut totaux: BTreeMap<String, i64> = BTreeMap::new();
        for c in self.commandes_periode(periode) {
            for ligne in &c.commande.lignes {
                // `.entry(clé).or_insert(0)` : récupère la valeur, ou la crée à 0 si absente.
                *totaux.entry(ligne.produit.categorie.clone()).or_insert(0) += ligne.sous_total();
            }
        }
        let mut liste: Vec<(String, i64)> = totaux.into_iter().collect();
        liste.sort_by(|a, b| b.1.cmp(&a.1)); // tri décroissant sur le montant
        liste
    }

    /// Les `n` produits les plus vendus : (nom, quantité vendue, chiffre d'affaires).
    pub fn top_produits(&self, periode: Periode, n: usize) -> Vec<(String, u32, i64)> {
        let mut totaux: BTreeMap<String, (u32, i64)> = BTreeMap::new();
        for c in self.commandes_periode(periode) {
            for ligne in &c.commande.lignes {
                let entree = totaux.entry(ligne.produit.nom.clone()).or_insert((0, 0));
                entree.0 += ligne.quantite;
                entree.1 += ligne.sous_total();
            }
        }
        let mut liste: Vec<(String, u32, i64)> =
            totaux.into_iter().map(|(nom, (qte, ca))| (nom, qte, ca)).collect();
        liste.sort_by(|a, b| b.1.cmp(&a.1));
        liste.truncate(n); // ne garde que les n premiers
        liste
    }

    /// Les statistiques de chaque employé : heures de service, commandes, attente moyenne.
    pub fn stats_employes(&self, periode: Periode) -> Vec<StatEmploye> {
        // Pour chaque employé : (minutes de service, nombre de commandes, total des attentes).
        let mut totaux: BTreeMap<String, (u32, u32, u32)> = BTreeMap::new();

        for s in self.services.iter().filter(|s| periode.contient(s.jour)) {
            totaux.entry(s.employe.clone()).or_insert((0, 0, 0)).0 += s.fin - s.debut;
        }
        for c in self.commandes_periode(periode) {
            let entree = totaux.entry(c.employe.clone()).or_insert((0, 0, 0));
            entree.1 += 1;
            entree.2 += c.attente_min;
        }

        let mut liste: Vec<StatEmploye> = totaux
            .into_iter()
            .map(|(nom, (minutes_service, commandes, somme_attentes))| StatEmploye {
                nom,
                minutes_service,
                commandes,
                attente_moyenne: if commandes == 0 {
                    0.0
                } else {
                    f64::from(somme_attentes) / f64::from(commandes)
                },
            })
            .collect();
        liste.sort_by(|a, b| b.minutes_service.cmp(&a.minutes_service));
        liste
    }
}

// ============================================================================
//  EXPORT CSV
// ============================================================================

/// Prépare un texte pour une cellule CSV.
///  - Si le texte contient `;`, `"` ou un retour à la ligne, on l'entoure de guillemets.
///  - Si le texte commence par `=`, `+`, `-` ou `@`, Excel pourrait l'exécuter comme une FORMULE.
///    Le prénom est saisi par le client : il pourrait donc écrire `=...` pour piéger le manager.
///    On neutralise en ajoutant une apostrophe devant.
pub fn echapper_csv(texte: &str) -> String {
    let mut texte = texte.to_string();
    if texte.starts_with(['=', '+', '-', '@']) {
        texte.insert(0, '\'');
    }
    if texte.contains([';', '"', '\n']) {
        format!("\"{}\"", texte.replace('"', "\"\""))
    } else {
        texte
    }
}

impl Donnees {
    /// Construit le contenu d'un fichier CSV (séparateur `;`, adapté à Excel en français).
    pub fn export_csv(&self, periode: Periode) -> String {
        // `\u{feff}` = marque spéciale en début de fichier : Excel affiche ainsi bien les accents.
        let mut csv = String::from("\u{feff}Numero;Client;Jour;Heure;Employe;Articles;Total (EUR);Attente (min)\n");

        for c in self.commandes_periode(periode) {
            // Les articles sous la forme « 2 x Cheeseburger, 1 x Coca ».
            let articles = c
                .commande
                .lignes
                .iter()
                .map(|l| format!("{} x {}", l.quantite, l.produit.nom))
                .collect::<Vec<_>>()
                .join(", ");

            let total = c.commande.total_centimes();
            csv.push_str(&format!(
                "{};{};{};{};{};{};{}.{:02};{}\n",
                c.commande.numero,
                echapper_csv(&c.commande.nom_client),
                libelle_jour(c.jour),
                heure(c.minute),
                echapper_csv(&c.employe),
                echapper_csv(&articles),
                total / 100,
                total % 100,
                c.attente_min,
            ));
        }
        csv
    }
}

// ============================================================================
//  TESTS (lance-les avec : cargo test -p manager)
// ============================================================================

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn les_donnees_de_demo_ne_sont_pas_vides() {
        let d = Donnees::demo();
        assert!(d.nombre_commandes(Periode::Aujourdhui) > 0);
        assert!(d.nombre_commandes(Periode::Semaine) > d.nombre_commandes(Periode::Aujourdhui));
        assert!(!d.services.is_empty());
    }

    #[test]
    fn la_somme_des_categories_egale_le_chiffre_d_affaires() {
        let d = Donnees::demo();
        for periode in [Periode::Aujourdhui, Periode::Semaine] {
            let somme: i64 = d.ca_par_categorie(periode).iter().map(|(_, ca)| ca).sum();
            assert_eq!(somme, d.chiffre_affaires(periode));
        }
    }

    #[test]
    fn la_somme_des_jours_egale_le_chiffre_d_affaires_de_la_semaine() {
        let d = Donnees::demo();
        let somme: i64 = d.ca_par_jour().iter().map(|(_, ca)| ca).sum();
        assert_eq!(somme, d.chiffre_affaires(Periode::Semaine));
    }

    #[test]
    fn les_commandes_des_employes_s_additionnent() {
        let d = Donnees::demo();
        let somme: u32 = d.stats_employes(Periode::Semaine).iter().map(|e| e.commandes).sum();
        assert_eq!(somme as usize, d.nombre_commandes(Periode::Semaine));
    }

    #[test]
    fn formats() {
        assert_eq!(heure(75), "01:15");
        assert_eq!(duree(1935), "32 h 15");
        assert_eq!(libelle_jour(1), "Hier");
    }

    #[test]
    fn le_csv_neutralise_les_formules() {
        assert_eq!(echapper_csv("=1+1"), "'=1+1");
        assert_eq!(echapper_csv("a;b"), "\"a;b\"");
        assert_eq!(echapper_csv("Awa"), "Awa");
    }
}
