//! ============================================================================
//!  CRATE `ui` : le thème et les composants visuels partagés par les 3 applications
//! ============================================================================
//!
//! Style : doux et aéré. Fond bleu-gris très clair, cartes blanches aux coins arrondis
//! avec une ombre légère, bleu adouci, animations courtes.
//!
//! CONTENU :
//!   - `couleurs`          : la palette (modifie-la ici pour changer TOUTES les applications)
//!   - `appliquer_theme`   : réglages globaux (arrondis, espacements, polices)
//!   - `bouton_primaire` / `bouton_secondaire` : boutons avec animation au survol
//!   - `carte` / `cadre_doux` : cadres blancs à ombre douce
//!   - `champ`, `libelle`, `alerte_*` : formulaires et messages
//!   - `barre_navigation`  : barre bleue du haut (utilisée par le kiosk et le serveur)
//!   - `glisser`           : animation « glissement + apparition en fondu » d'un contenu
//!   - `barre_laterale`    : menu latéral repliable avec indicateur animé
//!
//! COMMENT FONCTIONNENT LES ANIMATIONS D'EGUI :
//!   `ctx.animate_bool_with_time(id, condition, durée)` renvoie un nombre qui glisse
//!   progressivement de 0.0 à 1.0 (quand `condition` devient vrai) et de 1.0 à 0.0 (quand
//!   elle devient fausse). On s'en sert ensuite pour mélanger deux couleurs, décaler un
//!   élément, etc. egui redessine tout seul pendant l'animation.

use std::collections::hash_map::DefaultHasher;
use std::hash::{Hash, Hasher};

use eframe::egui::{
    self, vec2, Align, Align2, Color32, CornerRadius, CursorIcon, FontId, Frame, Layout,
    Margin, Painter, Pos2, Rect, Response, RichText, Sense, Shadow, Stroke, StrokeKind, Ui,
};

// ============================================================================
//  LA PALETTE
// ============================================================================

/// Toutes les couleurs. Change une valeur ici : les 3 applications suivent.
pub mod couleurs {
    use eframe::egui::Color32;

    pub const PRIMAIRE: Color32 = Color32::from_rgb(79, 125, 243); // bleu doux
    pub const PRIMAIRE_SURVOL: Color32 = Color32::from_rgb(63, 108, 226);
    pub const PRIMAIRE_ACTIF: Color32 = Color32::from_rgb(52, 92, 205);
    pub const PRIMAIRE_PALE: Color32 = Color32::from_rgb(232, 239, 255); // fond des éléments actifs
    pub const FOND: Color32 = Color32::from_rgb(244, 246, 251); // fond des fenêtres
    pub const BLANC: Color32 = Color32::WHITE;
    pub const BORDURE: Color32 = Color32::from_rgb(233, 237, 245);
    pub const TEXTE: Color32 = Color32::from_rgb(31, 42, 68); // bleu nuit (plus doux que le noir)
    pub const TEXTE_DISCRET: Color32 = Color32::from_rgb(123, 135, 155);
    pub const DANGER: Color32 = Color32::from_rgb(229, 85, 95);
    pub const DANGER_FOND: Color32 = Color32::from_rgb(253, 236, 238);
    pub const SUCCES: Color32 = Color32::from_rgb(46, 170, 120);
    pub const SUCCES_FOND: Color32 = Color32::from_rgb(226, 246, 238);
}

use couleurs::*;

/// Arrondi des boutons et des champs (en pixels). Plus grand = plus doux.
const RAYON: u8 = 10;

/// Arrondi des cartes.
const RAYON_CARTE: u8 = 14;

/// Mélange deux couleurs : `t = 0.0` donne `a`, `t = 1.0` donne `b`.
fn melange(a: Color32, b: Color32, t: f32) -> Color32 {
    a.lerp_to_gamma(b, t)
}

/// Une ombre très légère sous les cartes.
pub fn ombre_douce() -> Shadow {
    Shadow {
        offset: [0, 4],
        blur: 18,
        spread: 0,
        color: Color32::from_black_alpha(16),
    }
}

// ============================================================================
//  LE THÈME GLOBAL
// ============================================================================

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

        // Durée des animations internes d'egui (en secondes)
        style.animation_time = 0.15;

        let v = &mut style.visuals;
        v.dark_mode = false;
        v.override_text_color = Some(TEXTE);
        v.panel_fill = FOND;
        v.window_fill = BLANC;
        v.extreme_bg_color = Color32::from_rgb(247, 249, 253); // fond des champs de saisie
        v.faint_bg_color = Color32::from_rgb(248, 250, 253); // lignes grisées des tableaux
        v.window_stroke = Stroke::new(1.0, BORDURE);
        v.hyperlink_color = PRIMAIRE;
        v.selection.bg_fill = PRIMAIRE_PALE;
        v.selection.stroke = Stroke::new(1.0, PRIMAIRE);
        v.window_shadow = ombre_douce();
        v.popup_shadow = ombre_douce();

        let rayon = CornerRadius::same(RAYON);

        // Repos
        v.widgets.inactive.bg_fill = BLANC;
        v.widgets.inactive.weak_bg_fill = BLANC;
        v.widgets.inactive.bg_stroke = Stroke::new(1.0, BORDURE);
        v.widgets.inactive.fg_stroke = Stroke::new(1.0, TEXTE);
        v.widgets.inactive.corner_radius = rayon;

        // Survol : léger fond bleuté
        v.widgets.hovered.bg_fill = PRIMAIRE_PALE;
        v.widgets.hovered.weak_bg_fill = PRIMAIRE_PALE;
        v.widgets.hovered.bg_stroke = Stroke::new(1.0, melange(BORDURE, PRIMAIRE, 0.5));
        v.widgets.hovered.fg_stroke = Stroke::new(1.0, TEXTE);
        v.widgets.hovered.corner_radius = rayon;

        // Clic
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

// ============================================================================
//  LES BOUTONS (animés au survol)
// ============================================================================

#[derive(Clone, Copy, PartialEq)]
enum StyleBouton {
    Plein,   // fond bleu
    Contour, // fond blanc, bordure bleue
}

/// Dessine un bouton « maison » (au lieu du bouton standard d'egui) pour pouvoir
/// animer ses couleurs et lui donner une ombre au survol.
fn bouton_anime(ui: &mut Ui, texte: &str, largeur: f32, style: StyleBouton) -> Response {
    // 1. On réserve la place (largeur donnée, 42 pixels de haut) et on la rend cliquable.
    let (rect, reponse) = ui.allocate_exact_size(vec2(largeur, 42.0), Sense::click());

    // 2. États du bouton. Un bouton grisé (add_enabled_ui(false, ...)) ne réagit pas.
    let actif = ui.is_enabled();
    let survol = actif && reponse.hovered();
    let enfonce = actif && reponse.is_pointer_button_down_on();

    // 3. `t` glisse de 0.0 à 1.0 en 0,15 s quand la souris arrive dessus (et inversement).
    let t = ui.ctx().animate_bool_with_time(reponse.id.with("survol"), survol, 0.15);

    if ui.is_rect_visible(rect) {
        // Petit effet « enfoncé » : le bouton rétrécit d'un pixel et demi pendant le clic.
        let rect = if enfonce { rect.shrink(1.5) } else { rect };
        let rayon = CornerRadius::same(RAYON);

        // 4. Les couleurs dépendent du style, de l'état (grisé ou non) et de `t`.
        let (fond, bordure, couleur_texte) = match (style, actif) {
            (StyleBouton::Plein, true) => (melange(PRIMAIRE, PRIMAIRE_SURVOL, t), None, BLANC),
            (StyleBouton::Contour, true) => (
                melange(BLANC, PRIMAIRE, t),
                Some(PRIMAIRE),
                melange(PRIMAIRE, BLANC, t),
            ),
            (_, false) => (Color32::from_rgb(235, 239, 246), None, TEXTE_DISCRET),
        };

        let peintre = ui.painter();

        // Ombre bleutée qui apparaît au survol (boutons pleins seulement).
        if style == StyleBouton::Plein && actif && t > 0.0 {
            let ombre = Shadow {
                offset: [0, 4],
                blur: 14,
                spread: 0,
                color: PRIMAIRE.gamma_multiply(0.35 * t),
            };
            peintre.add(ombre.as_shape(rect, rayon));
        }

        peintre.rect_filled(rect, rayon, fond);
        if let Some(couleur) = bordure {
            peintre.rect_stroke(rect, rayon, Stroke::new(1.5, couleur), StrokeKind::Inside);
        }
        peintre.text(
            rect.center(),
            Align2::CENTER_CENTER,
            texte,
            FontId::proportional(16.0),
            couleur_texte,
        );
    }

    // Le curseur devient une main quand on survole un bouton actif.
    if actif {
        reponse.on_hover_cursor(CursorIcon::PointingHand)
    } else {
        reponse
    }
}

/// Bouton plein bleu (action principale).
pub fn bouton_primaire(ui: &mut Ui, texte: &str, largeur: f32) -> Response {
    bouton_anime(ui, texte, largeur, StyleBouton::Plein)
}

/// Bouton à contour bleu (action secondaire).
pub fn bouton_secondaire(ui: &mut Ui, texte: &str, largeur: f32) -> Response {
    bouton_anime(ui, texte, largeur, StyleBouton::Contour)
}

// ============================================================================
//  CARTES ET CADRES
// ============================================================================

/// Un cadre blanc aux coins arrondis, bordure très fine et ombre légère.
/// Utilise-le comme base de toutes les cartes : `ui::cadre_doux().show(ui, |ui| { ... })`.
pub fn cadre_doux() -> Frame {
    Frame::new()
        .fill(BLANC)
        .stroke(Stroke::new(1.0, BORDURE))
        .corner_radius(CornerRadius::same(RAYON_CARTE))
        .inner_margin(Margin::same(18))
        .shadow(ombre_douce())
}

/// Carte avec de grandes marges (formulaires de connexion, confirmation...).
pub fn carte<R>(ui: &mut Ui, contenu: impl FnOnce(&mut Ui) -> R) -> R {
    cadre_doux().inner_margin(Margin::same(26)).show(ui, contenu).inner
}

/// Barre de navigation bleue en haut de la fenêtre (kiosk et serveur).
pub fn barre_navigation<R>(ui: &mut Ui, contenu: impl FnOnce(&mut Ui) -> R) -> R {
    Frame::new()
        .fill(PRIMAIRE)
        .inner_margin(Margin::symmetric(22, 14))
        .shadow(ombre_douce())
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

// ============================================================================
//  FORMULAIRES ET MESSAGES
// ============================================================================

/// Petit libellé au-dessus d'un champ.
pub fn libelle(ui: &mut Ui, texte: &str) {
    ui.label(RichText::new(texte).strong());
}

/// Champ de saisie : fond clair, coins arrondis, bordure bleue quand il est actif.
pub fn champ(ui: &mut Ui, valeur: &mut String, indication: &str, mot_de_passe: bool, largeur: f32) -> Response {
    ui.scope(|ui| {
        let v = ui.visuals_mut();
        v.selection.stroke = Stroke::new(2.0, PRIMAIRE);
        ui.add_sized(
            [largeur, 42.0],
            egui::TextEdit::singleline(valeur)
                .password(mot_de_passe)
                .hint_text(RichText::new(indication).color(TEXTE_DISCRET))
                .margin(Margin::symmetric(14, 10))
                .align(Align2::LEFT_CENTER),
        )
    })
    .inner
}

fn alerte(ui: &mut Ui, texte: &str, fond: Color32, couleur_texte: Color32, largeur: f32) {
    if texte.is_empty() {
        return;
    }
    Frame::new()
        .fill(fond)
        .corner_radius(CornerRadius::same(RAYON))
        .inner_margin(Margin::symmetric(14, 10))
        .show(ui, |ui| {
            ui.set_width(largeur - 28.0);
            ui.label(RichText::new(texte).color(couleur_texte));
        });
}

/// Bandeau rouge pâle (n'affiche rien si le texte est vide).
pub fn alerte_erreur(ui: &mut Ui, texte: &str, largeur: f32) {
    alerte(ui, texte, DANGER_FOND, Color32::from_rgb(160, 40, 52), largeur);
}

/// Bandeau vert pâle.
pub fn alerte_succes(ui: &mut Ui, texte: &str, largeur: f32) {
    alerte(ui, texte, SUCCES_FOND, Color32::from_rgb(22, 105, 70), largeur);
}

// ============================================================================
//  ANIMATION DE TRANSITION : `glisser`
// ============================================================================

/// D'où vient le contenu qui apparaît.
#[derive(Clone, Copy)]
pub enum Glissement {
    /// Il monte légèrement depuis le bas (idéal pour changer d'onglet).
    Haut,
    /// Il arrive de la droite (idéal pour changer d'écran).
    Droite,
}

/// Dessine `contenu` avec une animation d'entrée (glissement + fondu) chaque fois que `cle` change.
///
/// `cle` peut être n'importe quelle valeur « hashable » qui identifie ce qui est affiché :
/// un numéro d'onglet, un enum d'écran... Tant qu'elle ne change pas, aucune animation.
///
/// Exemple :  `ui::glisser(ui, self.onglet_actif, ui::Glissement::Haut, |ui| { ... });`
pub fn glisser<R>(ui: &mut Ui, cle: impl Hash, sens: Glissement, contenu: impl FnOnce(&mut Ui) -> R) -> R {
    const DUREE: f64 = 0.28; // secondes

    let ctx = ui.ctx().clone();
    let id = ui.scope_id().with("ui_glisser");

    // On transforme la clé en un simple nombre pour pouvoir la comparer d'une image à l'autre.
    let mut hasheur = DefaultHasher::new();
    cle.hash(&mut hasheur);
    let cle_actuelle = hasheur.finish();

    let maintenant = ui.input(|i| i.time);

    // On relit en mémoire : (la clé de la dernière image, l'heure de début de l'animation).
    // Au tout premier affichage, l'heure de début est « -infini » : pas d'animation au lancement.
    let (derniere_cle, mut debut) = ctx.data_mut(|d| {
        *d.get_temp_mut_or_insert_with(id, || (cle_actuelle, f64::NEG_INFINITY))
    });

    // La clé a changé : on démarre une nouvelle animation.
    if derniere_cle != cle_actuelle {
        debut = maintenant;
        ctx.data_mut(|d| d.insert_temp(id, (cle_actuelle, debut)));
    }

    // Progression de 0.0 à 1.0, puis « ralentissement en fin de course » (easing cubique).
    let t = ((maintenant - debut) / DUREE).clamp(0.0, 1.0) as f32;
    let progression = 1.0 - (1.0 - t).powi(3);
    if t < 1.0 {
        ctx.request_repaint(); // on continue à redessiner tant que l'animation dure
    }

    match sens {
        Glissement::Haut => ui
            .scope(|ui| {
                ui.set_opacity(progression);
                ui.add_space((1.0 - progression) * 24.0);
                contenu(ui)
            })
            .inner,
        Glissement::Droite => Frame::new()
            .inner_margin(Margin { left: ((1.0 - progression) * 60.0) as i8, ..Default::default() })
            .show(ui, |ui| {
                ui.set_opacity(progression);
                contenu(ui)
            })
            .inner,
    }
}

// ============================================================================
//  LES ICÔNES (dessinées à la main, sans police ni image)
// ============================================================================

/// Les icônes disponibles pour la barre latérale.
#[derive(Clone, Copy, PartialEq)]
pub enum Icone {
    Tableau,
    Equipe,
    Commandes,
    Comptes,
    Sortie,
    Menu,
}

impl Icone {
    /// Dessine l'icône centrée sur `c`, dans un carré d'environ 22 x 22 pixels.
    fn dessiner(self, p: &Painter, c: Pos2, couleur: Color32) {
        let trait_epais = Stroke::new(2.0, couleur);
        let trait_fin = Stroke::new(1.6, couleur);
        let point = |dx: f32, dy: f32| c + vec2(dx, dy);

        match self {
            // 4 petits carrés arrondis (grille de tableau de bord)
            Icone::Tableau => {
                for (dx, dy) in [(-1.0, -1.0), (1.0, -1.0), (-1.0, 1.0), (1.0, 1.0)] {
                    let r = Rect::from_center_size(point(dx * 5.5, dy * 5.5), vec2(8.0, 8.0));
                    p.rect_filled(r, 2.5, couleur);
                }
            }
            // Deux personnes
            Icone::Equipe => {
                for (dx, rayon) in [(-5.0, 3.6), (5.0, 3.6)] {
                    p.circle_filled(point(dx, -4.5), rayon, couleur);
                    let corps = Rect::from_center_size(point(dx, 5.0), vec2(9.0, 7.0));
                    p.rect_filled(corps, CornerRadius { nw: 5, ne: 5, sw: 1, se: 1 }, couleur);
                }
            }
            // Une feuille avec des lignes (liste de commandes)
            Icone::Commandes => {
                let feuille = Rect::from_center_size(c, vec2(16.0, 20.0));
                p.rect_stroke(feuille, 3.0, trait_epais, StrokeKind::Inside);
                for dy in [-4.0, 0.0, 4.0] {
                    p.line_segment([point(-4.0, dy), point(4.0, dy)], trait_fin);
                }
            }
            // Une personne avec un petit « + »
            Icone::Comptes => {
                p.circle_filled(point(-2.0, -4.5), 4.2, couleur);
                let corps = Rect::from_center_size(point(-2.0, 6.0), vec2(14.0, 8.0));
                p.rect_filled(corps, CornerRadius { nw: 7, ne: 7, sw: 1, se: 1 }, couleur);
                p.line_segment([point(7.0, -8.0), point(7.0, -2.0)], trait_fin);
                p.line_segment([point(4.0, -5.0), point(10.0, -5.0)], trait_fin);
            }
            // Une porte et une flèche qui en sort
            Icone::Sortie => {
                p.line_segment([point(-2.0, -9.0), point(-8.0, -9.0)], trait_epais);
                p.line_segment([point(-8.0, -9.0), point(-8.0, 9.0)], trait_epais);
                p.line_segment([point(-8.0, 9.0), point(-2.0, 9.0)], trait_epais);
                p.line_segment([point(-3.0, 0.0), point(8.0, 0.0)], trait_epais);
                p.line_segment([point(4.0, -4.0), point(8.0, 0.0)], trait_epais);
                p.line_segment([point(4.0, 4.0), point(8.0, 0.0)], trait_epais);
            }
            // Trois traits (bouton « hamburger »)
            Icone::Menu => {
                for dy in [-6.0, 0.0, 6.0] {
                    p.line_segment([point(-9.0, dy), point(9.0, dy)], trait_epais);
                }
            }
        }
    }
}

// ============================================================================
//  LA BARRE LATÉRALE
// ============================================================================

const LARGEUR_DEPLOYEE: f32 = 250.0;
const LARGEUR_REPLIEE: f32 = 76.0;
const HAUTEUR_LIGNE: f32 = 46.0;

/// Dessine UNE ligne de la barre latérale (icône + texte) et renvoie sa réponse (clic...).
/// `alpha_texte` va de 0.0 (texte invisible, barre repliée) à 1.0 (texte visible).
fn ligne_navigation(
    ui: &mut Ui,
    icone: Icone,
    titre: &str,
    actif: bool,
    replie: bool,
    alpha_texte: f32,
) -> Response {
    let (rect, reponse) = ui.allocate_exact_size(vec2(ui.available_width(), HAUTEUR_LIGNE), Sense::click());

    // Animation de survol (0.0 -> 1.0).
    let survol = ui.ctx().animate_bool_with_time(reponse.id.with("survol"), reponse.hovered(), 0.15);

    // Couleur de l'icône et du texte : bleue si actif, sinon grise qui fonce au survol.
    let couleur = if actif { PRIMAIRE } else { melange(TEXTE_DISCRET, TEXTE, survol) };

    if ui.is_rect_visible(rect) {
        let peintre = ui.painter().with_clip_rect(rect);

        // Léger fond au survol (seulement si la ligne n'est pas l'élément actif :
        // celui-là a déjà son fond bleu pâle, dessiné par l'indicateur animé).
        if !actif {
            peintre.rect_filled(rect, CornerRadius::same(12), FOND.gamma_multiply(survol));
        }

        // L'icône est toujours à 28 px du bord gauche : elle reste fixe quand la barre se replie.
        icone.dessiner(&peintre, Pos2::new(rect.left() + 28.0, rect.center().y), couleur);

        if alpha_texte > 0.02 {
            peintre.text(
                Pos2::new(rect.left() + 60.0, rect.center().y),
                Align2::LEFT_CENTER,
                titre,
                FontId::proportional(16.0),
                couleur.gamma_multiply(alpha_texte),
            );
        }
    }

    let reponse = reponse.on_hover_cursor(CursorIcon::PointingHand);
    // Barre repliée : une info-bulle indique le nom de la rubrique.
    if replie {
        reponse.on_hover_text(titre)
    } else {
        reponse
    }
}

/// Le menu latéral. À appeler AVANT le panneau central de la fenêtre.
///
/// - `titre_app`    : le nom affiché en haut quand la barre est dépliée
/// - `elements`     : les rubriques principales (icône + titre)
/// - `actif`        : l'indice de la rubrique actuellement affichée
/// - `replie`       : l'état replié/déplié (modifié quand on clique sur le bouton ☰)
/// - `utilisateur`  : le nom de la personne connectée (affiché en bas)
/// - `bas`          : les rubriques placées tout en bas (par exemple « Se déconnecter »)
///
/// Retourne `Some(indice)` si on a cliqué sur une rubrique. L'indice compte d'abord les
/// `elements`, puis les `bas` à la suite (ex. 4 éléments : `bas[0]` a l'indice 4).
pub fn barre_laterale(
    ui: &mut Ui,
    titre_app: &str,
    elements: &[(Icone, &str)],
    actif: usize,
    replie: &mut bool,
    utilisateur: Option<&str>,
    bas: &[(Icone, &str)],
) -> Option<usize> {
    let ctx = ui.ctx().clone();
    let mut clic: Option<usize> = None;

    // Identifiants stables pour mémoriser les animations d'une image à l'autre.
    let ui_id_largeur = ui.make_persistent_id("barre_laterale_largeur");
    let ui_id_indicateur = ui.make_persistent_id("barre_laterale_indicateur");

    // La largeur glisse doucement entre 76 px (repliée) et 250 px (dépliée).
    let cible = if *replie { LARGEUR_REPLIEE } else { LARGEUR_DEPLOYEE };
    let largeur = ctx.animate_value_with_time(ui_id_largeur, cible, 0.22);

    // Le texte apparaît en fondu quand la barre est presque entièrement dépliée.
    let alpha_texte = ((largeur - 140.0) / 80.0).clamp(0.0, 1.0);

    egui::Panel::left("barre_laterale")
        .exact_size(largeur)
        .resizable(false)
        .frame(
            Frame::new()
                .fill(BLANC)
                .inner_margin(Margin::symmetric(10, 16))
                .shadow(Shadow { offset: [2, 0], blur: 16, spread: 0, color: Color32::from_black_alpha(10) }),
        )
        .show(ui, |ui| {
            ui.spacing_mut().item_spacing.y = 6.0;

            // --- En-tête : bouton ☰ (replier/déplier) + nom de l'application ---
            let entete = ligne_navigation(ui, Icone::Menu, titre_app, false, *replie, alpha_texte);
            if entete.clicked() {
                *replie = !*replie;
            }
            ui.add_space(14.0);

            // --- Rubriques principales ---
            // `haut` : position verticale du début de la liste (sert à placer l'indicateur).
            let haut = ui.cursor().top();
            let pas = HAUTEUR_LIGNE + ui.spacing().item_spacing.y;

            // L'indicateur (fond bleu pâle + petite barre bleue) GLISSE vers la rubrique active.
            let y_cible = haut + actif as f32 * pas;
            let y = ctx.animate_value_with_time(ui_id_indicateur, y_cible, 0.2);
            let zone = Rect::from_min_size(Pos2::new(ui.max_rect().left(), y), vec2(ui.available_width(), HAUTEUR_LIGNE));
            ui.painter().rect_filled(zone, CornerRadius::same(12), PRIMAIRE_PALE);
            let barre = Rect::from_min_size(zone.left_center() - vec2(0.0, 11.0), vec2(4.0, 22.0));
            ui.painter().rect_filled(barre, CornerRadius::same(2), PRIMAIRE);

            for (i, (icone, titre)) in elements.iter().enumerate() {
                if ligne_navigation(ui, *icone, titre, i == actif, *replie, alpha_texte).clicked() {
                    clic = Some(i);
                }
            }

            // --- Bas de la barre : utilisateur et rubriques du bas ---
            // Dans une disposition « de bas en haut », le premier élément dessiné est tout en bas.
            ui.with_layout(Layout::bottom_up(Align::Min), |ui| {
                for (i, (icone, titre)) in bas.iter().enumerate().rev() {
                    if ligne_navigation(ui, *icone, titre, false, *replie, alpha_texte).clicked() {
                        clic = Some(elements.len() + i);
                    }
                }

                if let Some(nom) = utilisateur {
                    ui.add_space(8.0);
                    let (rect, _) = ui.allocate_exact_size(vec2(ui.available_width(), HAUTEUR_LIGNE), Sense::hover());
                    let peintre = ui.painter().with_clip_rect(rect);
                    // Pastille avec l'initiale
                    let centre = Pos2::new(rect.left() + 28.0, rect.center().y);
                    peintre.circle_filled(centre, 16.0, PRIMAIRE_PALE);
                    let initiale = nom.chars().next().unwrap_or('?').to_uppercase().to_string();
                    peintre.text(centre, Align2::CENTER_CENTER, initiale, FontId::proportional(16.0), PRIMAIRE);
                    if alpha_texte > 0.02 {
                        peintre.text(
                            Pos2::new(rect.left() + 60.0, rect.center().y),
                            Align2::LEFT_CENTER,
                            nom,
                            FontId::proportional(15.0),
                            TEXTE.gamma_multiply(alpha_texte),
                        );
                    }
                }
            });
        });

    clic
}
