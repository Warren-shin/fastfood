use domain::{valider_identifiant, valider_mot_de_passe, Role};
use eframe::egui;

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
    fn tenter_connexion(&mut self) {
        let id = self.id_saisi.trim().to_string();
        let ok = self.comptes.iter().any(|c| {
            c.identifiant == id && c.mot_de_passe == self.mdp_saisi && c.role == Role::Manager
        });

        if ok {
            self.utilisateur = Some(id);
            self.ecran = Ecran::Accueil;
            self.erreur.clear();
            self.info.clear();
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
            ui.add_space(50.0);
            ui.heading("Fast Food Manager");
            ui.label("Connexion");
            ui.add_space(20.0);

            ui.add(
                egui::TextEdit::singleline(&mut self.id_saisi)
                    .hint_text("Identifiant")
                    .desired_width(280.0),
            );
            let champ_mdp = ui.add(
                egui::TextEdit::singleline(&mut self.mdp_saisi)
                    .password(true)
                    .hint_text("Mot de passe")
                    .desired_width(280.0),
            );
            ui.add_space(10.0);

            let entree = champ_mdp.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter));
            if ui.add_sized([280.0, 32.0], egui::Button::new("Se connecter")).clicked() || entree {
                self.tenter_connexion();
            }

            ui.add_space(10.0);
            ui.colored_label(egui::Color32::GREEN, &self.info);
            ui.colored_label(egui::Color32::RED, &self.erreur);
        });
    }

    fn ecran_creation(&mut self, ui: &mut egui::Ui) {
        let premier_lancement = self.comptes.is_empty();

        ui.vertical_centered(|ui| {
            ui.add_space(40.0);
            if premier_lancement {
                ui.heading("Premier lancement");
                ui.label("Créez le compte manager");
            } else {
                ui.heading("Nouveau compte employé");
            }
            ui.add_space(20.0);

            ui.add(
                egui::TextEdit::singleline(&mut self.nouvel_id)
                    .hint_text("Identifiant")
                    .desired_width(280.0),
            );
            ui.add(
                egui::TextEdit::singleline(&mut self.nouveau_mdp)
                    .password(true)
                    .hint_text("Mot de passe (8 caractères min., 1 chiffre)")
                    .desired_width(280.0),
            );
            ui.add(
                egui::TextEdit::singleline(&mut self.confirmation)
                    .password(true)
                    .hint_text("Confirmer le mot de passe")
                    .desired_width(280.0),
            );

            if !premier_lancement {
                ui.add_space(8.0);
                ui.horizontal(|ui| {
                    ui.label("Rôle :");
                    ui.radio_value(&mut self.nouveau_role, Role::Serveur, "Serveur");
                    ui.radio_value(&mut self.nouveau_role, Role::Manager, "Manager");
                });
            }

            ui.add_space(10.0);
            if ui.add_sized([280.0, 32.0], egui::Button::new("Créer le compte")).clicked() {
                self.tenter_creation();
            }

            if !premier_lancement && ui.button("Retour").clicked() {
                self.ecran = Ecran::Accueil;
                self.erreur.clear();
                self.info.clear();
            }

            ui.add_space(10.0);
            ui.colored_label(egui::Color32::GREEN, &self.info);
            ui.colored_label(egui::Color32::RED, &self.erreur);
        });
    }

    fn ecran_accueil(&mut self, ui: &mut egui::Ui) {
        let nom = self.utilisateur.clone().unwrap_or_default();

        ui.vertical_centered(|ui| {
            ui.add_space(40.0);
            ui.heading(format!("Bienvenue, {}", nom));
            ui.add_space(20.0);

            if ui.add_sized([280.0, 32.0], egui::Button::new("Créer un compte employé")).clicked() {
                self.ecran = Ecran::Creation;
                self.erreur.clear();
                self.info.clear();
            }
            if ui.add_sized([280.0, 32.0], egui::Button::new("Se déconnecter")).clicked() {
                self.utilisateur = None;
                self.ecran = Ecran::Connexion;
                self.erreur.clear();
                self.info.clear();
            }

            ui.add_space(20.0);
            ui.label(format!("{} compte(s) enregistré(s)", self.comptes.len()));
        });
    }
}

impl eframe::App for App {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        egui::CentralPanel::default().show(ui, |ui| match self.ecran {
            Ecran::Connexion => self.ecran_connexion(ui),
            Ecran::Creation => self.ecran_creation(ui),
            Ecran::Accueil => self.ecran_accueil(ui),
        });
    }
}

fn main() -> eframe::Result<()> {
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default().with_inner_size([480.0, 560.0]),
        ..Default::default()
    };
    eframe::run_native(
        "Fast Food Manager",
        options,
        Box::new(|_cc| Ok(Box::new(App::default()))),
    )
}