use clap::{Parser, Subcommand, ValueEnum};
use novarustyrar_core::{
    ArchiveFormat, CancelToken, CompressionLevel, CreateOptions, ExtractOptions, ExtractTarget,
    ProgressTracker, create_archive, detect_by_extension, extract_archive, list_archive,
    preview_entry, test_archive,
};
use std::io::{self, Write};
use std::path::PathBuf;
use std::process::ExitCode;

#[derive(Parser)]
#[command(
    name = "novarustyrar",
    author,
    version,
    about = "NovaRustyrar — compresor y descompresor de archivos, rápido y seguro",
    after_help = "https://github.com/Gorgogito/NovaRustyrar — basado en RustyRAR de Sujalx7"
)]
struct Cli {
    #[command(subcommand)]
    command: Commands,
}

#[derive(Copy, Clone, ValueEnum)]
enum CliFormat {
    Zip,
    #[value(name = "7z")]
    SevenZ,
    Tar,
    #[value(name = "tar-gz", alias = "tgz")]
    TarGz,
    #[value(name = "tar-zst", alias = "tzst")]
    TarZst,
    Gz,
    Zst,
}

impl From<CliFormat> for ArchiveFormat {
    fn from(value: CliFormat) -> Self {
        match value {
            CliFormat::Zip => ArchiveFormat::Zip,
            CliFormat::SevenZ => ArchiveFormat::SevenZ,
            CliFormat::Tar => ArchiveFormat::Tar,
            CliFormat::TarGz => ArchiveFormat::TarGz,
            CliFormat::TarZst => ArchiveFormat::TarZst,
            CliFormat::Gz => ArchiveFormat::Gz,
            CliFormat::Zst => ArchiveFormat::Zst,
        }
    }
}

#[derive(Copy, Clone, ValueEnum)]
enum CliLevel {
    Store,
    Fast,
    Normal,
    Maximum,
}

impl From<CliLevel> for CompressionLevel {
    fn from(value: CliLevel) -> Self {
        match value {
            CliLevel::Store => CompressionLevel::Store,
            CliLevel::Fast => CompressionLevel::Fast,
            CliLevel::Normal => CompressionLevel::Normal,
            CliLevel::Maximum => CompressionLevel::Maximum,
        }
    }
}

#[derive(Subcommand)]
enum Commands {
    /// Lista el contenido sin extraerlo
    List {
        archive: PathBuf,
        #[arg(short, long)]
        password: Option<String>,
        #[arg(long)]
        json: bool,
    },
    /// Crea un archivo comprimido (.zip, .7z, .tar, .tar.gz, .tar.zst, .gz, .zst)
    Create {
        output: PathBuf,
        #[arg(required = true)]
        inputs: Vec<PathBuf>,
        #[arg(short, long, value_enum)]
        format: Option<CliFormat>,
        #[arg(short, long, value_enum, default_value_t = CliLevel::Normal)]
        level: CliLevel,
        #[arg(short, long)]
        password: Option<String>,
        #[arg(short = 'j', long, default_value_t = 0)]
        threads: usize,
    },
    /// Extrae un archivo (.zip, .rar, .7z, .tar, .tar.gz, .gz, .zst)
    Extract {
        archive: PathBuf,
        /// Extrae junto al archivo
        #[arg(long, conflicts_with_all = ["to_folder", "output"])]
        here: bool,
        /// Extrae en una subcarpeta con el nombre del archivo
        #[arg(long, conflicts_with_all = ["here", "output"])]
        to_folder: bool,
        /// Extrae en la carpeta que indiques
        #[arg(short, long)]
        output: Option<PathBuf>,
        /// Entradas específicas que se van a extraer
        #[arg(long = "entry")]
        entries: Vec<String>,
        #[arg(short, long)]
        password: Option<String>,
        #[arg(long)]
        overwrite: bool,
        #[arg(short = 'j', long, default_value_t = 0)]
        threads: usize,
    },
    /// Verifica la integridad del archivo
    Test {
        archive: PathBuf,
        #[arg(short, long)]
        password: Option<String>,
    },
    /// Muestra un texto, código o imagen que está dentro del archivo
    Preview {
        archive: PathBuf,
        entry: String,
        #[arg(short, long)]
        password: Option<String>,
        #[arg(long)]
        json: bool,
    },
}

fn main() -> ExitCode {
    let cli = Cli::parse();
    let cancel = CancelToken::new();

    match run(cli, &cancel) {
        Ok(()) => ExitCode::SUCCESS,
        Err(err) => {
            eprintln!("\nError de novarustyrar: {err}");
            ExitCode::FAILURE
        }
    }
}

fn run(cli: Cli, cancel: &CancelToken) -> Result<(), Box<dyn std::error::Error>> {
    match cli.command {
        Commands::List {
            archive,
            password,
            json,
        } => {
            let listing = list_archive(&archive, password.as_deref())?;
            if json {
                println!("{}", serde_json::to_string_pretty(&listing)?);
            } else {
                println!(
                    "{} ({}) — {} archivos, {} carpetas, {} sin comprimir",
                    listing.archive_path.display(),
                    listing.format_label,
                    listing.entry_count,
                    listing.folder_count,
                    human_bytes(listing.total_uncompressed)
                );
                println!("{:<12} {:<12} {:<8} {:<5} {}", "Tamaño", "Comprimido", "Reduc.", "Cifr.", "Ruta");
                for e in listing.entries {
                    let size = if e.is_dir {
                        "<DIR>".to_owned()
                    } else {
                        human_bytes(e.size)
                    };
                    let packed = e
                        .compressed_size
                        .map(human_bytes)
                        .unwrap_or_else(|| "-".to_owned());
                    let ratio = e
                        .ratio
                        .map(|r| format!("{r:.1}%"))
                        .unwrap_or_else(|| "-".to_owned());
                    let enc = if e.encrypted { "AES" } else { "-" };
                    println!("{size:<12} {packed:<12} {ratio:<8} {enc:<5} {}", e.path);
                }
            }
        }
        Commands::Create {
            output,
            inputs,
            format,
            level,
            password,
            threads,
        } => {
            let resolved_fmt = match format {
                Some(f) => f.into(),
                None => detect_by_extension(&output)?,
            };
            let tracker = make_cli_tracker("create");
            let opts = CreateOptions {
                inputs,
                output_path: output,
                format: resolved_fmt,
                level: level.into(),
                password,
                threads,
            };
            let summary = create_archive(&opts, &tracker, cancel)?;
            eprintln!();
            println!(
                "Creado {} ({}) — {} archivos ({}) en {} ms ({:.2} MB/s)",
                summary.output_path.display(),
                summary.format.label(),
                summary.files_processed,
                human_bytes(summary.bytes_processed),
                summary.elapsed_ms,
                summary.average_speed_mb_s
            );
        }
        Commands::Extract {
            archive,
            here,
            to_folder,
            output,
            entries,
            password,
            overwrite,
            threads,
        } => {
            let target = if let Some(dir) = output {
                ExtractTarget::Custom(dir)
            } else if here {
                ExtractTarget::Here
            } else if to_folder {
                ExtractTarget::ToFolder
            } else {
                ExtractTarget::ToFolder
            };
            let tracker = make_cli_tracker("extract");
            let opts = ExtractOptions {
                archive_path: archive,
                target,
                password,
                selected_entries: entries,
                overwrite,
            };
            let summary = extract_archive(&opts, threads, &tracker, cancel)?;
            eprintln!();
            println!(
                "Extraído en {} ({}) — {} archivos ({}) en {} ms ({:.2} MB/s)",
                summary.output_path.display(),
                summary.format.label(),
                summary.files_processed,
                human_bytes(summary.bytes_processed),
                summary.elapsed_ms,
                summary.average_speed_mb_s
            );
        }
        Commands::Test { archive, password } => {
            let tracker = make_cli_tracker("test");
            let summary = test_archive(&archive, password.as_deref(), &tracker, cancel)?;
            eprintln!();
            println!(
                "Verificado {} ({}) — {} archivos ({}) correctos en {} ms",
                summary.archive_path.display(),
                summary.format.label(),
                summary.files_tested,
                human_bytes(summary.bytes_verified),
                summary.elapsed_ms
            );
        }
        Commands::Preview {
            archive,
            entry,
            password,
            json,
        } => {
            let content = preview_entry(&archive, &entry, password.as_deref())?;
            if json {
                println!("{}", serde_json::to_string_pretty(&content)?);
            } else {
                match content {
                    novarustyrar_core::PreviewContent::Text { text, language, .. } => {
                        println!("--- [{language}] {entry} ---\n{text}");
                    }
                    novarustyrar_core::PreviewContent::Image { mime, size, .. } => {
                        println!("Imagen ({mime}, {})", human_bytes(size));
                    }
                    novarustyrar_core::PreviewContent::Binary {
                        size,
                        hex_head,
                        message,
                    } => {
                        println!("{message} ({})\n{hex_head}", human_bytes(size));
                    }
                }
            }
        }
    };
    Ok(())
}

fn make_cli_tracker(op: &str) -> ProgressTracker {
    ProgressTracker::new(op, 0, 0, |ev| {
        eprint!(
            "\r[{:.1}%] {}/{} archivos · {:.2} MB/s · {}",
            ev.percent, ev.files_done, ev.files_total, ev.speed_mb_s, ev.current_file
        );
        let _ = io::stderr().flush();
    })
}

fn human_bytes(bytes: u64) -> String {
    const UNITS: [&str; 5] = ["B", "KB", "MB", "GB", "TB"];
    let mut val = bytes as f64;
    let mut idx = 0usize;
    while val >= 1024.0 && idx < UNITS.len() - 1 {
        val /= 1024.0;
        idx += 1;
    }
    if idx == 0 {
        format!("{bytes} B")
    } else {
        format!("{val:.1} {}", UNITS[idx])
    }
}
