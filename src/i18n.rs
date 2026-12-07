use crate::detector::DetectionReason;
use crate::power::{
    Guid, GUID_BALANCED, GUID_HIGH_PERFORMANCE, GUID_POWER_SAVER, GUID_ULTIMATE_PERFORMANCE,
};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Language {
    Ukrainian,
    English,
    German,
    Spanish,
    French,
    Polish,
}

impl Language {
    pub fn from_code(code: &str) -> Self {
        match code.to_lowercase().as_str() {
            "en" | "eng" => Language::English,
            "de" | "ger" => Language::German,
            "es" | "spa" => Language::Spanish,
            "fr" | "fra" => Language::French,
            "pl" | "pol" => Language::Polish,
            _ => Language::Ukrainian,
        }
    }

    pub fn code(&self) -> &'static str {
        match self {
            Language::Ukrainian => "uk",
            Language::English => "en",
            Language::German => "de",
            Language::Spanish => "es",
            Language::French => "fr",
            Language::Polish => "pl",
        }
    }

    pub fn display_name(&self) -> &'static str {
        match self {
            Language::Ukrainian => "Українська",
            Language::English => "English",
            Language::German => "Deutsch",
            Language::Spanish => "Español",
            Language::French => "Français",
            Language::Polish => "Polski",
        }
    }

    pub const ALL: [Language; 6] = [
        Language::Ukrainian,
        Language::English,
        Language::German,
        Language::Spanish,
        Language::French,
        Language::Polish,
    ];
}

#[link(name = "kernel32")]
extern "system" {
    fn GetUserDefaultUILanguage() -> u16;
}

pub fn detect_system_language() -> Language {
    let lang_id = unsafe { GetUserDefaultUILanguage() };
    let primary = lang_id & 0x03FF;
    match primary {
        0x22 => Language::Ukrainian,
        0x15 => Language::Polish,
        0x07 => Language::German,
        0x0A => Language::Spanish,
        0x0C => Language::French,
        _ => Language::English,
    }
}

pub struct I18n;

impl I18n {
    pub fn banner_standby(lang: Language) -> &'static str {
        match lang {
            Language::Ukrainian => "РЕЖИМ ОЧІКУВАННЯ",
            Language::English => "STANDBY MODE",
            Language::German => "STANDBY-MODUS",
            Language::Spanish => "MODO DE ESPERA",
            Language::French => "MODE VEILLE",
            Language::Polish => "TRYB CZUWANIA",
        }
    }

    pub fn banner_game_active(lang: Language) -> &'static str {
        match lang {
            Language::Ukrainian => "РЕЖИМ ГРИ АКТИВНИЙ",
            Language::English => "GAME MODE ACTIVE",
            Language::German => "SPIELMODUS AKTIV",
            Language::Spanish => "MODO JUEGO ACTIVO",
            Language::French => "MODE JEU ACTIF",
            Language::Polish => "TRYB GRY AKTYWNY",
        }
    }

    pub fn banner_forced(lang: Language) -> &'static str {
        match lang {
            Language::Ukrainian => "ПРИМУСОВИЙ РЕЖИМ",
            Language::English => "FORCED MODE",
            Language::German => "MANUELLER MODUS",
            Language::Spanish => "MODO FORZADO",
            Language::French => "MODE FORCÉ",
            Language::Polish => "TRYB WYMUSZONY",
        }
    }

    pub fn banner_waiting(lang: Language) -> &'static str {
        match lang {
            Language::Ukrainian => "Очікування запуску ігор...",
            Language::English => "Waiting for games to launch...",
            Language::German => "Warten auf Spielstart...",
            Language::Spanish => "Esperando el inicio de juegos...",
            Language::French => "En attente du lancement des jeux...",
            Language::Polish => "Oczekiwanie na uruchomienie gier...",
        }
    }

    pub fn banner_active_game(lang: Language, process: &str, reason: &str) -> String {
        match lang {
            Language::Ukrainian => format!("Активна гра: {} ({})", process, reason),
            Language::English => format!("Active game: {} ({})", process, reason),
            Language::German => format!("Aktives Spiel: {} ({})", process, reason),
            Language::Spanish => format!("Juego activo: {} ({})", process, reason),
            Language::French => format!("Jeu actif : {} ({})", process, reason),
            Language::Polish => format!("Aktywna gra: {} ({})", process, reason),
        }
    }

    pub fn banner_auto_disabled(lang: Language, plan: &str) -> String {
        match lang {
            Language::Ukrainian => format!("Автоперемикання вимкнено (План: {})", plan),
            Language::English => format!("Auto-switching disabled (Plan: {})", plan),
            Language::German => format!("Auto-Umschaltung deaktiviert (Plan: {})", plan),
            Language::Spanish => format!("Cambio automático desactivado (Plan: {})", plan),
            Language::French => format!("Basculement auto désactivé (Plan : {})", plan),
            Language::Polish => format!("Automatyczne przełączanie wyłączone (Plan: {})", plan),
        }
    }

    pub fn banner_current_plan(lang: Language, plan: &str) -> String {
        match lang {
            Language::Ukrainian => format!("Поточний план живлення: {}", plan),
            Language::English => format!("Current power plan: {}", plan),
            Language::German => format!("Aktueller Energiesparplan: {}", plan),
            Language::Spanish => format!("Plan de energía actual: {}", plan),
            Language::French => format!("Mode d'alimentation actuel : {}", plan),
            Language::Polish => format!("Bieżący plan zasilania: {}", plan),
        }
    }

    pub fn chk_auto_switch(lang: Language) -> &'static str {
        match lang {
            Language::Ukrainian => "Автоматичне перемикання при запуску ігор",
            Language::English => "Auto-switch power plan when games launch",
            Language::German => "Automatischer Wechsel bei Spielstart",
            Language::Spanish => "Cambio automático al iniciar juegos",
            Language::French => "Changer automatiquement au lancement",
            Language::Polish => "Automatyczne przełączanie przy grach",
        }
    }

    pub fn btn_refresh(lang: Language) -> &'static str {
        match lang {
            Language::Ukrainian => "Оновити",
            Language::English => "Refresh",
            Language::German => "Aktualisieren",
            Language::Spanish => "Actualizar",
            Language::French => "Actualiser",
            Language::Polish => "Odśwież",
        }
    }

    pub fn lbl_base_plan(lang: Language) -> &'static str {
        match lang {
            Language::Ukrainian => "Звичайний план (коли гра не запущена):",
            Language::English => "Default plan (when not in game):",
            Language::German => "Standardplan (außerhalb von Spielen):",
            Language::Spanish => "Plan normal (sin juegos en ejecución):",
            Language::French => "Plan normal (hors jeu) :",
            Language::Polish => "Zwykły plan (gdy gra nie działa):",
        }
    }

    pub fn lbl_game_plan(lang: Language) -> &'static str {
        match lang {
            Language::Ukrainian => "Ігровий план (під час ігор):",
            Language::English => "Gaming plan (during games):",
            Language::German => "Gaming-Plan (während des Spielens):",
            Language::Spanish => "Plan de juego (durante las partidas):",
            Language::French => "Plan de jeu (pendant les jeux) :",
            Language::Polish => "Plan gry (podczas gier):",
        }
    }

    pub fn btn_unlock_ultimate(lang: Language) -> &'static str {
        match lang {
            Language::Ukrainian => "Розблокувати схему Ultimate Performance",
            Language::English => "Unlock Ultimate Performance scheme",
            Language::German => "Ultimate Performance-Schema freischalten",
            Language::Spanish => "Desbloquear esquema Ultimate Performance",
            Language::French => "Débloquer le schéma Ultimate Performance",
            Language::Polish => "Odblokuj schemat Ultimate Performance",
        }
    }

    pub fn lbl_settings(lang: Language) -> &'static str {
        match lang {
            Language::Ukrainian => "Параметри виявлення та поведінки:",
            Language::English => "Detection and behavior settings:",
            Language::German => "Erkennungs- und Verhaltenseinstellungen:",
            Language::Spanish => "Configuración de detección y comportamiento:",
            Language::French => "Paramètres de détection et comportement :",
            Language::Polish => "Ustawienia wykrywania i zachowania:",
        }
    }

    pub fn chk_detect_steam(lang: Language) -> &'static str {
        match lang {
            Language::Ukrainian => "Виявляти ігри Steam",
            Language::English => "Detect Steam games",
            Language::German => "Steam-Spiele erkennen",
            Language::Spanish => "Detectar juegos de Steam",
            Language::French => "Détecter les jeux Steam",
            Language::Polish => "Wykrywaj gry Steam",
        }
    }

    pub fn chk_detect_game_bar(lang: Language) -> &'static str {
        match lang {
            Language::Ukrainian => "Виявляти ігри Windows / Game Bar",
            Language::English => "Detect Windows / Game Bar games",
            Language::German => "Windows / Game Bar Spiele erkennen",
            Language::Spanish => "Detectar juegos de Windows / Game Bar",
            Language::French => "Détecter les jeux Windows / Game Bar",
            Language::Polish => "Wykrywaj gry Windows / Game Bar",
        }
    }

    pub fn chk_detect_fullscreen(lang: Language) -> &'static str {
        match lang {
            Language::Ukrainian => "Виявляти повноекранні 3D/DirectX",
            Language::English => "Detect Fullscreen 3D/DirectX",
            Language::German => "Vollbild-3D/DirectX erkennen",
            Language::Spanish => "Detectar pantalla completa 3D/DirectX",
            Language::French => "Détecter 3D/DirectX plein écran",
            Language::Polish => "Wykrywaj pełnoekranowe 3D/DirectX",
        }
    }

    pub fn chk_boost_fg(lang: Language) -> &'static str {
        match lang {
            Language::Ukrainian => "Тільки для гри на передньому плані",
            Language::English => "Foreground game only",
            Language::German => "Nur für Spiel im Vordergrund",
            Language::Spanish => "Solo para juego en primer plano",
            Language::French => "Jeu au premier plan uniquement",
            Language::Polish => "Tylko dla gry na pierwszym planie",
        }
    }

    pub fn chk_close_tray(lang: Language) -> &'static str {
        match lang {
            Language::Ukrainian => "Згортати в трей при закритті [X]",
            Language::English => "Minimize to tray on close [X]",
            Language::German => "Beim Schließen ins Tray minimieren [X]",
            Language::Spanish => "Minimizar a la bandeja al cerrar [X]",
            Language::French => "Réduire dans la zone de notif. [X]",
            Language::Polish => "Minimalizuj do zasobnika przy [X]",
        }
    }

    pub fn chk_autostart(lang: Language) -> &'static str {
        match lang {
            Language::Ukrainian => "Додати в автозавантаження",
            Language::English => "Start with Windows",
            Language::German => "Mit Windows starten",
            Language::Spanish => "Iniciar con Windows",
            Language::French => "Démarrer avec Windows",
            Language::Polish => "Uruchamiaj z systemem Windows",
        }
    }

    pub fn lbl_games(lang: Language) -> &'static str {
        match lang {
            Language::Ukrainian => "Ручний список ігор:",
            Language::English => "Custom games list:",
            Language::German => "Benutzerdefinierte Spieleliste:",
            Language::Spanish => "Lista manual de juegos:",
            Language::French => "Liste manuelle des jeux :",
            Language::Polish => "Ręczna lista gier:",
        }
    }

    pub fn btn_add(lang: Language) -> &'static str {
        match lang {
            Language::Ukrainian => "Додати",
            Language::English => "Add",
            Language::German => "Hinzufügen",
            Language::Spanish => "Añadir",
            Language::French => "Ajouter",
            Language::Polish => "Dodaj",
        }
    }

    pub fn btn_browse(lang: Language) -> &'static str {
        match lang {
            Language::Ukrainian => "Огляд...",
            Language::English => "Browse...",
            Language::German => "Durchsuchen...",
            Language::Spanish => "Examinar...",
            Language::French => "Parcourir...",
            Language::Polish => "Przeglądaj...",
        }
    }

    pub fn btn_del_game(lang: Language) -> &'static str {
        match lang {
            Language::Ukrainian => "Видалити обрану гру",
            Language::English => "Remove selected game",
            Language::German => "Ausgewähltes Spiel entfernen",
            Language::Spanish => "Eliminar juego seleccionado",
            Language::French => "Supprimer le jeu sélectionné",
            Language::Polish => "Usuń wybraną grę",
        }
    }

    pub fn lbl_exclusions(lang: Language) -> &'static str {
        match lang {
            Language::Ukrainian => "Список виключень (ігнорувати):",
            Language::English => "Exclusions list (ignored):",
            Language::German => "Ausschlussliste (ignoriert):",
            Language::Spanish => "Lista de exclusiones (ignorar):",
            Language::French => "Liste d'exclusions (ignorés) :",
            Language::Polish => "Lista wykluczeń (ignorowane):",
        }
    }

    pub fn btn_del_exclusion(lang: Language) -> &'static str {
        match lang {
            Language::Ukrainian => "Видалити обране виключення",
            Language::English => "Remove selected exclusion",
            Language::German => "Ausgewählten Ausschluss entfernen",
            Language::Spanish => "Eliminar exclusión seleccionada",
            Language::French => "Supprimer l'exclusion sélectionnée",
            Language::Polish => "Usuń wybrane wykluczenie",
        }
    }

    pub fn lbl_logs(lang: Language) -> &'static str {
        match lang {
            Language::Ukrainian => "Журнал подій:",
            Language::English => "Activity log:",
            Language::German => "Ereignisprotokoll:",
            Language::Spanish => "Registro de eventos:",
            Language::French => "Journal d'activité :",
            Language::Polish => "Dziennik zdarzeń:",
        }
    }

    // Context Menu
    pub fn tray_open(lang: Language) -> &'static str {
        match lang {
            Language::Ukrainian => "Відкрити вікно",
            Language::English => "Open Window",
            Language::German => "Fenster öffnen",
            Language::Spanish => "Abrir ventana",
            Language::French => "Ouvrir la fenêtre",
            Language::Polish => "Otwórz okno",
        }
    }

    pub fn tray_auto(lang: Language) -> &'static str {
        match lang {
            Language::Ukrainian => "Автоперемикання",
            Language::English => "Auto-switching",
            Language::German => "Automatisch",
            Language::Spanish => "Automático",
            Language::French => "Automatique",
            Language::Polish => "Automatycznie",
        }
    }

    pub fn tray_force_saver(lang: Language) -> &'static str {
        match lang {
            Language::Ukrainian => "Примусово: Економія енергії",
            Language::English => "Force: Power Saver",
            Language::German => "Erzwingen: Energiesparmodus",
            Language::Spanish => "Forzar: Ahorro de energía",
            Language::French => "Forcer : Économie d'énergie",
            Language::Polish => "Wymuś: Oszczędzanie energii",
        }
    }

    pub fn tray_force_balanced(lang: Language) -> &'static str {
        match lang {
            Language::Ukrainian => "Примусово: Збалансований",
            Language::English => "Force: Balanced",
            Language::German => "Erzwingen: Ausbalanciert",
            Language::Spanish => "Forzar: Equilibrado",
            Language::French => "Forcer : Équilibré",
            Language::Polish => "Wymuś: Zrównoważony",
        }
    }

    pub fn tray_force_perf(lang: Language) -> &'static str {
        match lang {
            Language::Ukrainian => "Примусово: Максимальна продуктивність",
            Language::English => "Force: High Performance",
            Language::German => "Erzwingen: Höchstleistung",
            Language::Spanish => "Forzar: Alto rendimiento",
            Language::French => "Forcer : Performances élevées",
            Language::Polish => "Wymuś: Wysoka wydajność",
        }
    }

    pub fn tray_exit(lang: Language) -> &'static str {
        match lang {
            Language::Ukrainian => "Вихід",
            Language::English => "Exit",
            Language::German => "Beenden",
            Language::Spanish => "Salir",
            Language::French => "Quitter",
            Language::Polish => "Zakończ",
        }
    }

    // Tooltips
    pub fn tray_tip_standby(lang: Language, plan: &str) -> String {
        match lang {
            Language::Ukrainian => format!("Game Power Booster\nРежим: Очікування\nПлан: {}", plan),
            Language::English => format!("Game Power Booster\nMode: Standby\nPlan: {}", plan),
            Language::German => format!("Game Power Booster\nModus: Standby\nPlan: {}", plan),
            Language::Spanish => format!("Game Power Booster\nModo: Espera\nPlan: {}", plan),
            Language::French => format!("Game Power Booster\nMode : Veille\nPlan : {}", plan),
            Language::Polish => format!("Game Power Booster\nTryb: Czuwanie\nPlan: {}", plan),
        }
    }

    pub fn tray_tip_game(lang: Language, process: &str, plan: &str) -> String {
        match lang {
            Language::Ukrainian => format!("Game Power Booster\nРежим: Гра активна ({})\nПлан: {}", process, plan),
            Language::English => format!("Game Power Booster\nMode: Game Active ({})\nPlan: {}", process, plan),
            Language::German => format!("Game Power Booster\nModus: Spiel aktiv ({})\nPlan: {}", process, plan),
            Language::Spanish => format!("Game Power Booster\nModo: Juego activo ({})\nPlan: {}", process, plan),
            Language::French => format!("Game Power Booster\nMode : Jeu actif ({})\nPlan : {}", process, plan),
            Language::Polish => format!("Game Power Booster\nTryb: Gra aktywna ({})\nPlan: {}", process, plan),
        }
    }

    pub fn tray_tip_forced(lang: Language, plan: &str) -> String {
        match lang {
            Language::Ukrainian => format!("Game Power Booster\nРежим: Примусовий\nПлан: {}", plan),
            Language::English => format!("Game Power Booster\nMode: Forced\nPlan: {}", plan),
            Language::German => format!("Game Power Booster\nModus: Manuell\nPlan: {}", plan),
            Language::Spanish => format!("Game Power Booster\nModo: Forzado\nPlan: {}", plan),
            Language::French => format!("Game Power Booster\nMode : Forcé\nPlan : {}", plan),
            Language::Polish => format!("Game Power Booster\nTryb: Wymuszony\nPlan: {}", plan),
        }
    }

    // Log messages
    pub fn log_started(lang: Language) -> &'static str {
        match lang {
            Language::Ukrainian => "Утиліту успішно запущено.",
            Language::English => "Application started successfully.",
            Language::German => "Anwendung erfolgreich gestartet.",
            Language::Spanish => "Aplicación iniciada con éxito.",
            Language::French => "Application démarrée avec succès.",
            Language::Polish => "Aplikacja została pomyślnie uruchomiona.",
        }
    }

    pub fn log_plans_found(lang: Language, count: usize) -> String {
        match lang {
            Language::Ukrainian => format!("Знайдено планів живлення в системі: {}", count),
            Language::English => format!("Found system power plans: {}", count),
            Language::German => format!("Gefundene Energiesparpläne im System: {}", count),
            Language::Spanish => format!("Planes de energía encontrados en el sistema: {}", count),
            Language::French => format!("Modes d'alimentation système trouvés : {}", count),
            Language::Polish => format!("Znaleziono planów zasilania w systemie: {}", count),
        }
    }

    pub fn log_game_plan_active(lang: Language, reason: &str) -> String {
        match lang {
            Language::Ukrainian => format!("Увімкнено ігровий план (причина: {})", reason),
            Language::English => format!("Gaming power plan activated (reason: {})", reason),
            Language::German => format!("Gaming-Plan aktiviert (Grund: {})", reason),
            Language::Spanish => format!("Plan de juego activado (motivo: {})", reason),
            Language::French => format!("Plan de jeu activé (raison : {})", reason),
            Language::Polish => format!("Włączono plan gry (powód: {})", reason),
        }
    }

    pub fn log_base_plan_active(lang: Language) -> &'static str {
        match lang {
            Language::Ukrainian => "Повернено базовий план живлення.",
            Language::English => "Default power plan restored.",
            Language::German => "Standard-Energiesparplan wiederhergestellt.",
            Language::Spanish => "Plan de energía predeterminado restablecido.",
            Language::French => "Mode d'alimentation par défaut rétabli.",
            Language::Polish => "Przywrócono domyślny plan zasilania.",
        }
    }

    pub fn log_cache_refreshed(lang: Language) -> &'static str {
        match lang {
            Language::Ukrainian => "Кеш детектора та списки ігор оновлено.",
            Language::English => "Detector cache and game lists refreshed.",
            Language::German => "Detektor-Cache und Spielelisten aktualisiert.",
            Language::Spanish => "Caché del detector y listas de juegos actualizados.",
            Language::French => "Cache du détecteur et listes de jeux actualisés.",
            Language::Polish => "Pamięć podręczna detektora i listy gier zaktualizowane.",
        }
    }

    pub fn log_ultimate_unlocked(lang: Language) -> &'static str {
        match lang {
            Language::Ukrainian => "Схему Ultimate Performance успішно розблоковано!",
            Language::English => "Ultimate Performance scheme unlocked successfully!",
            Language::German => "Ultimate Performance-Schema erfolgreich freigeschaltet!",
            Language::Spanish => "¡Esquema Ultimate Performance desbloqueado con éxito!",
            Language::French => "Schéma Ultimate Performance débloqué avec succès !",
            Language::Polish => "Schemat Ultimate Performance został pomyślnie odblokowany!",
        }
    }

    pub fn log_autostart_added(lang: Language) -> &'static str {
        match lang {
            Language::Ukrainian => "Додано в автозавантаження Windows.",
            Language::English => "Added to Windows startup.",
            Language::German => "Zu Windows-Autostart hinzugefügt.",
            Language::Spanish => "Añadido al inicio de Windows.",
            Language::French => "Ajouté au démarrage de Windows.",
            Language::Polish => "Dodano do autostartu systemu Windows.",
        }
    }

    pub fn log_autostart_removed(lang: Language) -> &'static str {
        match lang {
            Language::Ukrainian => "Видалено з автозавантаження Windows.",
            Language::English => "Removed from Windows startup.",
            Language::German => "Aus Windows-Autostart entfernt.",
            Language::Spanish => "Eliminado del inicio de Windows.",
            Language::French => "Supprimé du démarrage de Windows.",
            Language::Polish => "Usunięto z autostartu systemu Windows.",
        }
    }

    pub fn log_autostart_error(lang: Language) -> &'static str {
        match lang {
            Language::Ukrainian => "Помилка налаштування автозавантаження в реєстрі.",
            Language::English => "Failed to configure Windows startup in registry.",
            Language::German => "Fehler beim Konfigurieren des Windows-Autostarts in der Registry.",
            Language::Spanish => "Error al configurar el inicio de Windows en el registro.",
            Language::French => "Échec de la configuration du démarrage dans le registre Windows.",
            Language::Polish => "Błąd konfiguracji autostartu w rejestrze systemu Windows.",
        }
    }

    pub fn log_game_added(lang: Language, name: &str) -> String {
        match lang {
            Language::Ukrainian => format!("Додано гру до списку: {}", name),
            Language::English => format!("Added game to list: {}", name),
            Language::German => format!("Spiel zur Liste hinzugefügt: {}", name),
            Language::Spanish => format!("Juego añadido a la lista: {}", name),
            Language::French => format!("Jeu ajouté à la liste : {}", name),
            Language::Polish => format!("Dodano grę do listy: {}", name),
        }
    }

    pub fn log_game_browse_added(lang: Language, name: &str) -> String {
        match lang {
            Language::Ukrainian => format!("Додано гру через огляд: {}", name),
            Language::English => format!("Added game via browse: {}", name),
            Language::German => format!("Spiel über Durchsuchen hinzugefügt: {}", name),
            Language::Spanish => format!("Juego añadido mediante exploración: {}", name),
            Language::French => format!("Jeu ajouté via la navigation : {}", name),
            Language::Polish => format!("Dodano grę przez przeglądanie: {}", name),
        }
    }

    pub fn log_ex_added(lang: Language, name: &str) -> String {
        match lang {
            Language::Ukrainian => format!("Додано виключення: {}", name),
            Language::English => format!("Added exclusion: {}", name),
            Language::German => format!("Ausschluss hinzugefügt: {}", name),
            Language::Spanish => format!("Exclusión añadida: {}", name),
            Language::French => format!("Exclusion ajoutée : {}", name),
            Language::Polish => format!("Dodano wykluczenie: {}", name),
        }
    }

    pub fn log_ex_browse_added(lang: Language, name: &str) -> String {
        match lang {
            Language::Ukrainian => format!("Додано виключення через огляд: {}", name),
            Language::English => format!("Added exclusion via browse: {}", name),
            Language::German => format!("Ausschluss über Durchsuchen hinzugefügt: {}", name),
            Language::Spanish => format!("Exclusión añadida mediante exploración: {}", name),
            Language::French => format!("Exclusion ajoutée via la navigation : {}", name),
            Language::Polish => format!("Dodano wykluczenie przez przeglądanie: {}", name),
        }
    }

    pub fn log_lang_changed(lang: Language) -> String {
        match lang {
            Language::Ukrainian => format!("Мову інтерфейсу змінено на: {}", lang.display_name()),
            Language::English => format!("Interface language changed to: {}", lang.display_name()),
            Language::German => format!("Oberflächensprache geändert zu: {}", lang.display_name()),
            Language::Spanish => format!("Idioma de la interfaz cambiado a: {}", lang.display_name()),
            Language::French => format!("Langue de l'interface modifiée en : {}", lang.display_name()),
            Language::Polish => format!("Zmieniono język interfejsu na: {}", lang.display_name()),
        }
    }

    pub fn dlg_browse_title(lang: Language) -> &'static str {
        match lang {
            Language::Ukrainian => "Виберіть виконуваний файл гри",
            Language::English => "Select game executable file",
            Language::German => "Spiel-Ausführbare Datei auswählen",
            Language::Spanish => "Seleccionar archivo ejecutable de juego",
            Language::French => "Sélectionner le fichier exécutable du jeu",
            Language::Polish => "Wybierz plik wykonywalny gry",
        }
    }

    pub fn unknown(lang: Language) -> &'static str {
        match lang {
            Language::Ukrainian => "Невідомо",
            Language::English => "Unknown",
            Language::German => "Unbekannt",
            Language::Spanish => "Desconocido",
            Language::French => "Inconnu",
            Language::Polish => "Nieznany",
        }
    }

    pub fn scheme_name(lang: Language, guid: &Guid) -> &'static str {
        if *guid == GUID_BALANCED {
            match lang {
                Language::Ukrainian => "Збалансований (Balanced)",
                Language::English => "Balanced",
                Language::German => "Ausbalanciert (Balanced)",
                Language::Spanish => "Equilibrado (Balanced)",
                Language::French => "Équilibré (Balanced)",
                Language::Polish => "Zrównoważony (Balanced)",
            }
        } else if *guid == GUID_HIGH_PERFORMANCE {
            match lang {
                Language::Ukrainian => "Висока продуктивність (High Performance)",
                Language::English => "High Performance",
                Language::German => "Höchstleistung (High Performance)",
                Language::Spanish => "Alto rendimiento (High Performance)",
                Language::French => "Performances élevées (High Performance)",
                Language::Polish => "Wysoka wydajność (High Performance)",
            }
        } else if *guid == GUID_ULTIMATE_PERFORMANCE {
            match lang {
                Language::Ukrainian => "Максимальна (Ultimate Performance)",
                Language::English => "Ultimate Performance",
                Language::German => "Ultimative Leistung (Ultimate Performance)",
                Language::Spanish => "Máximo rendimiento (Ultimate Performance)",
                Language::French => "Performances optimales (Ultimate Performance)",
                Language::Polish => "Najwyższa wydajność (Ultimate Performance)",
            }
        } else if *guid == GUID_POWER_SAVER {
            match lang {
                Language::Ukrainian => "Економія енергії (Power Saver)",
                Language::English => "Power Saver",
                Language::German => "Energiesparmodus (Power Saver)",
                Language::Spanish => "Ahorro de energía (Power Saver)",
                Language::French => "Économie d'énergie (Power Saver)",
                Language::Polish => "Oszczędzanie energii (Power Saver)",
            }
        } else {
            match lang {
                Language::Ukrainian => "Користувацький профіль",
                Language::English => "Custom Power Plan",
                Language::German => "Benutzerdefinierter Plan",
                Language::Spanish => "Plan personalizado",
                Language::French => "Mode personnalisé",
                Language::Polish => "Plan niestandardowy",
            }
        }
    }

    pub fn detection_reason(lang: Language, reason: &DetectionReason) -> String {
        match reason {
            DetectionReason::Standby => Self::banner_waiting(lang).to_string(),
            DetectionReason::CustomWindow(name) => match lang {
                Language::Ukrainian => format!("Активне вікно: {}", name),
                Language::English => format!("Active window: {}", name),
                Language::German => format!("Aktives Fenster: {}", name),
                Language::Spanish => format!("Ventana activa: {}", name),
                Language::French => format!("Fenêtre active : {}", name),
                Language::Polish => format!("Aktywne okno: {}", name),
            },
            DetectionReason::SteamGame(name) => match lang {
                Language::Ukrainian => format!("Steam гра: {}", name),
                Language::English => format!("Steam game: {}", name),
                Language::German => format!("Steam-Spiel: {}", name),
                Language::Spanish => format!("Juego de Steam: {}", name),
                Language::French => format!("Jeu Steam : {}", name),
                Language::Polish => format!("Gra Steam: {}", name),
            },
            DetectionReason::WindowsGame(name) => match lang {
                Language::Ukrainian => format!("Windows гра: {}", name),
                Language::English => format!("Windows game: {}", name),
                Language::German => format!("Windows-Spiel: {}", name),
                Language::Spanish => format!("Juego de Windows: {}", name),
                Language::French => format!("Jeu Windows : {}", name),
                Language::Polish => format!("Gra Windows: {}", name),
            },
            DetectionReason::DirectXFullscreen => "DirectX 3D Fullscreen".to_string(),
            DetectionReason::BackgroundActive => match lang {
                Language::Ukrainian => "Фоновий ігровий процес".to_string(),
                Language::English => "Background game process".to_string(),
                Language::German => "Spielprozess im Hintergrund".to_string(),
                Language::Spanish => "Proceso de juego en segundo plano".to_string(),
                Language::French => "Processus de jeu en arrière-plan".to_string(),
                Language::Polish => "Proces gry w tle".to_string(),
            },
            DetectionReason::BackgroundProcess(name) => match lang {
                Language::Ukrainian => format!("Фоновий процес: {}", name),
                Language::English => format!("Background process: {}", name),
                Language::German => format!("Hintergrundprozess: {}", name),
                Language::Spanish => format!("Proceso en segundo plano: {}", name),
                Language::French => format!("Processus en arrière-plan : {}", name),
                Language::Polish => format!("Proces w tle: {}", name),
            },
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_language_roundtrip_and_translations() {
        for lang in Language::ALL {
            assert_eq!(Language::from_code(lang.code()), lang);
            assert!(!I18n::banner_standby(lang).is_empty());
            assert!(!I18n::scheme_name(lang, &GUID_BALANCED).is_empty());
            assert!(!I18n::detection_reason(lang, &DetectionReason::Standby).is_empty());
            assert!(
                !I18n::detection_reason(lang, &DetectionReason::SteamGame("cs2.exe".into()))
                    .is_empty()
            );
        }
    }
}
