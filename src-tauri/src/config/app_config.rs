// # 📄 Dosya Yolu: pixeltone/src-tauri/src/config/app_config.rs
// # 📌 Amac: Rust tarafinda magic string kullanilmasini azaltmak
// # 📌 Config - Rust
// # Version: 1.2.0
// # Aciklama: Tema, dil, splash, storage, capture, palette, settings, tray ve Stable Desktop sabitlerini merkezi tutar
//
// Bagimli Oldugu Katman: Config

pub const APP_FOLDER_NAME: &str = "pixeltone";
pub const MAIN_WINDOW_LABEL: &str = "main";
pub const SPLASH_WINDOW_LABEL: &str = "splashscreen";
pub const PROJECT_FOLDER_NAME: &str = "projects";
pub const PALETTE_FOLDER_NAME: &str = "palettes";
pub const PALETTE_FILE_EXTENSION: &str = "json";
pub const SETTINGS_FILE_NAME: &str = "settings.json";
pub const DEFAULT_PROJECT_NAME: &str = "Genel";
pub const DEFAULT_PALETTE_NAME: &str = "untitled-palette";

pub const PALETTE_TRANSFER_VERSION: &str = "1.0";
pub const EXPORT_EXTENSION_YAML: &str = "yml";
pub const EXPORT_EXTENSION_CSS: &str = "css";
pub const EXPORT_MIME_YAML: &str = "application/yaml;charset=utf-8";
pub const EXPORT_MIME_CSS: &str = "text/css;charset=utf-8";
pub const CSS_ROOT_SELECTOR: &str = ":root";
pub const CSS_VARIABLE_PREFIX: &str = "--pt";

pub const DEFAULT_CLOSE_TO_TRAY: bool = true;
pub const DEFAULT_CHECK_UPDATES_ON_START: bool = true;
pub const DEFAULT_PICKER_SHORTCUT: &str = "CommandOrControl+Shift+P";
pub const COPY_FORMAT_HEX: &str = "hex";
pub const COPY_FORMAT_RGB: &str = "rgb";

pub const THEME_SYSTEM: &str = "system";
pub const THEME_LIGHT: &str = "light";
pub const THEME_DARK: &str = "dark";
pub const THEME_TURKUAZ: &str = "turkuaz";
pub const DEFAULT_THEME: &str = THEME_SYSTEM;

pub const LANGUAGE_SYSTEM: &str = "system";
pub const LANGUAGE_TR: &str = "tr";
pub const LANGUAGE_EN: &str = "en";
pub const DEFAULT_LANGUAGE: &str = LANGUAGE_SYSTEM;
pub const UPDATER_ENDPOINT: &str =
    "https://github.com/TurkuazLabs/PixelTone/releases/latest/download/latest.json";
pub const UPDATER_PUBLIC_KEY_PLACEHOLDER: &str = "PIXELTONE_UPDATER_NOT_CONFIGURED";

pub const TRAY_ID: &str = "pixeltone-main-tray";
pub const TRAY_MENU_SHOW_ID: &str = "tray-show";
pub const TRAY_MENU_PICKER_ID: &str = "tray-picker";
pub const TRAY_MENU_QUIT_ID: &str = "tray-quit";
pub const TRAY_PICKER_EVENT: &str = "pixeltone://tray-picker";

pub const CAPTURE_SOURCE_XCAP: &str = "xcap";
pub const PLATFORM_WINDOWS: &str = "windows";
pub const PLATFORM_MACOS: &str = "macos";
pub const PLATFORM_LINUX_X11: &str = "linux-x11";
pub const PLATFORM_LINUX_WAYLAND: &str = "linux-wayland";
pub const PLATFORM_UNKNOWN: &str = "unknown";
pub const SESSION_TYPE_WAYLAND: &str = "wayland";
pub const SESSION_TYPE_X11: &str = "x11";
pub const ENV_XDG_SESSION_TYPE: &str = "XDG_SESSION_TYPE";
pub const MAGNIFIER_SIZE: u32 = 9;

pub const ERROR_INVALID_HEX: &str = "Gecerli 6 haneli HEX renk girin.";
pub const ERROR_CURSOR_POSITION: &str = "Global cursor konumu okunamadi.";
pub const ERROR_MONITOR_NOT_FOUND: &str = "Cursor konumundaki monitor bulunamadi.";
pub const ERROR_SCREEN_CAPTURE: &str = "Ekran goruntusu alinamadi.";
pub const ERROR_SCREEN_SAMPLE: &str = "Cursor konumundaki piksel okunamadi.";
pub const ERROR_PALETTE_EMPTY: &str = "Palet en az bir renk icermelidir.";
pub const ERROR_PALETTE_NAME_EMPTY: &str = "Palet adi bos olamaz.";
pub const ERROR_PALETTE_NOT_FOUND: &str = "Palet bulunamadi.";
pub const ERROR_PROJECT_EMPTY: &str = "Proje adi bos olamaz.";
pub const ERROR_IMPORT_EMPTY: &str = "YAML import icerigi bos olamaz.";
pub const ERROR_TRANSFER_VERSION: &str = "Desteklenmeyen PixelTone palet surumu.";
pub const ERROR_PICKER_SHORTCUT_EMPTY: &str = "Picker kisayolu bos olamaz.";
pub const ERROR_COPY_FORMAT_INVALID: &str = "Varsayilan kopyalama formati hex veya rgb olmalidir.";
pub const ERROR_THEME_INVALID: &str = "Tema system, light, dark veya turkuaz olmalidir.";
pub const ERROR_LANGUAGE_INVALID: &str = "Dil system, tr veya en olmalidir.";
