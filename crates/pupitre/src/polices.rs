// SPDX-License-Identifier: GPL-3.0-or-later
//! Polices embarquées (Luciole Mono, B612 Mono, Atkinson Hyperlegible Mono, IBM Plex Mono,
//! Nordwand Mono, Ioskeley Mono) : ajoutées à fontconfig pour ce seul processus, sans rien installer chez
//! l'utilisateur. Liste des familles à chasse fixe (`pupitre polices`) et relecture de
//! fontconfig quand une police est installée pendant que Pupitre tourne.

use gtk::glib::translate::from_glib_none;
use gtk::pango;
use gtk::prelude::*;
use pupitre_i18n::{ta, ArgI18n};
use std::cell::Cell;
use std::ffi::{c_int, c_uchar, c_void, CString};
use std::io::Write;
use std::os::unix::ffi::OsStrExt;
use std::path::{Path, PathBuf};

#[link(name = "fontconfig")]
extern "C" {
    /// `FcConfigAppFontAddDir` ; `config` nul = configuration courante. Renvoie FcFalse (0)
    /// si le dossier n'a pas pu être lu.
    fn FcConfigAppFontAddDir(config: *mut c_void, dir: *const c_uchar) -> c_int;
    /// Relit la configuration et les dossiers de polices (nouvelle configuration courante).
    /// Les dossiers ajoutés par `FcConfigAppFontAddDir` sont perdus : à rajouter ensuite.
    fn FcInitReinitialize() -> c_int;
    /// Dossiers de polices lus (sous-dossiers compris) ; liste à libérer par `FcStrListDone`.
    fn FcConfigGetFontDirs(config: *mut c_void) -> *mut c_void;
    /// Dossiers de polices nommés par la configuration (même absents).
    fn FcConfigGetConfigDirs(config: *mut c_void) -> *mut c_void;
    /// Fichiers de configuration lus.
    fn FcConfigGetConfigFiles(config: *mut c_void) -> *mut c_void;
    /// Élément suivant (chaîne possédée par la liste), nul à la fin.
    fn FcStrListNext(liste: *mut c_void) -> *const c_uchar;
    fn FcStrListDone(liste: *mut c_void);
}

#[link(name = "pangocairo-1.0")]
extern "C" {
    /// Table de polices par défaut de Pango (celle de GTK) ; ne demande aucun affichage.
    fn pango_cairo_font_map_get_default() -> *mut c_void;
}

#[link(name = "pangoft2-1.0")]
extern "C" {
    /// Informe la table de polices que la configuration fontconfig a changé.
    fn pango_fc_font_map_config_changed(fontmap: *mut c_void);
}

/// Une police fournie avec Pupitre : famille, début du nom des fichiers
/// (`<fichiers>-Regular.ttf`, `-Bold`, `-Italic`, `-BoldItalic`), fichier de licence et clé
/// du texte qui nomme la licence (et l'attribution qu'elle exige) dans « À propos ».
pub struct PoliceEmbarquee {
    pub famille: &'static str,
    pub fichiers: &'static str,
    pub licence: &'static str,
    pub licence_nom: &'static str,
}

/// Licence SIL Open Font License 1.1.
const OFL: &str = "apropos-licence-ofl";

/// La première est la police par défaut (`Config::default`) et la police de secours.
pub const POLICES_EMBARQUEES: &[PoliceEmbarquee] = &[
    PoliceEmbarquee {
        famille: "Luciole Mono",
        fichiers: "LucioleMono",
        licence: "CC-BY-4.0-LucioleMono.txt",
        licence_nom: "apropos-licence-luciole",
    },
    PoliceEmbarquee {
        famille: "B612 Mono",
        fichiers: "B612Mono",
        licence: "OFL-B612.txt",
        licence_nom: OFL,
    },
    PoliceEmbarquee {
        famille: "Atkinson Hyperlegible Mono",
        fichiers: "AtkinsonHyperlegibleMono",
        licence: "OFL-AtkinsonHyperlegibleMono.txt",
        licence_nom: OFL,
    },
    PoliceEmbarquee {
        famille: "IBM Plex Mono",
        fichiers: "IBMPlexMono",
        licence: "OFL-IBMPlexMono.txt",
        licence_nom: OFL,
    },
    PoliceEmbarquee {
        famille: "Nordwand Mono",
        fichiers: "NordwandMono",
        licence: "OFL-NordwandMono.txt",
        licence_nom: OFL,
    },
    PoliceEmbarquee {
        famille: "Ioskeley Mono",
        fichiers: "IoskeleyMono",
        licence: "OFL-IoskeleyMono.txt",
        licence_nom: OFL,
    },
];

/// Dossier des polices embarquées : `$PUPITRE_ASSETS/fonts`, sinon
/// `/usr/share/pupitre/fonts` (paquet installé), sinon `assets/fonts` des sources. Un binaire
/// de développement (build de débogage) prend ses sources avant le paquet installé : un
/// paquet plus ancien n'a pas forcément les mêmes polices (Luciole Mono, ajoutée le
/// 2026-12-12, manquait aux tests).
pub fn dossier_polices() -> Option<PathBuf> {
    let sources = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../assets/fonts");
    let candidats = [
        std::env::var_os("PUPITRE_ASSETS")
            .filter(|v| !v.is_empty())
            .map(|v| PathBuf::from(v).join("fonts")),
        cfg!(debug_assertions).then(|| sources.clone()),
        Some(PathBuf::from("/usr/share/pupitre/fonts")),
        Some(sources),
    ];
    candidats.into_iter().flatten().find(|d| d.is_dir())
}

/// Ajoute les polices de `dossier` à fontconfig. À appeler avant que GTK ne charge une
/// police. Renvoie `false` (sans planter) si le dossier est absent ou illisible.
pub fn enregistrer_polices_embarquees(dossier: &Path) -> bool {
    if !dossier.is_dir() {
        return false;
    }
    let Ok(chemin) = CString::new(dossier.as_os_str().as_bytes()) else {
        return false;
    };
    // SAFETY : `chemin` est une chaîne C valide qui vit pendant l'appel ; fontconfig la
    // copie. Un pointeur de configuration nul désigne la configuration courante.
    unsafe { FcConfigAppFontAddDir(std::ptr::null_mut(), chemin.as_ptr().cast()) != 0 }
}

/// Relit fontconfig si une police ou sa configuration a changé depuis le dernier chargement
/// (une police installée depuis le démarrage devient visible), rajoute les polices
/// embarquées, puis prévient Pango. Rend `true` si fontconfig a été relu. Sans changement,
/// rien n'est relu : une police réglée mais absente du système ne fait pas relire toute la
/// configuration à chaque rechargement de `pupitre.toml`.
pub fn relire_polices() -> bool {
    // L'empreinte est comparée à celle du dernier chargement (nanosecondes : `FcConfigUptoDate`
    // ne compare qu'à la seconde, et une police posée dans la seconde d'une vérification ne
    // serait jamais vue). Premier appel : fontconfig est relu, faute de référence.
    let avant = empreinte_fontconfig();
    if EMPREINTE.with(Cell::get) == Some(avant) {
        return false;
    }
    // SAFETY : sans argument ; fontconfig protège sa configuration courante par un verrou.
    unsafe {
        FcInitReinitialize();
    }
    if let Some(d) = dossier_polices() {
        enregistrer_polices_embarquees(&d);
    }
    // SAFETY : le pointeur est la table de polices par défaut de pangocairo, valide pour la
    // durée du processus ; c'est une table fontconfig, que `config_changed` attend.
    unsafe {
        let carte = pango_cairo_font_map_get_default();
        if !carte.is_null() {
            pango_fc_font_map_config_changed(carte);
        }
    }
    // Après relecture : la liste des dossiers a pu changer (nouveau sous-dossier).
    EMPREINTE.with(|e| e.set(Some(empreinte_fontconfig())));
    true
}

thread_local! {
    /// Empreinte de fontconfig au dernier chargement par `relire_polices`.
    static EMPREINTE: Cell<Option<u64>> = const { Cell::new(None) };
}

/// Chemins d'une liste de fontconfig (`FcStrList`), libérée ensuite.
///
/// # Safety
/// `liste` est nul ou une `FcStrList` rendue par fontconfig, pas encore libérée.
unsafe fn chemins_de(liste: *mut c_void) -> Vec<PathBuf> {
    let mut v = Vec::new();
    if liste.is_null() {
        return v;
    }
    loop {
        // SAFETY : `liste` est valide (contrat de la fonction) et pas encore libérée.
        let c = unsafe { FcStrListNext(liste) };
        if c.is_null() {
            break;
        }
        // SAFETY : chaîne C terminée par un nul, possédée par la liste, encore vivante.
        let octets = unsafe { std::ffi::CStr::from_ptr(c.cast()) }.to_bytes();
        v.push(PathBuf::from(std::ffi::OsStr::from_bytes(octets)));
    }
    // SAFETY : libérée une seule fois, plus utilisée ensuite.
    unsafe { FcStrListDone(liste) };
    v
}

/// Emplacements de la configuration personnelle de fontconfig : `$XDG_CONFIG_HOME/fontconfig`
/// (ou `~/.config/fontconfig`), son `fonts.conf` et son `conf.d`, et les anciens
/// `~/.fonts.conf` et `~/.fonts.conf.d`.
fn emplacements_config_personnelle() -> Vec<PathBuf> {
    let maison = std::env::var_os("HOME")
        .filter(|v| !v.is_empty())
        .map(PathBuf::from);
    let config = std::env::var_os("XDG_CONFIG_HOME")
        .filter(|v| !v.is_empty())
        .map(PathBuf::from)
        .or_else(|| maison.as_ref().map(|m| m.join(".config")));
    let mut v = Vec::new();
    if let Some(c) = config {
        let d = c.join("fontconfig");
        v.push(d.join("fonts.conf"));
        v.push(d.join("conf.d"));
        v.push(d);
    }
    if let Some(m) = maison {
        v.push(m.join(".fonts.conf"));
        v.push(m.join(".fonts.conf.d"));
    }
    v
}

/// Empreinte des dossiers de polices et des fichiers de configuration de fontconfig : chemin
/// et date de modification à la nanoseconde (absent compris). Poser une police dans un
/// dossier, créer un sous-dossier ou changer la configuration la change.
fn empreinte_fontconfig() -> u64 {
    use std::hash::{Hash, Hasher};
    use std::os::unix::fs::MetadataExt;
    // SAFETY : pointeur nul = configuration courante ; chaque liste est lue puis libérée
    // une seule fois par `chemins_de`.
    let mut chemins = unsafe {
        let mut c = chemins_de(FcConfigGetFontDirs(std::ptr::null_mut()));
        c.extend(chemins_de(FcConfigGetConfigDirs(std::ptr::null_mut())));
        c.extend(chemins_de(FcConfigGetConfigFiles(std::ptr::null_mut())));
        c
    };
    // Configuration personnelle absente au démarrage : fontconfig ne la liste pas, mais la
    // créer doit faire relire (emplacements lus par fontconfig, existants ou non).
    chemins.extend(emplacements_config_personnelle());
    chemins.sort();
    chemins.dedup();
    let mut h = std::collections::hash_map::DefaultHasher::new();
    for c in &chemins {
        c.hash(&mut h);
        std::fs::metadata(c)
            .ok()
            .map(|m| (m.mtime(), m.mtime_nsec(), m.ino()))
            .hash(&mut h);
    }
    h.finish()
}

/// Familles à chasse fixe vues par Pango (polices du système et embarquées), triées sans tenir
/// compte de la casse, sans doublon. Les familles embarquées y figurent toujours.
pub fn polices_chasse_fixe() -> Vec<String> {
    let mut noms: Vec<String> = POLICES_EMBARQUEES
        .iter()
        .map(|p| p.famille.to_string())
        .collect();
    // SAFETY : voir `relire_polices` ; `from_glib_none` prend sa propre référence.
    let carte: Option<pango::FontMap> = unsafe {
        let p = pango_cairo_font_map_get_default();
        (!p.is_null()).then(|| from_glib_none(p.cast::<pango::ffi::PangoFontMap>()))
    };
    if let Some(carte) = carte {
        noms.extend(
            carte
                .list_families()
                .iter()
                .filter(|f| f.is_monospace())
                .map(|f| f.name().to_string()),
        );
    }
    noms.sort_by_key(|n| n.to_lowercase());
    noms.dedup_by(|a, b| a.eq_ignore_ascii_case(b));
    noms
}

/// `pupitre polices` : une famille à chasse fixe par ligne, les polices fournies avec Pupitre
/// marquées. Code 0.
pub fn executer_polices(sortie: &mut impl Write) -> i32 {
    let mut lignes: Vec<String> = polices_chasse_fixe()
        .into_iter()
        .map(|f| {
            if POLICES_EMBARQUEES
                .iter()
                .any(|p| p.famille.eq_ignore_ascii_case(&f))
            {
                ta("polices-fournie", &[("famille", ArgI18n::from(f.as_str()))])
            } else {
                f
            }
        })
        .collect();
    lignes.sort_by_key(|l| l.to_lowercase());
    for l in lignes {
        let _ = writeln!(sortie, "{l}");
    }
    0
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn dossier_absent_refuse_sans_planter() {
        assert!(!enregistrer_polices_embarquees(Path::new(
            "/nulle/part/pupitre"
        )));
    }

    #[test]
    fn polices_embarquees_toutes_presentes() {
        // Les sources, pas un éventuel paquet déjà installé sur la machine.
        let d = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets/fonts");
        assert!(enregistrer_polices_embarquees(&d));
        let familles: Vec<_> = POLICES_EMBARQUEES.iter().map(|p| p.famille).collect();
        assert_eq!(
            familles,
            [
                "Luciole Mono",
                "B612 Mono",
                "Atkinson Hyperlegible Mono",
                "IBM Plex Mono",
                "Nordwand Mono",
                "Ioskeley Mono"
            ]
        );
        for p in POLICES_EMBARQUEES {
            for style in ["Regular", "Bold", "Italic", "BoldItalic"] {
                let f = d.join(format!("{}-{style}.ttf", p.fichiers));
                assert!(f.is_file(), "{} manquant", f.display());
            }
            let l = d.join(p.licence);
            let texte = std::fs::read_to_string(&l).unwrap();
            let attendu = match p.licence_nom {
                "apropos-licence-ofl" => "SIL OPEN FONT LICENSE Version 1.1",
                "apropos-licence-luciole" => {
                    "Creative Commons Attribution 4.0 International Public License"
                }
                autre => panic!("licence inconnue : {autre}"),
            };
            assert!(
                texte.contains(attendu),
                "{} n'est pas la licence attendue ({attendu})",
                l.display()
            );
        }
    }

    /// Le paquet `.deb` déclare chaque police et sa licence dans `copyright`.
    #[test]
    fn paquet_deb_declare_chaque_licence() {
        let script = std::fs::read_to_string(
            Path::new(env!("CARGO_MANIFEST_DIR")).join("../../scripts/construire-deb.sh"),
        )
        .unwrap();
        for p in POLICES_EMBARQUEES {
            assert!(
                script.contains(&format!("usr/share/pupitre/fonts/{}-*", p.fichiers)),
                "{} absente de la section copyright",
                p.fichiers
            );
            assert!(
                script.contains(&format!("/usr/share/pupitre/fonts/{}", p.licence)),
                "{} absente de la section copyright",
                p.licence
            );
        }
    }

    #[test]
    fn dossier_des_sources_trouve() {
        let d = dossier_polices().unwrap();
        // Build de débogage : les sources, même si un paquet (peut-être plus ancien) est
        // installé.
        assert_eq!(
            d.canonicalize().unwrap(),
            Path::new(env!("CARGO_MANIFEST_DIR"))
                .join("../../assets/fonts")
                .canonicalize()
                .unwrap()
        );
        assert!(d.join("LucioleMono-Regular.ttf").is_file());
        assert!(enregistrer_polices_embarquees(&d));
    }
}
