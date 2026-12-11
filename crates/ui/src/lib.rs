//! Thème visuel partagé par les trois applications (style Bootstrap : blanc et bleu).

use eframe::egui::{
    self, Color32, CornerRadius, FontId, Frame, Margin, Response, RichText, Shadow, Stroke, Ui,
};

/// Palette inspirée de Bootstrap 5.
pub mod couleurs {
    use eframe::egui::Color32;

    pub const PRIMAIRE: Color32 = Color32::from_rgb(13, 110, 253); // #0d6efd
    pub const PRIMAIRE_SURVOL: Color32 = Color32::from_rgb(11, 94, 215); // #0b5ed7
    pub const PRIMAIRE_ACTIF: Color32 = Color32::from_rgb(10, 88, 202); // #0a58ca
    pub const PRIMAIRE_PALE: Color32 = Color32::from_rgb(207, 226, 255); // #cfe2ff
    pub const FOND: Color32 = Color32::from_rgb(248, 249, 250); // #f8f9fa
    pub const BLANC: Color32 = Color32::WHITE;
    pub const BORDURE: Color32 = Color32::from_rgb(222, 226, 230); // #dee2e6
    pub const TEXTE: Color32 = Color32::from_rgb(33, 37, 41); // #212529
    pub const TEXTE_DISCRET: Color32 = Color32::from_rgb(108, 117, 125); // #6c757d
    pub const DANGER: Color32 = Color32::from_rgb(220, 53, 69); // #dc3545
    pub const DANGER_FOND: Color32 = Color32::from_rgb(248, 215, 218); // #f8d7da
    pub const SUCCES: Color32 = Color32::from_rgb(25, 135, 84); // #198754
    pub const SUCCES_FOND: Color32 = Color32::from_rgb(209, 231, 221); // #d1e7dd
}

use couleurs::*;

const RAYON: u8 = 6;

/// À appeler une seule fois au démarrage : `ui::appliquer_theme(&cc.egui_ctx)`.
pub fn appliquer_theme(ctx: &egui::Context) {
    ctx.set_theme(egui::Theme::Light);

    ctx.all_styles_mut(|style| {
        // Tailles de texte
        use egui::TextStyle::*;
        style.text_styles.insert(Heading, FontId::proportional(26.0));
        style.text_styles.insert(Body, FontId::proportional(16.0));
        style.text_styles.insert(Button, FontId::proportional(16.0));
        style.text_styles.insert(Small, FontId::proportional(13.0));

        // Espacements
        style.spacing.item_spacing = egui::vec2(10.0, 10.0);
        style.spacing.button_padding = egui::vec2(16.0, 8.0);
        style.spacing.interact_size.y = 38.0;

        let v = &mut style.visuals;
        v.dark_mode = false;
        v.override_text_color = Some(TEXTE);
        v.panel_fill = FOND;
        v.window_fill = BLANC;
        v.extreme_bg_color = BLANC; // fond des champs de saisie
        v.faint_bg_color = FOND;
        v.window_stroke = Stroke::new(1.0, BORDURE);
        v.hyperlink_color = PRIMAIRE;
        v.selection.bg_fill = PRIMAIRE_PALE;
        v.selection.stroke = Stroke::new(1.0, PRIMAIRE);
        v.window_shadow = Shadow::NONE;
        v.popup_shadow = Shadow::NONE;

        let rayon = CornerRadius::same(RAYON);

        // Repos
        v.widgets.inactive.bg_fill = BLANC;
        v.widgets.inactive.weak_bg_fill = BLANC;
        v.widgets.inactive.bg_stroke = Stroke::new(1.0, BORDURE);
        v.widgets.inactive.fg_stroke = Stroke::new(1.0, TEXTE);
        v.widgets.inactive.corner_radius = rayon;

        // Survol
        v.widgets.hovered.bg_fill = BLANC;
        v.widgets.hovered.weak_bg_fill = TEXTE_DISCRET;
        v.widgets.hovered.bg_stroke = Stroke::new(1.0, PRIMAIRE);
        v.widgets.hovered.fg_stroke = Stroke::new(1.0, TEXTE);
        v.widgets.hovered.corner_radius = rayon;

        // Actif (clic) et focus
        v.widgets.active.bg_fill = PRIMAIRE_PALE;
        v.widgets.active.weak_bg_fill = PRIMAIRE_PALE;
        v.widgets.active.bg_stroke = Stroke::new(1.0, PRIMAIRE);
        v.widgets.active.fg_stroke = Stroke::new(1.0, TEXTE);
        v.widgets.active.corner_radius = rayon;

        v.widgets.noninteractive.bg_fill = BLANC;
        v.widgets.noninteractive.bg_stroke = Stroke::new(1.0, BORDURE);
        v.widgets.noninteractive.fg_stroke = Stroke::new(1.0, TEXTE);
        v.widgets.noninteractive.corner_radius = rayon;
    });
}

/// Bouton plein bleu (action principale), façon `btn btn-primary`.
pub fn bouton_primaire(ui: &mut Ui, texte: &str, largeur: f32) -> Response {
    ui.scope(|ui| {
        let w = &mut ui.visuals_mut().widgets;
        w.inactive.weak_bg_fill = PRIMAIRE;
        w.inactive.bg_stroke = Stroke::new(1.0, PRIMAIRE);
        w.hovered.weak_bg_fill = PRIMAIRE_SURVOL;
        w.hovered.bg_stroke = Stroke::new(1.0, PRIMAIRE_SURVOL);
        w.active.weak_bg_fill = PRIMAIRE_ACTIF;
        w.active.bg_stroke = Stroke::new(1.0, PRIMAIRE_ACTIF);
        for etat in [&mut w.inactive, &mut w.hovered, &mut w.active] {
            etat.fg_stroke = Stroke::new(1.0, BLANC);
        }
        let bouton = egui::Button::new(RichText::new(texte).color(BLANC).strong());
        ui.add_sized([largeur, 40.0], bouton)
    })
    .inner
}

/// Bouton contour bleu (action secondaire), façon `btn btn-outline-primary`.
pub fn bouton_secondaire(ui: &mut Ui, texte: &str, largeur: f32) -> Response {
    ui.scope(|ui| {
        let w = &mut ui.visuals_mut().widgets;
        w.inactive.weak_bg_fill = BLANC;
        w.inactive.bg_stroke = Stroke::new(1.0, PRIMAIRE);
        w.hovered.weak_bg_fill = PRIMAIRE;
        w.hovered.bg_stroke = Stroke::new(1.0, PRIMAIRE);
        w.hovered.fg_stroke = Stroke::new(1.0, BLANC);
        w.active.weak_bg_fill = PRIMAIRE_ACTIF;
        w.active.fg_stroke = Stroke::new(1.0, BLANC);
        let bouton = egui::Button::new(RichText::new(texte).color(PRIMAIRE));
        ui.add_sized([largeur, 40.0], bouton)
    })
    .inner
}

/// Carte blanche à bordure fine, façon `card`.
pub fn carte<R>(ui: &mut Ui, contenu: impl FnOnce(&mut Ui) -> R) -> R {
    Frame::new()
        .fill(BLANC)
        .stroke(Stroke::new(1.0, BORDURE))
        .corner_radius(CornerRadius::same(8))
        .inner_margin(Margin::same(24))
        .show(ui, contenu)
        .inner
}

/// Barre de navigation bleue en haut de la fenêtre, façon `navbar bg-primary`.
/// Le contenu (titre, boutons...) se dessine dans la closure.
pub fn barre_navigation<R>(ui: &mut Ui, contenu: impl FnOnce(&mut Ui) -> R) -> R {
    Frame::new()
        .fill(PRIMAIRE)
        .inner_margin(Margin::symmetric(20, 12))
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.horizontal(contenu).inner
        })
        .inner
}

/// Titre de la barre de navigation (texte blanc).
pub fn titre_navbar(ui: &mut Ui, texte: &str) {
    ui.label(RichText::new(texte).color(BLANC).size(20.0).strong());
}

/// Petit libellé au-dessus d'un champ, façon `form-label`.
pub fn libelle(ui: &mut Ui, texte: &str) {
    ui.label(RichText::new(texte).strong());
}

/// Champ de saisie avec bordure bleue au focus, façon `form-control`.
pub fn champ(ui: &mut Ui, valeur: &mut String, indication: &str, mot_de_passe: bool, largeur: f32) -> Response {
    ui.scope(|ui| {
        let v = ui.visuals_mut();
        v.selection.stroke = Stroke::new(2.0, PRIMAIRE);
        ui.add_sized(
            [largeur, 40.0],
            egui::TextEdit::singleline(valeur)
                .password(mot_de_passe)
                .hint_text(RichText::new(indication).color(TEXTE_DISCRET))
                .margin(Margin::symmetric(12, 9))
                .align(egui::Align2::LEFT_CENTER),
        )
    })
    .inner
}

fn alerte(ui: &mut Ui, texte: &str, fond: Color32, bordure: Color32, couleur_texte: Color32, largeur: f32) {
    if texte.is_empty() {
        return;
    }
    Frame::new()
        .fill(fond)
        .stroke(Stroke::new(1.0, bordure))
        .corner_radius(CornerRadius::same(RAYON))
        .inner_margin(Margin::symmetric(14, 10))
        .show(ui, |ui| {
            ui.set_width(largeur - 28.0);
            ui.label(RichText::new(texte).color(couleur_texte));
        });
}

/// Bandeau rouge, façon `alert alert-danger` (n'affiche rien si le texte est vide).
pub fn alerte_erreur(ui: &mut Ui, texte: &str, largeur: f32) {
    alerte(ui, texte, DANGER_FOND, Color32::from_rgb(241, 174, 181), Color32::from_rgb(132, 32, 41), largeur);
}

/// Bandeau vert, façon `alert alert-success`.
pub fn alerte_succes(ui: &mut Ui, texte: &str, largeur: f32) {
    alerte(ui, texte, SUCCES_FOND, Color32::from_rgb(163, 207, 187), Color32::from_rgb(15, 81, 50), largeur);
}