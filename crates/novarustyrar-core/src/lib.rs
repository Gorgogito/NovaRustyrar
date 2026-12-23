pub mod detect;
pub mod formats;
pub mod model;
pub mod ops;
pub mod preview;
pub mod progress;
pub mod security;

use thiserror::Error;

pub use detect::{archive_folder_stem, detect_by_extension, detect_format};
pub use model::{
    ArchiveEntry, ArchiveFormat, ArchiveListing, CompressionLevel, CreateOptions, ExtractOptions,
    ExtractTarget, OperationSummary, PreviewContent, TestSummary,
};
pub use ops::{
    create_archive, extract_archive, list_archive, preview_entry, resolve_extract_destination,
    test_archive,
};
pub use progress::{CancelToken, ProgressEvent, ProgressTracker};
pub use security::{normalize_archive_entry_path, sanitize_extract_path};

#[derive(Debug, Error)]
pub enum NovaRustyrarError {
    #[error("Error de lectura o escritura: {0}")]
    Io(#[from] std::io::Error),

    #[error("Error en el archivo ZIP: {0}")]
    Zip(#[from] zip::result::ZipError),

    #[error("Error en el archivo 7z: {0}")]
    SevenZ(String),

    #[error("Error en el archivo RAR: {0}")]
    Rar(String),

    #[error("formato de archivo no compatible: {0}")]
    UnsupportedFormat(String),

    #[error("ruta no segura bloqueada (protección Zip-Slip) en la entrada '{entry}': {reason}")]
    UnsafePath { entry: String, reason: String },

    #[error("se necesita una contraseña para abrir o extraer este archivo")]
    PasswordRequired,

    #[error("contraseña incorrecta para el archivo cifrado")]
    InvalidPassword,

    #[error("no se encontró la entrada dentro del archivo: {0}")]
    EntryNotFound(String),

    #[error("el archivo de destino ya existe: {0}")]
    AlreadyExists(String),

    #[error("datos no válidos: {0}")]
    InvalidInput(String),

    #[error("operación cancelada por el usuario")]
    Cancelled,

    #[error("{0}")]
    Other(String),
}
