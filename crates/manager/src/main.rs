//! ============================================================================
//!  MANAGER : l'application du responsable du fast food
//! ============================================================================
//!
//! PARCOURS :
//!   1. PREMIER LANCEMENT : aucun compte n'existe, on crée le compte manager.
//!   2. CONNEXION         : identifiant + mot de passe (réservé aux managers).
//!   3. TABLEAU DE BORD   : 4 onglets
//!        - Vue d'ensemble : chiffre d'affaires, graphiques, top produits
//!        - Employés       : heures de service, commandes traitées
//!        - Commandes      : liste filtrable + export CSV
//!        - Comptes        : créer des comptes employés, voir les comptes existants
//!
//! ORGANISATION DES FICHIERS (dans `crates/manager/src/`) :
//!   - main.rs             : CE FICHIER : l'état, la connexion, les comptes, la navigation.
//!   - donnees.rs          : les données et TOUS les calculs de statistiques (testables).
//!   - tableau_de_bord.rs  : le dessin des onglets (graphiques, tableaux).
//!
//! Pour AJOUTER UNE STATISTIQUE : 1) écris la fonction de calcul dans `donnees.rs`,
//! 2) affiche-la dans `tableau_de_bord.rs`.

// `mod` déclare les autres fichiers du programme (sinon Rust les ignore).
mod donnees;
mod tableau_de_bord;

use domain::{valider_identifiant, valider_mot_de_passe, Role};
use eframe::egui;
use ui::couleurs;

use donnees::{Donnees, Periode};

/// Largeur des formulaires (en pixels).
const LARGEUR_FORMULAIRE: f32 = 340.0;

// ============================================================================
//  LES TYPES DE BASE
// ============================================================================

/// Un compte utilisateur, gardé EN MÉMOIRE seulement (provisoire).
/// Plus tard : le mot de passe sera haché (argon2) et le compte stocké dans Neo4j.
struct Compte {
    identifiant: String,
    mot_de_passe: String,
    role: Role,
}

/// Les grands écrans (un seul actif à la fois).
#[derive(Clone, Copy, PartialEq)]
enum Ecran {
    PremierLancement,
    Connexion,
    Tableau,
}

/// Les onglets du tableau de bord.
#[derive(Clone, Copy, PartialEq)]
enum Onglet {
    VueEnsemble,
    Employes,
    Commandes,
    Comptes,
}

/// La liste des onglets avec leur titre, dans l'ordre d'affichage.
const ONGLETS: [(Onglet, &str); 4] = [
    (Onglet::VueEnsemble, "Vue d'ensemble"),
    (Onglet::Employes, "Employés"),
    (Onglet::Commandes, "Commandes"),
    (Onglet::Comptes, "Comptes"),
];

// ============================================================================
//  L'ÉTAT DE L'APPLICATION
// ============================================================================

struct App {
    ecran: Ecran,

    // ----- Comptes et session -----
    comptes: Vec<Compte>,
    /// `Some(nom)` si quelqu'un est connecté, `None` sinon.
    utilisateur: Option<String>,

    // ----- Formulaire de connexion -----
    id_saisi: String,
    mdp_saisi: String,

    // ----- Formulaire de création de compte -----
    nouvel_id: String,
    nouveau_mdp: String,
    confirmation: String,
    nouveau_role: Role,

    // ----- Messages (vide = rien à afficher) -----
    erreur: String,
    info: String,

    // ----- Tableau de bord -----
    onglet: Onglet,
    periode: Periode,
    /// Texte tapé dans la recherche de l'onglet « Commandes ».
    recherche: String,
    /// Résultat du dernier export CSV : Some(Ok(message)) ou Some(Err(message)).
    resultat_export: Option<Result<String, String>>,
    /// Les données et statistiques (démonstration pour l'instant).
    donnees: Donnees,
}

impl Default for App {
    fn default() -> Self {
        Self {
            ecran: Ecran::PremierLancement, // aucun compte au départ : on force la création
            comptes: Vec::new(),
            utilisateur: None,
            id_saisi: String::new(),
            mdp_saisi: String::new(),
            nouvel_id: String::new(),
            nouveau_mdp: String::new(),
            confirmation: String::new(),
            nouveau_role: Role::Manager,
            erreur: String::new(),
            info: String::new(),
            onglet: Onglet::VueEnsemble,
            periode: Periode::Aujourdhui,
            recherche: String::new(),
            resultat_export: None,
            donnees: Donnees::demo(),
        }
    }
}

// ============================================================================
//  LA LOGIQUE : connexion, création de compte
// ============================================================================

impl App {
    /// Efface les messages d'erreur et d'information.
    fn effacer_messages(&mut self) {
        self.erreur.clear();
        self.info.clear();
    }

    fn tenter_connexion(&mut self) {
        let id = self.id_saisi.trim().to_string();

        // `any` : « existe-t-il au moins un compte qui correspond ? »
        // On exige aussi le rôle Manager : un serveur ne peut pas entrer ici.
        let ok = self.comptes.iter().any(|c| {
            c.identifiant == id && c.mot_de_passe == self.mdp_saisi && c.role == Role::Manager
        });

        if ok {
            self.utilisateur = Some(id);
            self.effacer_messages();
            self.onglet = Onglet::VueEnsemble;
            self.ecran = Ecran::Tableau;
        } else {
            // Message volontairement vague : on ne révèle pas si l'identifiant existe.
            self.erreur = "Identifiant ou mot de passe incorrect".to_string();
        }
        // Dans tous les cas on efface le mot de passe saisi : un secret ne doit pas traîner.
        self.mdp_saisi.clear();
    }

    fn deconnecter(&mut self) {
        self.utilisateur = None;
        self.effacer_messages();
        self.ecran = Ecran::Connexion;
    }

    fn tenter_creation(&mut self) {
        let id = self.nouvel_id.trim().to_string();
        self.info.clear();

        // Chaque vérification qui échoue affiche son message et arrête la fonction (`return`).
        if let Err(e) = valider_identifiant(&id) {
            self.erreur = e;
            return;
        }
        if self.comptes.iter().any(|c| c.identifiant == id) {
            self.erreur = "Cet identifiant est déjà utilisé".to_string();
            return;
        }
        if let Err(e) = valider_mot_de_passe(&self.nouveau_mdp, &self.confirmation) {
            self.erreur = e;
            return;
        }

        // Le tout premier compte est forcément un manager (sinon personne ne pourrait se connecter).
        let premier_compte = self.comptes.is_empty();
        let role = if premier_compte { Role::Manager } else { self.nouveau_role };

        self.comptes.push(Compte {
            identifiant: id.clone(),
            mot_de_passe: self.nouveau_mdp.clone(),
            role,
        });

        // On vide le formulaire.
        self.nouvel_id.clear();
        self.nouveau_mdp.clear();
        self.confirmation.clear();
        self.erreur.clear();
        self.info = format!("Compte « {} » créé ({})", id, role.libelle());

        if premier_compte {
            self.ecran = Ecran::Connexion;
        }
    }
}

// ============================================================================
//  LE DESSIN DES ÉCRANS
// ============================================================================

impl App {
    // ------------------------------------------------------------------
    //  Écran : connexion
    // ------------------------------------------------------------------
    fn ecran_connexion(&mut self, ui: &mut egui::Ui) {
        ui.vertical_centered(|ui| {
            ui.add_space(40.0);
            ui::carte(ui, |ui| {
                ui.set_width(LARGEUR_FORMULAIRE);
                ui.heading("Connexion");
                ui.label(egui::RichText::new("Espace réservé aux managers").color(couleurs::TEXTE_DISCRET));
                ui.add_space(8.0);

                ui::libelle(ui, "Identifiant");
                ui::champ(ui, &mut self.id_saisi, "Votre identifiant", false, LARGEUR_FORMULAIRE);

                ui::libelle(ui, "Mot de passe");
                let champ_mdp = ui::champ(ui, &mut self.mdp_saisi, "Votre mot de passe", true, LARGEUR_FORMULAIRE);
                ui.add_space(6.0);

                // Appuyer sur Entrée dans le champ mot de passe valide aussi la connexion.
                let entree = champ_mdp.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter));
                if ui::bouton_primaire(ui, "Se connecter", LARGEUR_FORMULAIRE).clicked() || entree {
                    self.tenter_connexion();
                }

                ui::alerte_succes(ui, &self.info, LARGEUR_FORMULAIRE);
                ui::alerte_erreur(ui, &self.erreur, LARGEUR_FORMULAIRE);
            });
        });
    }

    // ------------------------------------------------------------------
    //  Le formulaire de création de compte
    //  (utilisé au premier lancement ET dans l'onglet « Comptes »)
    // ------------------------------------------------------------------
    fn formulaire_creation(&mut self, ui: &mut egui::Ui, premier_lancement: bool) {
        ui::carte(ui, |ui| {
            ui.set_width(LARGEUR_FORMULAIRE);
            if premier_lancement {
                ui.heading("Premier lancement");
                ui.label(egui::RichText::new("Créez le compte manager").color(couleurs::TEXTE_DISCRET));
            } else {
                ui.heading("Nouveau compte employé");
            }
            ui.add_space(8.0);

            ui::libelle(ui, "Identifiant");
            ui::champ(ui, &mut self.nouvel_id, "Lettres, chiffres et _", false, LARGEUR_FORMULAIRE);

            ui::libelle(ui, "Mot de passe");
            ui::champ(ui, &mut self.nouveau_mdp, "8 caractères minimum, 1 chiffre", true, LARGEUR_FORMULAIRE);

            ui::libelle(ui, "Confirmation");
            ui::champ(ui, &mut self.confirmation, "Retapez le mot de passe", true, LARGEUR_FORMULAIRE);

            // Le choix du rôle n'a de sens que s'il existe déjà un manager.
            if !premier_lancement {
                ui::libelle(ui, "Rôle");
                ui.horizontal(|ui| {
                    ui.radio_value(&mut self.nouveau_role, Role::Serveur, "Serveur");
                    ui.radio_value(&mut self.nouveau_role, Role::Manager, "Manager");
                });
            }

            ui.add_space(6.0);
            if ui::bouton_primaire(ui, "Créer le compte", LARGEUR_FORMULAIRE).clicked() {
                self.tenter_creation();
            }

            ui::alerte_succes(ui, &self.info, LARGEUR_FORMULAIRE);
            ui::alerte_erreur(ui, &self.erreur, LARGEUR_FORMULAIRE);
        });
    }

    // ------------------------------------------------------------------
    //  Écran : premier lancement (formulaire centré)
    // ------------------------------------------------------------------
    fn ecran_premier_lancement(&mut self, ui: &mut egui::Ui) {
        ui.vertical_centered(|ui| {
            ui.add_space(30.0);
            self.formulaire_creation(ui, true);
        });
    }

    // ------------------------------------------------------------------
    //  Onglet « Comptes » : formulaire à gauche, liste à droite
    // ------------------------------------------------------------------
    fn onglet_comptes(&mut self, ui: &mut egui::Ui) {
        ui.columns(2, |colonnes| {
            // `colonnes[0]` = colonne de gauche, `colonnes[1]` = colonne de droite.
            self.formulaire_creation(&mut colonnes[0], false);

            let ui = &mut colonnes[1];
            ui.heading("Comptes existants");
            egui::Grid::new("liste_comptes").striped(true).num_columns(2).spacing([40.0, 8.0]).show(ui, |ui| {
                ui.label(egui::RichText::new("Identifiant").strong());
                ui.label(egui::RichText::new("Rôle").strong());
                ui.end_row();

                for compte in &self.comptes {
                    ui.label(&compte.identifiant);
                    ui.label(compte.role.libelle());
                    ui.end_row();
                }
            });
        });
    }

    // ------------------------------------------------------------------
    //  Écran : tableau de bord (barre d'onglets + contenu de l'onglet)
    // ------------------------------------------------------------------
    fn ecran_tableau(&mut self, ui: &mut egui::Ui) {
        // --- La barre d'onglets ---
        ui.horizontal(|ui| {
            for (onglet, titre) in ONGLETS {
                if self.onglet == onglet {
                    ui::bouton_primaire(ui, titre, 170.0); // onglet actif
                } else if ui::bouton_secondaire(ui, titre, 170.0).clicked() {
                    self.onglet = onglet;
                    self.effacer_messages(); // on ne garde pas un vieux message d'un autre onglet
                }
            }
        });

        // --- Le choix de la période (inutile dans l'onglet « Comptes ») ---
        if self.onglet != Onglet::Comptes {
            tableau_de_bord::selecteur_periode(ui, &mut self.periode);
        }
        ui.add_space(4.0);

        // --- Le contenu de l'onglet, dans une zone qui défile si c'est trop grand ---
        egui::ScrollArea::vertical().auto_shrink([false, false]).show(ui, |ui| match self.onglet {
            Onglet::VueEnsemble => tableau_de_bord::vue_ensemble(ui, &self.donnees, self.periode),
            Onglet::Employes => tableau_de_bord::employes(ui, &self.donnees, self.periode),
            Onglet::Commandes => tableau_de_bord::commandes(
                ui,
                &self.donnees,
                self.periode,
                &mut self.recherche,
                &mut self.resultat_export,
            ),
            Onglet::Comptes => self.onglet_comptes(ui),
        });
    }
}

// ============================================================================
//  LE CŒUR D'EGUI : `ui()` est appelée ~60 fois par seconde
// ============================================================================

impl eframe::App for App {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        // --- La barre bleue du haut ---
        let mut deconnexion = false;
        egui::Panel::top("navbar").frame(egui::Frame::new()).show(ui, |ui| {
            ui::barre_navigation(ui, |ui| {
                ui::titre_navbar(ui, "Fast Food Manager");

                // Une fois connecté : bouton de déconnexion et nom de l'utilisateur, à droite.
                if let Some(nom) = &self.utilisateur {
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        if ui::bouton_secondaire(ui, "Se déconnecter", 160.0).clicked() {
                            deconnexion = true;
                        }
                        ui.label(egui::RichText::new(nom).color(couleurs::BLANC));
                    });
                }
            });
        });

        // --- Le contenu, selon l'écran ---
        egui::CentralPanel::default().show(ui, |ui| match self.ecran {
            Ecran::PremierLancement => self.ecran_premier_lancement(ui),
            Ecran::Connexion => self.ecran_connexion(ui),
            Ecran::Tableau => self.ecran_tableau(ui),
        });

        // On déconnecte APRÈS le dessin (règles d'emprunt de Rust, comme dans le kiosk).
        if deconnexion {
            self.deconnecter();
        }
    }
}

// ============================================================================
//  LE POINT D'ENTRÉE
// ============================================================================

fn main() -> eframe::Result<()> {
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default().with_inner_size([1280.0, 800.0]),
        ..Default::default()
    };
    eframe::run_native(
        "Fast Food Manager",
        options,
        Box::new(|cc| {
            ui::appliquer_theme(&cc.egui_ctx);
            Ok(Box::new(App::default()))
        }),
    )
}
