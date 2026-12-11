use std::time::{Duration, Instant};

use domain::{formater_prix, Commande, LigneCommande, Produit, Statut};
use eframe::egui;
use ui::couleurs;

const PIN_LONGUEUR: usize = 4;
const MAX_ESSAIS: u32 = 3;
const DUREE_BLOCAGE: Duration = Duration::from_secs(10);
const LARGEUR_FORMULAIRE: f32 = 340.0;
const ATTENTE_LONGUE_MIN: u64 = 10;

/// Employés de démonstration (identifiant, PIN). PROVISOIRE :
/// plus tard, les comptes viendront de Neo4j avec un PIN haché (argon2).
const EMPLOYES: [(&str, &str); 2] = [("marc", "1234"), ("lea", "5678")];

/// Une commande reçue, avec son heure d'arrivée.
struct Ticket {
    commande: Commande,
    recu_a: Instant,
    pris_par: Option<String>,
}

#[derive(Clone, Copy, PartialEq)]
enum Ecran {
    Connexion,
    File,
}

struct App {
    ecran: Ecran,

    // connexion
    identifiant: String,
    pin: String,
    erreur: String,
    essais: u32,
    bloque_jusqua: Option<Instant>,

    // session
    employe: Option<String>,
    debut_service: Option<Instant>,
    remises: u32,

    // commandes (dans l'ordre d'arrivée)
    tickets: Vec<Ticket>,
    prochain_numero: u32,
}

impl Default for App {
    fn default() -> Self {
        let mut app = Self {
            ecran: Ecran::Connexion,
            identifiant: String::new(),
            pin: String::new(),
            erreur: String::new(),
            essais: 0,
            bloque_jusqua: None,
            employe: None,
            debut_service: None,
            remises: 0,
            tickets: Vec::new(),
            prochain_numero: 1,
        };
        // Quelques commandes de départ, arrivées il y a quelques minutes
        app.ajouter_commande(Duration::from_secs(12 * 60));
        app.ajouter_commande(Duration::from_secs(6 * 60));
        app.ajouter_commande(Duration::from_secs(60));
        app
    }
}

fn produit(id: i64, nom: &str, prix_centimes: i64, categorie: &str) -> Produit {
    Produit { id, nom: nom.to_string(), prix_centimes, categorie: categorie.to_string() }
}

impl App {
    /// Fabrique une commande de test. Plus tard : elles arriveront depuis la borne via Neo4j.
    fn ajouter_commande(&mut self, ancienne_de: Duration) {
        const NOMS: [&str; 6] = ["Awa", "Kofi", "Sara", "Paul", "Léa", "Moussa"];
        let n = self.prochain_numero;
        let menu = [
            produit(1, "Cheeseburger", 450, "Burgers"),
            produit(2, "Double Burger", 600, "Burgers"),
            produit(3, "Coca", 200, "Boissons"),
            produit(5, "Glace", 300, "Desserts"),
        ];
        let lignes = vec![
            LigneCommande { produit: menu[(n as usize) % 2].clone(), quantite: 1 + n % 3 },
            LigneCommande { produit: menu[2].clone(), quantite: 1 },
            LigneCommande { produit: menu[3].clone(), quantite: n % 2 },
        ]
        .into_iter()
        .filter(|l| l.quantite > 0)
        .collect();

        self.tickets.push(Ticket {
            commande: Commande {
                numero: n,
                nom_client: NOMS[(n as usize) % NOMS.len()].to_string(),
                statut: Statut::EnAttente,
                lignes,
            },
            recu_a: Instant::now().checked_sub(ancienne_de).unwrap_or_else(Instant::now),
            pris_par: None,
        });
        self.prochain_numero += 1;
    }

    // ---------- Connexion ----------

    fn secondes_de_blocage(&self) -> u64 {
        self.bloque_jusqua
            .map(|fin| fin.saturating_duration_since(Instant::now()).as_secs() + 1)
            .filter(|_| self.est_bloque())
            .unwrap_or(0)
    }

    fn est_bloque(&self) -> bool {
        self.bloque_jusqua.is_some_and(|fin| Instant::now() < fin)
    }

    fn tenter_connexion(&mut self) {
        if self.est_bloque() {
            return;
        }
        let id = self.identifiant.trim().to_lowercase();
        let ok = EMPLOYES.iter().any(|(i, p)| *i == id && *p == self.pin);

        if ok {
            self.employe = Some(id);
            self.debut_service = Some(Instant::now());
            self.remises = 0;
            self.essais = 0;
            self.bloque_jusqua = None;
            self.erreur.clear();
            self.identifiant.clear();
            self.ecran = Ecran::File;
        } else {
            self.essais += 1;
            if self.essais >= MAX_ESSAIS {
                self.bloque_jusqua = Some(Instant::now() + DUREE_BLOCAGE);
                self.essais = 0;
                self.erreur = "Trop d'essais. Réessayez dans quelques secondes.".to_string();
            } else {
                self.erreur = "Identifiant ou code PIN incorrect".to_string();
            }
        }
        self.pin.clear();
    }

    fn terminer_service(&mut self) {
        // Plus tard : enregistrer le service (début, fin) dans Neo4j pour les statistiques du manager.
        self.employe = None;
        self.debut_service = None;
        self.pin.clear();
        self.erreur.clear();
        self.ecran = Ecran::Connexion;
    }

    fn ecran_connexion(&mut self, ui: &mut egui::Ui) {
        let bloque = self.est_bloque();
        if bloque {
            ui.ctx().request_repaint_after(Duration::from_millis(500));
        }

        ui.vertical_centered(|ui| {
            ui.add_space(24.0);
            ui::carte(ui, |ui| {
                ui.set_width(LARGEUR_FORMULAIRE);
                ui.heading("Prise de service");
                ui.label(egui::RichText::new("Identifiant et code PIN").color(couleurs::TEXTE_DISCRET));
                ui.add_space(4.0);

                ui::libelle(ui, "Identifiant");
                ui::champ(ui, &mut self.identifiant, "Votre identifiant", false, LARGEUR_FORMULAIRE);

                ui::libelle(ui, "Code PIN");
                let rempli = self.pin.chars().count();
                let affichage = (0..PIN_LONGUEUR)
                    .map(|i| if i < rempli { "•" } else { "–" })
                    .collect::<Vec<_>>()
                    .join("  ");
                ui.label(egui::RichText::new(affichage).size(28.0).color(couleurs::PRIMAIRE));

                self.clavier(ui, bloque);

                if bloque {
                    ui::alerte_erreur(
                        ui,
                        &format!("Connexion bloquée : encore {} s", self.secondes_de_blocage()),
                        LARGEUR_FORMULAIRE,
                    );
                } else {
                    ui::alerte_erreur(ui, &self.erreur, LARGEUR_FORMULAIRE);
                }
            });
        });
    }

    fn clavier(&mut self, ui: &mut egui::Ui, bloque: bool) {
        let taille = [104.0, 44.0];
        ui.add_enabled_ui(!bloque, |ui| {
            egui::Grid::new("clavier").spacing([8.0, 8.0]).show(ui, |ui| {
                for ligne in [[1, 2, 3], [4, 5, 6], [7, 8, 9]] {
                    for chiffre in ligne {
                        self.touche_chiffre(ui, chiffre, taille);
                    }
                    ui.end_row();
                }
                if ui.add_sized(taille, egui::Button::new("Effacer")).clicked() {
                    self.pin.pop();
                }
                self.touche_chiffre(ui, 0, taille);
                if ui::bouton_primaire(ui, "Valider", taille[0]).clicked() {
                    self.tenter_connexion();
                }
                ui.end_row();
            });
        });
    }

    fn touche_chiffre(&mut self, ui: &mut egui::Ui, chiffre: u32, taille: [f32; 2]) {
        let bouton = egui::Button::new(egui::RichText::new(chiffre.to_string()).size(20.0));
        if ui.add_sized(taille, bouton).clicked() && self.pin.chars().count() < PIN_LONGUEUR {
            self.pin.push_str(&chiffre.to_string());
        }
    }

    // ---------- File des commandes ----------

    /// Passe la commande à l'étape suivante.
    fn avancer(&mut self, index: usize) {
        let employe = self.employe.clone();
        let ticket = &mut self.tickets[index];
        let Some(suivant) = ticket.commande.statut.suivant() else { return };

        ticket.commande.statut = suivant;
        if suivant == Statut::EnPreparation {
            ticket.pris_par = employe;
        }
        if suivant == Statut::Remise {
            // Plus tard : enregistrer la commande remise dans Neo4j (statistiques du manager).
            self.tickets.remove(index);
            self.remises += 1;
        }
    }

    fn ecran_file(&mut self, ui: &mut egui::Ui) {
        // Rafraîchit l'affichage chaque seconde (temps d'attente)
        ui.ctx().request_repaint_after(Duration::from_secs(1));

        let mut a_avancer: Option<usize> = None;
        let mut simuler = false;

        ui.horizontal(|ui| {
            if ui::bouton_secondaire(ui, "Simuler une commande (test)", 250.0).clicked() {
                simuler = true;
            }
            ui.label(
                egui::RichText::new(format!("{} commande(s) en cours", self.tickets.len()))
                    .color(couleurs::TEXTE_DISCRET),
            );
        });

        let colonnes = [
            (Statut::EnAttente, "En attente"),
            (Statut::EnPreparation, "En préparation"),
            (Statut::Prete, "Prêtes"),
        ];

        ui.columns(3, |cols| {
            for (col, (statut, titre)) in cols.iter_mut().zip(colonnes) {
                let nombre = self.tickets.iter().filter(|t| t.commande.statut == statut).count();
                col.label(egui::RichText::new(format!("{titre} ({nombre})")).size(20.0).strong());

                egui::ScrollArea::vertical().id_salt(titre).auto_shrink([false, false]).show(col, |ui| {
                    for (i, ticket) in self.tickets.iter().enumerate() {
                        if ticket.commande.statut == statut && afficher_ticket(ui, ticket) {
                            a_avancer = Some(i);
                        }
                    }
                });
            }
        });

        if simuler {
            self.ajouter_commande(Duration::ZERO);
        }
        if let Some(i) = a_avancer {
            self.avancer(i);
        }
    }
}

/// Dessine un ticket. Retourne `true` si on a cliqué sur son bouton d'action.
fn afficher_ticket(ui: &mut egui::Ui, ticket: &Ticket) -> bool {
    let commande = &ticket.commande;
    let minutes = ticket.recu_a.elapsed().as_secs() / 60;
    let urgent = commande.statut == Statut::EnAttente && minutes >= ATTENTE_LONGUE_MIN;

    let (couleur, action) = match commande.statut {
        Statut::EnAttente => (egui::Color32::from_rgb(255, 193, 7), "Prendre en charge"),
        Statut::EnPreparation => (couleurs::PRIMAIRE, "Marquer prête"),
        _ => (couleurs::SUCCES, "Remettre au client"),
    };
    let bordure = if urgent { couleurs::DANGER } else { couleur };

    let mut clique = false;
    egui::Frame::new()
        .fill(couleurs::BLANC)
        .stroke(egui::Stroke::new(2.0, bordure))
        .corner_radius(egui::CornerRadius::same(8))
        .inner_margin(egui::Margin::same(14))
        .show(ui, |ui| {
            ui.set_width(ui.available_width());

            ui.horizontal(|ui| {
                ui.label(egui::RichText::new(format!("#{}", commande.numero)).size(18.0).color(couleurs::TEXTE_DISCRET));
                ui.label(egui::RichText::new(&commande.nom_client).size(26.0).strong());
            });

            let attente = format!("Reçue il y a {} min", minutes);
            let couleur_attente = if urgent { couleurs::DANGER } else { couleurs::TEXTE_DISCRET };
            ui.label(egui::RichText::new(attente).color(couleur_attente));

            for ligne in &commande.lignes {
                ui.label(format!("{} × {}", ligne.quantite, ligne.produit.nom));
            }
            ui.label(
                egui::RichText::new(format!("Total : {}", formater_prix(commande.total_centimes()))).strong(),
            );
            if let Some(nom) = &ticket.pris_par {
                ui.label(egui::RichText::new(format!("Pris en charge par {nom}")).color(couleurs::TEXTE_DISCRET));
            }

            let largeur = ui.available_width();
            clique = ui::bouton_primaire(ui, action, largeur).clicked();
        });
    ui.add_space(4.0);
    clique
}

impl eframe::App for App {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        let mut terminer = false;

        egui::Panel::top("navbar").frame(egui::Frame::new()).show(ui, |ui| {
            ui::barre_navigation(ui, |ui| {
                ui::titre_navbar(ui, "Fast Food : Serveur");
                if let (Some(nom), Some(debut)) = (&self.employe, self.debut_service) {
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        if ui::bouton_secondaire(ui, "Terminer le service", 190.0).clicked() {
                            terminer = true;
                        }
                        let minutes = debut.elapsed().as_secs() / 60;
                        ui.label(
                            egui::RichText::new(format!(
                                "{nom} · en service depuis {minutes} min · {} remise(s)",
                                self.remises
                            ))
                            .color(couleurs::BLANC),
                        );
                    });
                }
            });
        });

        egui::CentralPanel::default().show(ui, |ui| match self.ecran {
            Ecran::Connexion => self.ecran_connexion(ui),
            Ecran::File => self.ecran_file(ui),
        });

        if terminer {
            self.terminer_service();
        }
    }
}

fn main() -> eframe::Result<()> {
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default().with_inner_size([1100.0, 700.0]),
        ..Default::default()
    };
    eframe::run_native(
        "Fast Food : Serveur",
        options,
        Box::new(|cc| {
            ui::appliquer_theme(&cc.egui_ctx);
            Ok(Box::new(App::default()))
        }),
    )
}