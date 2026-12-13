//! ============================================================================
//!  LE TABLEAU DE BORD DU MANAGER : ce qui se dessine (les onglets)
//! ============================================================================
//!
//! Ce fichier ne CALCULE rien : il demande les chiffres à `donnees.rs` et les met en page.
//!
//!   - `selecteur_periode`  : boutons « Aujourd'hui / 7 derniers jours »
//!   - `vue_ensemble`       : indicateurs, graphiques, top produits
//!   - `employes`           : heures de service et performance de chaque employé
//!   - `commandes`          : liste filtrable des commandes + export CSV
//!
//! Chaque fonction reçoit en paramètre :
//!   - `ui` : la zone de la fenêtre où dessiner,
//!   - `donnees` : les données (en lecture seule, d'où le `&`),
//!   - `periode` : la période choisie.

use eframe::egui;
use egui_plot::{Bar, BarChart, Plot};
use ui::couleurs;

use crate::donnees::{duree, heure, libelle_jour, Donnees, Periode};
use domain::formater_prix;

// ============================================================================
//  PETITS ÉLÉMENTS RÉUTILISABLES
// ============================================================================

/// Les deux boutons de choix de la période. Modifie `periode` quand on clique.
/// `&mut Periode` : on reçoit la variable ELLE-MÊME (pas une copie), donc on peut la changer.
pub fn selecteur_periode(ui: &mut egui::Ui, periode: &mut Periode) {
    ui.horizontal(|ui| {
        for choix in [Periode::Aujourdhui, Periode::Semaine] {
            if *periode == choix {
                // Période active : bouton bleu plein.
                ui::bouton_primaire(ui, choix.libelle(), 180.0);
            } else if ui::bouton_secondaire(ui, choix.libelle(), 180.0).clicked() {
                // `*periode = ...` : on écrit une nouvelle valeur dans la variable.
                *periode = choix;
            }
        }
    });
}

/// Un bloc blanc avec un titre, pour ranger les graphiques et les tableaux.
/// `contenu` est une « closure » : le code à dessiner à l'intérieur du bloc.
fn bloc(ui: &mut egui::Ui, titre: &str, contenu: impl FnOnce(&mut egui::Ui)) {
    egui::Frame::new()
        .fill(couleurs::BLANC)
        .stroke(egui::Stroke::new(1.0, couleurs::BORDURE))
        .corner_radius(egui::CornerRadius::same(8))
        .inner_margin(egui::Margin::same(16))
        .show(ui, |ui| {
            ui.set_width(ui.available_width()); // le bloc prend toute la largeur disponible
            ui.label(egui::RichText::new(titre).size(18.0).strong());
            ui.add_space(4.0);
            contenu(ui);
        });
    ui.add_space(6.0);
}

/// Une « carte chiffre » : un titre gris, une grosse valeur, une couleur d'accent.
fn indicateur(ui: &mut egui::Ui, titre: &str, valeur: &str, accent: egui::Color32) {
    egui::Frame::new()
        .fill(couleurs::BLANC)
        .stroke(egui::Stroke::new(1.0, couleurs::BORDURE))
        .corner_radius(egui::CornerRadius::same(8))
        .inner_margin(egui::Margin::same(16))
        .show(ui, |ui| {
            ui.set_width(215.0);
            ui.label(egui::RichText::new(titre).color(couleurs::TEXTE_DISCRET));
            ui.label(egui::RichText::new(valeur).size(30.0).strong().color(accent));
        });
}

/// Une barre horizontale « libellé + barre + valeur » (pour les catégories et les heures).
/// `fraction` va de 0.0 (vide) à 1.0 (pleine).
fn barre(ui: &mut egui::Ui, libelle: &str, fraction: f32, texte: &str) {
    ui.horizontal(|ui| {
        ui.add_sized([110.0, 20.0], egui::Label::new(libelle));
        ui.add(
            egui::ProgressBar::new(fraction.clamp(0.0, 1.0)) // clamp : force entre 0 et 1
                .fill(couleurs::PRIMAIRE)
                .desired_width(220.0)
                .text(texte),
        );
    });
}

// ============================================================================
//  ONGLET 1 : VUE D'ENSEMBLE
// ============================================================================

pub fn vue_ensemble(ui: &mut egui::Ui, donnees: &Donnees, periode: Periode) {
    // --- Ligne d'indicateurs ---
    ui.horizontal_wrapped(|ui| {
        indicateur(
            ui,
            "Chiffre d'affaires",
            &formater_prix(donnees.chiffre_affaires(periode)),
            couleurs::PRIMAIRE,
        );
        indicateur(
            ui,
            "Commandes",
            &donnees.nombre_commandes(periode).to_string(),
            couleurs::TEXTE,
        );
        indicateur(
            ui,
            "Panier moyen",
            &formater_prix(donnees.panier_moyen(periode)),
            couleurs::SUCCES,
        );
        // `{:.1}` : un chiffre après la virgule.
        indicateur(
            ui,
            "Attente moyenne",
            &format!("{:.1} min", donnees.attente_moyenne(periode)),
            couleurs::TEXTE,
        );
    });
    ui.add_space(6.0);

    // --- Deux colonnes : graphiques à gauche, classements à droite ---
    ui.columns(2, |colonnes| {
        // ---------- Colonne de gauche : les graphiques ----------
        bloc(&mut colonnes[0], "Commandes par heure", |ui| {
            let par_heure = donnees.commandes_par_heure(periode);

            // On ne montre que les heures d'ouverture (8h à 23h).
            let barres: Vec<Bar> = (8..24)
                .map(|h| Bar::new(h as f64, f64::from(par_heure[h])).width(0.7))
                .collect();

            Plot::new("graphique_heures")
                .height(200.0)
                // On désactive zoom/déplacement : c'est un affichage, pas un outil d'exploration.
                .allow_zoom(false)
                .allow_drag(false)
                .allow_scroll(false)
                .allow_boxed_zoom(false)
                .show(ui, |plot_ui| {
                    plot_ui.bar_chart(BarChart::new("Commandes", barres).color(couleurs::PRIMAIRE));
                });
        });

        bloc(&mut colonnes[0], "Chiffre d'affaires des 7 derniers jours (€)", |ui| {
            let ca_jours = donnees.ca_par_jour();

            // `enumerate` donne la position (0 à 6) : c'est l'abscisse de chaque barre.
            let barres: Vec<Bar> = ca_jours
                .iter()
                .enumerate()
                .map(|(i, (_jour, ca))| Bar::new(i as f64, *ca as f64 / 100.0).width(0.6))
                .collect();

            // On garde les jours à part pour écrire leur nom sous les barres.
            let jours: Vec<u32> = ca_jours.iter().map(|(j, _)| *j).collect();

            Plot::new("graphique_jours")
                .height(200.0)
                .allow_zoom(false)
                .allow_drag(false)
                .allow_scroll(false)
                .allow_boxed_zoom(false)
                // Remplace les chiffres de l'axe horizontal (0, 1, 2...) par « Hier », « J-2 »...
                .x_axis_formatter(move |marque, _plage| {
                    let i = marque.value.round() as usize;
                    jours.get(i).map(|j| libelle_jour(*j)).unwrap_or_default()
                })
                .show(ui, |plot_ui| {
                    plot_ui.bar_chart(BarChart::new("CA", barres).color(couleurs::SUCCES));
                });
        });

        // ---------- Colonne de droite : les classements ----------
        bloc(&mut colonnes[1], "Produits les plus vendus", |ui| {
            // `Grid` : un tableau. `striped(true)` : une ligne sur deux est grisée.
            egui::Grid::new("top_produits").striped(true).num_columns(3).spacing([24.0, 8.0]).show(ui, |ui| {
                ui.label(egui::RichText::new("Produit").strong());
                ui.label(egui::RichText::new("Quantité").strong());
                ui.label(egui::RichText::new("CA").strong());
                ui.end_row(); // termine la ligne d'en-tête

                for (nom, quantite, ca) in donnees.top_produits(periode, 6) {
                    ui.label(nom);
                    ui.label(quantite.to_string());
                    ui.label(formater_prix(ca));
                    ui.end_row();
                }
            });
        });

        bloc(&mut colonnes[1], "Chiffre d'affaires par catégorie", |ui| {
            let categories = donnees.ca_par_categorie(periode);
            // La plus grande catégorie sert de référence (barre pleine).
            let max = categories.iter().map(|(_, ca)| *ca).max().unwrap_or(1).max(1);

            for (nom, ca) in &categories {
                barre(ui, nom, *ca as f32 / max as f32, &formater_prix(*ca));
            }
        });
    });
}

// ============================================================================
//  ONGLET 2 : EMPLOYÉS
// ============================================================================

pub fn employes(ui: &mut egui::Ui, donnees: &Donnees, periode: Periode) {
    let stats = donnees.stats_employes(periode);
    // Le plus grand nombre de minutes de service : sert de référence pour les barres.
    let max_minutes = stats.iter().map(|e| e.minutes_service).max().unwrap_or(1).max(1);

    bloc(ui, "Heures de service et performance", |ui| {
        egui::Grid::new("tableau_employes").striped(true).num_columns(5).spacing([30.0, 10.0]).show(ui, |ui| {
            for titre in ["Employé", "Heures de service", "Commandes traitées", "Commandes / heure", "Attente moyenne"] {
                ui.label(egui::RichText::new(titre).strong());
            }
            ui.end_row();

            for e in &stats {
                ui.label(egui::RichText::new(&e.nom).strong());
                ui.label(duree(e.minutes_service));
                ui.label(e.commandes.to_string());

                // Commandes par heure de service (évite la division par zéro).
                let heures = f64::from(e.minutes_service) / 60.0;
                let rythme = if heures > 0.0 { f64::from(e.commandes) / heures } else { 0.0 };
                ui.label(format!("{rythme:.1}"));

                ui.label(format!("{:.1} min", e.attente_moyenne));
                ui.end_row();
            }
        });
    });

    bloc(ui, "Répartition des heures de service", |ui| {
        for e in &stats {
            barre(
                ui,
                &e.nom,
                e.minutes_service as f32 / max_minutes as f32,
                &duree(e.minutes_service),
            );
        }
    });
}

// ============================================================================
//  ONGLET 3 : COMMANDES
// ============================================================================

/// Nombre maximum de lignes affichées (au-delà, l'écran deviendrait lent).
const LIGNES_MAX: usize = 150;

/// `recherche` : le texte tapé dans le filtre (modifié par la fonction).
/// `resultat_export` : le message affiché après un export (modifié aussi).
pub fn commandes(
    ui: &mut egui::Ui,
    donnees: &Donnees,
    periode: Periode,
    recherche: &mut String,
    resultat_export: &mut Option<Result<String, String>>,
) {
    // --- Barre d'outils : recherche + export ---
    ui.horizontal(|ui| {
        ui::champ(ui, recherche, "Rechercher (n°, client, employé)", false, 320.0);

        if ui::bouton_primaire(ui, "Exporter en CSV", 180.0).clicked() {
            // `std::fs::write` crée le fichier dans le dossier courant.
            // `match` : on traite les deux cas possibles, réussite (Ok) ou échec (Err).
            *resultat_export = Some(match std::fs::write("export_commandes.csv", donnees.export_csv(periode)) {
                Ok(()) => {
                    let dossier = std::env::current_dir().map(|d| d.display().to_string()).unwrap_or_default();
                    Ok(format!("Fichier créé : {dossier}\\export_commandes.csv"))
                }
                Err(erreur) => Err(format!("Export impossible : {erreur}")),
            });
        }
    });

    // Message de résultat de l'export (succès en vert, erreur en rouge).
    match resultat_export {
        Some(Ok(message)) => ui::alerte_succes(ui, message, 700.0),
        Some(Err(message)) => ui::alerte_erreur(ui, message, 700.0),
        None => {}
    }

    // --- Filtrage ---
    let filtre = recherche.trim().to_lowercase();
    let correspondantes: Vec<_> = donnees
        .commandes_periode(periode)
        .filter(|c| {
            // Pas de filtre = tout passe. Sinon on cherche le texte dans le n°, le client ou l'employé.
            filtre.is_empty()
                || c.commande.numero.to_string() == filtre
                || c.commande.nom_client.to_lowercase().contains(&filtre)
                || c.employe.to_lowercase().contains(&filtre)
        })
        .collect();

    ui.label(
        egui::RichText::new(format!("{} commande(s) trouvée(s)", correspondantes.len()))
            .color(couleurs::TEXTE_DISCRET),
    );

    // --- Tableau ---
    bloc(ui, "Commandes", |ui| {
        egui::ScrollArea::both().auto_shrink([false, true]).max_height(430.0).show(ui, |ui| {
            egui::Grid::new("tableau_commandes").striped(true).num_columns(8).spacing([22.0, 8.0]).show(ui, |ui| {
                for titre in ["N°", "Client", "Jour", "Heure", "Employé", "Articles", "Total", "Attente"] {
                    ui.label(egui::RichText::new(titre).strong());
                }
                ui.end_row();

                // `.take(N)` : ne garde que les N premières.
                for c in correspondantes.iter().take(LIGNES_MAX) {
                    ui.label(format!("#{}", c.commande.numero));
                    ui.label(&c.commande.nom_client);
                    ui.label(libelle_jour(c.jour));
                    ui.label(heure(c.minute));
                    ui.label(&c.employe);

                    // Nombre d'articles ; le détail apparaît quand on survole avec la souris.
                    let nombre: u32 = c.commande.lignes.iter().map(|l| l.quantite).sum();
                    let detail = c
                        .commande
                        .lignes
                        .iter()
                        .map(|l| format!("{} × {}", l.quantite, l.produit.nom))
                        .collect::<Vec<_>>()
                        .join("\n");
                    ui.label(format!("{nombre} article(s)")).on_hover_text(detail);

                    ui.label(formater_prix(c.commande.total_centimes()));
                    ui.label(format!("{} min", c.attente_min));
                    ui.end_row();
                }
            });
        });

        if correspondantes.len() > LIGNES_MAX {
            ui.label(
                egui::RichText::new(format!(
                    "Affichage limité aux {LIGNES_MAX} premières. Affinez la recherche ou exportez en CSV."
                ))
                .color(couleurs::TEXTE_DISCRET),
            );
        }
    });
}
