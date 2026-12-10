use domain::{valider_identifiant, valider_mot_de_passe, Role};
use eframe::egui;
use ui::couleurs;

const LARGEUR_FORMULAIRE: f32 = 340.0;

/// Compte stocké EN MÉMOIRE seulement (provisoire).
/// Plus tard : mot de passe haché (argon2) et stocké dans Neo4j.
struct Compte {
    identifiant: String,
    mot_de_passe: String,
    role: Role,
}

#[derive(Clone, Copy, PartialEq)]
enum Ecran {
    Connexion,
    Creation,
    Accueil,
}

struct App {
    ecran: Ecran,
    comptes: Vec<Compte>,
    utilisateur: Option<String>,

    // formulaire de connexion
    id_saisi: String,
    mdp_saisi: String,

    // formulaire de création
    nouvel_id: String,
    nouveau_mdp: String,
    confirmation: String,
    nouveau_role: Role,

    erreur: String,
    info: String,
}

impl Default for App {
    fn default() -> Self {
        Self {
            ecran: Ecran::Creation, // aucun compte au départ : on force la création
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
        }
    }
}

impl App {
    fn aller_a(&mut self, ecran: Ecran) {
        self.ecran = ecran;
        self.erreur.clear();
        self.info.clear();
    }

    fn tenter_connexion(&mut self) {
        let id = self.id_saisi.trim().to_string();
        let ok = self.comptes.iter().any(|c| {
            c.identifiant == id && c.mot_de_passe == self.mdp_saisi && c.role == Role::Manager
        });

        if ok {
            self.utilisateur = Some(id);
            self.aller_a(Ecran::Accueil);
        } else {
            // Message volontairement vague : on ne dit pas si c'est l'identifiant ou le mot de passe.
            self.erreur = "Identifiant ou mot de passe incorrect".to_string();
        }
        self.mdp_saisi.clear();
    }

    fn tenter_creation(&mut self) {
        let id = self.nouvel_id.trim().to_string();
        self.info.clear();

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

        let premier_compte = self.comptes.is_empty();
        let role = if premier_compte { Role::Manager } else { self.nouveau_role };

        self.comptes.push(Compte {
            identifiant: id.clone(),
            mot_de_passe: self.nouveau_mdp.clone(),
            role,
        });

        self.nouvel_id.clear();
        self.nouveau_mdp.clear();
        self.confirmation.clear();
        self.erreur.clear();
        self.info = format!("Compte « {} » créé ({})", id, role.libelle());

        if premier_compte {
            self.ecran = Ecran::Connexion;
        }
    }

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

                let entree = champ_mdp.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter));
                if ui::bouton_primaire(ui, "Se connecter", LARGEUR_FORMULAIRE).clicked() || entree {
                    self.tenter_connexion();
                }

                ui::alerte_succes(ui, &self.info, LARGEUR_FORMULAIRE);
                ui::alerte_erreur(ui, &self.erreur, LARGEUR_FORMULAIRE);
            });
        });
    }

    fn ecran_creation(&mut self, ui: &mut egui::Ui) {
        let premier_lancement = self.comptes.is_empty();

        ui.vertical_centered(|ui| {
            ui.add_space(30.0);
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
                if !premier_lancement && ui::bouton_secondaire(ui, "Retour", LARGEUR_FORMULAIRE).clicked() {
                    self.aller_a(Ecran::Accueil);
                }

                ui::alerte_succes(ui, &self.info, LARGEUR_FORMULAIRE);
                ui::alerte_erreur(ui, &self.erreur, LARGEUR_FORMULAIRE);
            });
        });
    }

    fn ecran_accueil(&mut self, ui: &mut egui::Ui) {
        let nom = self.utilisateur.clone().unwrap_or_default();

        ui.vertical_centered(|ui| {
            ui.add_space(40.0);
            ui::carte(ui, |ui| {
                ui.set_width(LARGEUR_FORMULAIRE);
                ui.heading(format!("Bienvenue, {}", nom));
                ui.label(
                    egui::RichText::new(format!("{} compte(s) enregistré(s)", self.comptes.len()))
                        .color(couleurs::TEXTE_DISCRET),
                );
                ui.add_space(8.0);

                if ui::bouton_primaire(ui, "Créer un compte employé", LARGEUR_FORMULAIRE).clicked() {
                    self.aller_a(Ecran::Creation);
                }
                if ui::bouton_secondaire(ui, "Se déconnecter", LARGEUR_FORMULAIRE).clicked() {
                    self.utilisateur = None;
                    self.aller_a(Ecran::Connexion);
                }
            });
        });
    }
}

impl eframe::App for App {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        // Barre de navigation bleue, toujours visible
        egui::Panel::top("navbar").frame(egui::Frame::new()).show(ui, |ui| {
            ui::barre_navigation(ui, |ui| {
                ui::titre_navbar(ui, "Fast Food Manager");
                if let Some(nom) = &self.utilisateur {
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        ui.label(egui::RichText::new(nom).color(couleurs::BLANC));
                    });
                }
            });
        });

        egui::CentralPanel::default().show(ui, |ui| match self.ecran {
            Ecran::Connexion => self.ecran_connexion(ui),
            Ecran::Creation => self.ecran_creation(ui),
            Ecran::Accueil => self.ecran_accueil(ui),
        });
    }
}

fn main() -> eframe::Result<()> {
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default().with_inner_size([520.0, 640.0]),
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