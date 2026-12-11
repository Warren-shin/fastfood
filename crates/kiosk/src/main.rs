//! ============================================================================
//!  KIOSK : la borne de commande du client (façon McDonald's)
//! ============================================================================
//!
//! PARCOURS DU CLIENT (3 écrans, voir l'enum `Ecran`) :
//!
//!   1. ACCUEIL       : un gros bouton « Commencer ma commande ».
//!   2. MENU          : catégories + produits à gauche, panier + prénom à droite.
//!   3. CONFIRMATION  : « Merci ! Votre numéro est le 12 », puis retour auto à l'accueil.
//!
//! COMMENT LIRE CE FICHIER :
//!   - En haut : les réglages faciles à modifier (constantes).
//!   - Ensuite : le menu de démonstration (`menu_demo`).
//!   - Ensuite : l'état de l'application (struct `App`) = tout ce que le programme « retient ».
//!   - Ensuite : la logique (méthodes de `impl App`) puis le dessin des écrans.
//!   - À la fin : `main` qui ouvre la fenêtre.
//!
//! IDÉE CLÉ D'EGUI : la fonction `ui()` est rappelée environ 60 fois par seconde.
//! À chaque appel on REDESSINE tout l'écran à partir de l'état (`App`).
//! Cliquer sur un bouton ne modifie pas l'écran directement : cela modifie l'ÉTAT,
//! et c'est le prochain redessin qui montre le changement.

use std::time::{Duration, Instant};

use domain::{formater_prix, Commande, LigneCommande, Produit, Statut};
use eframe::egui;
use ui::couleurs;

// ============================================================================
//  RÉGLAGES (modifie ces valeurs pour changer le comportement de la borne)
// ============================================================================

/// Si le client ne touche à rien pendant ce temps, on revient à l'accueil.
const DELAI_INACTIVITE: Duration = Duration::from_secs(90);

/// Temps d'affichage de l'écran de confirmation avant le retour à l'accueil.
const DELAI_CONFIRMATION: Duration = Duration::from_secs(10);

/// Longueur maximale du prénom saisi par le client.
const PRENOM_MAX: usize = 20;

/// Quantité maximale d'un même produit dans le panier.
const QUANTITE_MAX: u32 = 20;

/// Largeur de la colonne « panier » à droite (en pixels).
const LARGEUR_PANIER: f32 = 400.0;

/// Largeur d'une carte produit (en pixels).
const LARGEUR_CARTE: f32 = 200.0;

/// Les catégories, dans l'ordre d'affichage des onglets.
/// Le texte doit être IDENTIQUE à la catégorie écrite dans `menu_demo`.
const CATEGORIES: [&str; 4] = ["Burgers", "Poulet", "Boissons", "Desserts"];

// ============================================================================
//  LE MENU DE DÉMONSTRATION
// ============================================================================

/// Petite fonction utilitaire pour créer un `Produit` en une ligne.
/// `nom: &str` est un texte emprunté ; `.to_string()` en fait un `String` que le produit possède.
fn produit(id: i64, nom: &str, prix_centimes: i64, categorie: &str) -> Produit {
    Produit {
        id,
        nom: nom.to_string(),
        prix_centimes, // écrire `prix_centimes` seul = `prix_centimes: prix_centimes`
        categorie: categorie.to_string(),
    }
}

/// Le menu en dur. PROVISOIRE : plus tard, il viendra de Neo4j (crate `db`).
/// Les prix sont en CENTIMES : 450 = 4,50 €.
fn menu_demo() -> Vec<Produit> {
    vec![
        // Burgers
        produit(1, "Cheeseburger", 450, "Burgers"),
        produit(2, "Double Burger", 600, "Burgers"),
        produit(3, "Burger Végé", 550, "Burgers"),
        // Poulet
        produit(4, "Nuggets x6", 500, "Poulet"),
        produit(5, "Chicken Burger", 520, "Poulet"),
        produit(6, "Wrap Poulet", 480, "Poulet"),
        // Boissons
        produit(7, "Coca", 200, "Boissons"),
        produit(8, "Eau", 150, "Boissons"),
        produit(9, "Jus d'orange", 250, "Boissons"),
        // Desserts
        produit(10, "Glace", 300, "Desserts"),
        produit(11, "Brownie", 350, "Desserts"),
        produit(12, "Milkshake", 400, "Desserts"),
    ]
}

// ============================================================================
//  LES ÉCRANS ET LES ACTIONS
// ============================================================================

/// L'écran affiché. Un seul est actif à la fois (c'est une « machine à états »).
#[derive(Clone, Copy, PartialEq)]
enum Ecran {
    Accueil,
    Menu,
    Confirmation,
}

/// Les choses que le client peut faire en cliquant.
///
/// POURQUOI UN ENUM ? Quand on dessine les boutons, on est en train de LIRE le menu
/// ou le panier. Rust interdit de les MODIFIER en même temps (règle d'ownership).
/// Solution : pendant le dessin on se contente de NOTER l'action demandée,
/// puis on l'applique juste après, une fois le dessin terminé (voir `appliquer`).
enum Action {
    /// Ajouter le produit n°i du MENU au panier.
    Ajouter(usize),
    /// Augmenter de 1 la quantité de la ligne n°i du PANIER.
    Augmenter(usize),
    /// Diminuer de 1 la quantité de la ligne n°i du PANIER (la retire si elle arrive à 0).
    Diminuer(usize),
    /// Supprimer entièrement la ligne n°i du PANIER.
    Retirer(usize),
    /// Valider la commande.
    Valider,
}

// ============================================================================
//  L'ÉTAT DE L'APPLICATION : tout ce que le programme retient entre deux redessins
// ============================================================================

struct App {
    /// Quel écran est affiché.
    ecran: Ecran,

    /// Tous les produits proposés.
    menu: Vec<Produit>,

    /// Indice (dans `CATEGORIES`) de l'onglet sélectionné. 0 = « Burgers ».
    categorie: usize,

    /// Le panier : une liste de lignes (produit + quantité).
    panier: Vec<LigneCommande>,

    /// Le prénom tapé par le client.
    prenom: String,

    /// Message d'erreur à afficher dans le panier (vide = aucune erreur).
    erreur: String,

    /// Numéro que recevra la PROCHAINE commande.
    prochain_numero: u32,

    /// La dernière commande validée (pour l'écran de confirmation).
    derniere_commande: Option<Commande>,

    /// Toutes les commandes validées depuis le lancement.
    /// PROVISOIRE : plus tard, on les enverra dans Neo4j pour que l'écran serveur les reçoive.
    commandes_envoyees: Vec<Commande>,

    /// Dernier moment où le client a touché l'écran (pour le retour auto à l'accueil).
    derniere_activite: Instant,

    /// Moment où l'écran de confirmation est apparu.
    confirmation_depuis: Instant,
}

impl Default for App {
    /// Valeurs de départ au lancement du programme.
    fn default() -> Self {
        Self {
            ecran: Ecran::Accueil,
            menu: menu_demo(),
            categorie: 0,
            panier: Vec::new(),
            prenom: String::new(),
            erreur: String::new(),
            prochain_numero: 1,
            derniere_commande: None,
            commandes_envoyees: Vec::new(),
            derniere_activite: Instant::now(),
            confirmation_depuis: Instant::now(),
        }
    }
}

// ============================================================================
//  LA LOGIQUE (ce que fait l'application, sans dessin)
// ============================================================================

impl App {
    /// Total du panier en centimes.
    /// `.iter()` parcourt les lignes, `.map(...)` calcule le sous-total de chacune,
    /// `.sum()` additionne le tout.
    fn total_centimes(&self) -> i64 {
        self.panier.iter().map(|ligne| ligne.sous_total()).sum()
    }

    /// Remet la borne à zéro et revient à l'accueil (prête pour le client suivant).
    fn reinitialiser(&mut self) {
        self.panier.clear(); // vide le panier
        self.prenom.clear(); // efface le prénom
        self.erreur.clear(); // efface le message d'erreur
        self.categorie = 0; // revient à l'onglet « Burgers »
        self.ecran = Ecran::Accueil;
    }

    /// Démarre une nouvelle commande (clic sur « Commencer »).
    fn demarrer(&mut self) {
        self.reinitialiser();
        self.ecran = Ecran::Menu;
        self.derniere_activite = Instant::now();
    }

    /// Applique UNE action demandée par le client (voir l'enum `Action`).
    fn appliquer(&mut self, action: Action) {
        // `match` : on regarde quelle variante d'`Action` on a reçue.
        match action {
            Action::Ajouter(index_menu) => {
                let produit = &self.menu[index_menu];

                // Le produit est-il déjà dans le panier ? `.find` cherche la première ligne
                // dont l'id correspond. `iter_mut` permet de MODIFIER la ligne trouvée.
                if let Some(ligne) = self.panier.iter_mut().find(|l| l.produit.id == produit.id) {
                    // Oui : on augmente la quantité (sans dépasser le maximum).
                    if ligne.quantite < QUANTITE_MAX {
                        ligne.quantite += 1;
                    }
                } else {
                    // Non : on ajoute une nouvelle ligne avec quantité 1.
                    // `.clone()` copie le produit pour que le panier ait sa propre copie.
                    self.panier.push(LigneCommande {
                        produit: produit.clone(),
                        quantite: 1,
                    });
                }
            }

            Action::Augmenter(i) => {
                if self.panier[i].quantite < QUANTITE_MAX {
                    self.panier[i].quantite += 1;
                }
            }

            Action::Diminuer(i) => {
                if self.panier[i].quantite > 1 {
                    self.panier[i].quantite -= 1;
                } else {
                    // Quantité 1 et on diminue : on retire la ligne.
                    self.panier.remove(i);
                }
            }

            Action::Retirer(i) => {
                self.panier.remove(i);
            }

            Action::Valider => self.valider_commande(),
        }
    }

    /// Vérifie le prénom et le panier, puis enregistre la commande.
    fn valider_commande(&mut self) {
        // `.trim()` enlève les espaces au début et à la fin.
        let prenom = self.prenom.trim().to_string();

        // Vérifications : on s'arrête avec `return` dès qu'il y a un problème.
        if self.panier.is_empty() {
            self.erreur = "Votre panier est vide".to_string();
            return;
        }
        if prenom.is_empty() {
            self.erreur = "Veuillez saisir votre prénom".to_string();
            return;
        }
        if prenom.chars().count() > PRENOM_MAX {
            self.erreur = format!("Le prénom ne doit pas dépasser {PRENOM_MAX} caractères");
            return;
        }

        // Tout est bon : on construit la commande.
        let commande = Commande {
            numero: self.prochain_numero,
            nom_client: prenom,
            statut: Statut::EnAttente,
            // `std::mem::take` DÉPLACE le panier dans la commande et laisse un panier
            // vide à sa place. On évite ainsi de copier toute la liste.
            lignes: std::mem::take(&mut self.panier),
        };

        // Plus tard : appeler `db::creer_commande(&commande)` pour l'envoyer dans Neo4j.
        self.commandes_envoyees.push(commande.clone());
        self.derniere_commande = Some(commande);

        self.prochain_numero += 1;
        self.prenom.clear();
        self.erreur.clear();
        self.ecran = Ecran::Confirmation;
        self.confirmation_depuis = Instant::now();
    }
}

// ============================================================================
//  LE DESSIN DES ÉCRANS
// ============================================================================

impl App {
    // ------------------------------------------------------------------
    //  ÉCRAN 1 : ACCUEIL
    // ------------------------------------------------------------------
    fn ecran_accueil(&mut self, ui: &mut egui::Ui) {
        // `vertical_centered` centre tout ce qu'on dessine horizontalement.
        ui.vertical_centered(|ui| {
            ui.add_space(120.0); // espace vide en pixels

            ui.label(egui::RichText::new("Bienvenue !").size(56.0).strong());
            ui.label(
                egui::RichText::new("Composez votre menu en quelques clics")
                    .size(22.0)
                    .color(couleurs::TEXTE_DISCRET),
            );
            ui.add_space(50.0);

            // `bouton_primaire` vient de la crate `ui` (bouton bleu plein).
            // `.clicked()` vaut `true` seulement au moment du clic.
            if ui::bouton_primaire(ui, "Commencer ma commande", 420.0).clicked() {
                self.demarrer();
            }
        });
    }

    // ------------------------------------------------------------------
    //  ÉCRAN 2 : MENU (partie gauche : catégories et produits)
    // ------------------------------------------------------------------

    /// Dessine les onglets et la grille de produits.
    /// Retourne `Some(action)` si le client a cliqué sur « Ajouter », sinon `None`.
    fn zone_produits(&mut self, ui: &mut egui::Ui) -> Option<Action> {
        // L'action demandée pendant ce dessin (aucune pour l'instant).
        let mut action: Option<Action> = None;

        // --- Les onglets de catégories ---
        ui.horizontal(|ui| {
            // `.enumerate()` donne (indice, élément) pour chaque catégorie.
            for (i, nom) in CATEGORIES.iter().enumerate() {
                if i == self.categorie {
                    // Onglet actif : bouton bleu plein (rien ne se passe au clic).
                    ui::bouton_primaire(ui, nom, 150.0);
                } else if ui::bouton_secondaire(ui, nom, 150.0).clicked() {
                    // Autre onglet : bouton contour. Au clic on change de catégorie.
                    self.categorie = i;
                }
            }
        });
        ui.add_space(6.0);

        // --- La grille de produits (défilable si elle dépasse l'écran) ---
        let categorie_choisie = CATEGORIES[self.categorie];

        egui::ScrollArea::vertical().auto_shrink([false, false]).show(ui, |ui| {
            // `horizontal_wrapped` place les cartes côte à côte et passe à la ligne
            // automatiquement quand il n'y a plus de place.
            ui.horizontal_wrapped(|ui| {
                for (i, produit) in self.menu.iter().enumerate() {
                    // On n'affiche que les produits de la catégorie choisie.
                    if produit.categorie != categorie_choisie {
                        continue; // passe au produit suivant
                    }
                    if carte_produit(ui, produit) {
                        // `i` est la position du produit dans `self.menu` : c'est ce
                        // que `Action::Ajouter` attend.
                        action = Some(Action::Ajouter(i));
                    }
                }
            });
        });

        action
    }

    // ------------------------------------------------------------------
    //  ÉCRAN 2 : MENU (partie droite : panier, prénom, bouton Commander)
    // ------------------------------------------------------------------

    /// Dessine le panier. Retourne l'action demandée (+, -, retirer, valider).
    fn zone_panier(&mut self, ui: &mut egui::Ui) -> Option<Action> {
        let mut action: Option<Action> = None;

        ui.heading("Mon panier");
        ui.add_space(4.0);

        // --- Les lignes du panier ---
        if self.panier.is_empty() {
            ui.label(egui::RichText::new("Votre panier est vide").color(couleurs::TEXTE_DISCRET));
        }

        // Hauteur maximale de la liste : au-delà, on peut faire défiler.
        egui::ScrollArea::vertical().max_height(330.0).show(ui, |ui| {
            for (i, ligne) in self.panier.iter().enumerate() {
                // Une ligne = nom + sous-total, puis les boutons de quantité.
                ui.horizontal(|ui| {
                    ui.label(egui::RichText::new(&ligne.produit.nom).strong());
                    // On pousse le prix à droite.
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        ui.label(formater_prix(ligne.sous_total()));
                    });
                });

                ui.horizontal(|ui| {
                    // Petit bouton « - » (taille fixe 36 x 32).
                    if ui.add_sized([36.0, 32.0], egui::Button::new("-")).clicked() {
                        action = Some(Action::Diminuer(i));
                    }
                    ui.label(egui::RichText::new(ligne.quantite.to_string()).size(18.0).strong());
                    if ui.add_sized([36.0, 32.0], egui::Button::new("+")).clicked() {
                        action = Some(Action::Augmenter(i));
                    }
                    if ui.add_sized([90.0, 32.0], egui::Button::new("Retirer")).clicked() {
                        action = Some(Action::Retirer(i));
                    }
                });
                ui.separator(); // trait horizontal entre deux lignes
            }
        });

        // --- Le total ---
        ui.add_space(6.0);
        ui.horizontal(|ui| {
            ui.label(egui::RichText::new("Total").size(22.0).strong());
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                ui.label(
                    egui::RichText::new(formater_prix(self.total_centimes()))
                        .size(26.0)
                        .strong()
                        .color(couleurs::PRIMAIRE),
                );
            });
        });

        // --- Le prénom ---
        ui::libelle(ui, "Votre prénom");
        let largeur = ui.available_width();
        // `&mut self.prenom` : le champ modifie directement la variable `prenom` de l'état.
        ui::champ(ui, &mut self.prenom, "Pour vous appeler quand c'est prêt", false, largeur);

        // --- Le bouton Commander ---
        // `add_enabled_ui(condition, ...)` : le bouton est grisé et inactif si la condition est fausse.
        let panier_rempli = !self.panier.is_empty();
        ui.add_enabled_ui(panier_rempli, |ui| {
            if ui::bouton_primaire(ui, "Commander", largeur).clicked() {
                action = Some(Action::Valider);
            }
        });

        // Message d'erreur éventuel (n'affiche rien si le texte est vide).
        ui::alerte_erreur(ui, &self.erreur, largeur);

        action
    }

    // ------------------------------------------------------------------
    //  ÉCRAN 3 : CONFIRMATION
    // ------------------------------------------------------------------
    fn ecran_confirmation(&mut self, ui: &mut egui::Ui) {
        // Secondes restantes avant le retour automatique.
        // `saturating_sub` : soustraction qui s'arrête à 0 au lieu de planter si le résultat est négatif.
        let restant = DELAI_CONFIRMATION
            .saturating_sub(self.confirmation_depuis.elapsed())
            .as_secs()
            + 1;

        // Le client peut demander une nouvelle commande tout de suite.
        let mut nouvelle = false;

        // `if let Some(c) = &self.derniere_commande` : on ne dessine que si une commande existe.
        if let Some(commande) = &self.derniere_commande {
            ui.vertical_centered(|ui| {
                ui.add_space(70.0);
                ui::carte(ui, |ui| {
                    ui.set_width(460.0);
                    ui.vertical_centered(|ui| {
                        ui.label(egui::RichText::new("Merci !").size(40.0).strong());
                        ui.label(egui::RichText::new(&commande.nom_client).size(30.0));
                        ui.add_space(10.0);

                        ui.label(egui::RichText::new("Votre numéro de commande").color(couleurs::TEXTE_DISCRET));
                        ui.label(
                            egui::RichText::new(format!("{}", commande.numero))
                                .size(90.0)
                                .strong()
                                .color(couleurs::PRIMAIRE),
                        );
                        ui.label(format!("Total : {}", formater_prix(commande.total_centimes())));
                        ui.add_space(10.0);

                        ui.label(
                            egui::RichText::new("Nous vous appellerons dès que votre commande est prête.")
                                .color(couleurs::TEXTE_DISCRET),
                        );
                        ui.add_space(10.0);

                        if ui::bouton_primaire(ui, "Nouvelle commande", 300.0).clicked() {
                            nouvelle = true;
                        }
                        ui.label(
                            egui::RichText::new(format!("Retour à l'accueil dans {restant} s"))
                                .color(couleurs::TEXTE_DISCRET),
                        );
                    });
                });
            });
        }

        if nouvelle {
            self.demarrer();
        }
    }
}

/// Dessine la carte d'UN produit. Retourne `true` si on a cliqué sur « Ajouter ».
/// (Fonction « libre » : elle n'a pas besoin de `self`.)
fn carte_produit(ui: &mut egui::Ui, produit: &Produit) -> bool {
    let mut clique = false;

    // `Frame` = un cadre : fond blanc, bordure fine, coins arrondis, marges intérieures.
    egui::Frame::new()
        .fill(couleurs::BLANC)
        .stroke(egui::Stroke::new(1.0, couleurs::BORDURE))
        .corner_radius(egui::CornerRadius::same(8))
        .inner_margin(egui::Margin::same(14))
        .show(ui, |ui| {
            ui.set_width(LARGEUR_CARTE);
            ui.set_min_height(110.0); // toutes les cartes ont la même hauteur minimale

            ui.label(egui::RichText::new(&produit.nom).size(20.0).strong());
            ui.label(
                egui::RichText::new(formater_prix(produit.prix_centimes))
                    .size(18.0)
                    .color(couleurs::PRIMAIRE),
            );
            ui.add_space(6.0);

            clique = ui::bouton_primaire(ui, "Ajouter", LARGEUR_CARTE).clicked();
        });

    clique
}

// ============================================================================
//  LE CŒUR D'EGUI : `ui()` est appelée ~60 fois par seconde
// ============================================================================

impl eframe::App for App {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        // --- 1. Détecter si le client a touché à quelque chose ---
        // `i.events` contient les clics, mouvements de souris, touches... depuis le dernier redessin.
        if ui.input(|i| !i.events.is_empty()) {
            self.derniere_activite = Instant::now();
        }

        // --- 2. Retours automatiques à l'accueil ---
        // Client parti en plein milieu d'une commande.
        if self.ecran == Ecran::Menu && self.derniere_activite.elapsed() > DELAI_INACTIVITE {
            self.reinitialiser();
        }
        // Fin du délai de l'écran de confirmation.
        if self.ecran == Ecran::Confirmation && self.confirmation_depuis.elapsed() > DELAI_CONFIRMATION {
            self.reinitialiser();
        }
        // Sans événement, egui ne redessine pas : on demande un redessin chaque seconde
        // pour que les compteurs de temps avancent.
        ui.ctx().request_repaint_after(Duration::from_secs(1));

        // --- 3. La barre bleue du haut ---
        let mut annuler = false;
        egui::Panel::top("navbar").frame(egui::Frame::new()).show(ui, |ui| {
            ui::barre_navigation(ui, |ui| {
                ui::titre_navbar(ui, "Fast Food");

                // Le bouton « Annuler » n'existe que sur l'écran du menu.
                if self.ecran == Ecran::Menu {
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        if ui::bouton_secondaire(ui, "Annuler la commande", 220.0).clicked() {
                            annuler = true;
                        }
                    });
                }
            });
        });

        // --- 4. Le contenu, selon l'écran actif ---
        // `action` recevra ce que le client a demandé (ou rien).
        let mut action: Option<Action> = None;

        match self.ecran {
            Ecran::Accueil => {
                egui::CentralPanel::default().show(ui, |ui| self.ecran_accueil(ui));
            }
            Ecran::Menu => {
                // Le panier est un panneau fixé à droite : on le déclare AVANT le panneau central.
                egui::Panel::right("panier")
                    .exact_size(LARGEUR_PANIER)
                    .resizable(false)
                    .frame(
                        egui::Frame::new()
                            .fill(couleurs::BLANC)
                            .stroke(egui::Stroke::new(1.0, couleurs::BORDURE))
                            .inner_margin(egui::Margin::same(20)),
                    )
                    .show(ui, |ui| {
                        // `.or(...)` : garde l'action déjà trouvée, sinon prend la nouvelle.
                        action = action.take().or(self.zone_panier(ui));
                    });

                egui::CentralPanel::default().show(ui, |ui| {
                    action = action.take().or(self.zone_produits(ui));
                });
            }
            Ecran::Confirmation => {
                egui::CentralPanel::default().show(ui, |ui| self.ecran_confirmation(ui));
            }
        }

        // --- 5. Appliquer ce que le client a demandé ---
        // On le fait ICI, après le dessin, pour respecter les règles d'emprunt de Rust.
        if let Some(action) = action {
            self.erreur.clear(); // une nouvelle action efface l'ancien message d'erreur
            self.appliquer(action);
        }
        if annuler {
            self.reinitialiser();
        }
    }
}

// ============================================================================
//  LE POINT D'ENTRÉE DU PROGRAMME
// ============================================================================

fn main() -> eframe::Result<()> {
    // Réglages de la fenêtre : ici sa taille de départ (largeur, hauteur).
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default().with_inner_size([1200.0, 760.0]),
        ..Default::default() // le reste : valeurs par défaut
    };

    eframe::run_native(
        "Fast Food : Borne de commande",
        options,
        // Cette closure s'exécute une fois au démarrage : on applique le thème bleu/blanc
        // puis on crée l'état initial de l'application.
        Box::new(|cc| {
            ui::appliquer_theme(&cc.egui_ctx);
            Ok(Box::new(App::default()))
        }),
    )
}