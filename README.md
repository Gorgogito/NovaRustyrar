<p align="center"><img src=".github/assets/logo.png" width="104" alt="Logo de NovaRustyrar"></p>

<h1 align="center">NovaRustyrar</h1>

<p align="center"><b>Compresor y descompresor de archivos para Windows y Linux, en español.</b><br>
Escrito en Rust. Libre y gratuito, sin anuncios ni telemetría.</p>

## Qué hace

- Abre y explora archivos comprimidos sin extraerlos.
- Extrae todo "aquí", en una carpeta o donde elijas, con extracción inteligente.
- Crea archivos comprimidos y verifica su integridad.
- Agrega opciones al clic derecho del Explorador de Windows.
- Bloquea rutas maliciosas dentro de los archivos (protección Zip-Slip).

La interfaz está en español latinoamericano (Perú) de forma predeterminada. Se puede cambiar de idioma en **Opciones → Idioma**.

## Formatos

| Formato | Ver contenido | Extraer | Crear | Cifrado AES-256 |
| --- | :---: | :---: | :---: | :---: |
| `.zip` | Sí | Sí | Sí | Crear y extraer |
| `.7z` | Sí | Sí | Sí | Crear y extraer |
| `.rar` | Sí | Sí | Solo con `Rar.exe`* | Extraer |
| `.tar`, `.tar.gz`, `.tar.zst` | Sí | Sí | Sí | - |
| `.gz`, `.zst` | Sí | Sí | Sí | - |

<sub>* Para crear `.rar` se necesita el `Rar.exe` de WinRAR, que es un programa propietario con su propia licencia. Es opcional.</sub>

## Compilar en Windows

Necesitas Rust estable (MSVC) y, para generar el instalador, NSIS 3.x.

```powershell
cargo build --release --locked --manifest-path crates/novarustyrar-native/Cargo.toml
cargo build --release --locked -p novarustyrar-cli
crates\novarustyrar-native\target\release\novarustyrar-desktop.exe
```

Instalador (opcional):

```powershell
makensis scripts\installer.nsi
```

## Compilar en Linux

Necesitas Rust estable, un compilador de C/C++, `pkg-config` y los archivos de desarrollo de `bzip2` y `xkbcommon`. Para ejecutar, un controlador OpenGL y `xdg-desktop-portal` con selector de archivos. La integración con el Explorador y la actualización automática solo están en Windows.

```sh
cargo build --release --locked --manifest-path crates/novarustyrar-native/Cargo.toml
cargo build --release --locked -p novarustyrar-cli

install -Dm755 crates/novarustyrar-native/target/release/novarustyrar-desktop ~/.local/bin/novarustyrar-desktop
install -Dm755 target/release/novarustyrar ~/.local/bin/novarustyrar
install -Dm644 assets/icons/128x128.png ~/.local/share/icons/hicolor/128x128/apps/dev.novarustyrar.app.png
install -Dm644 scripts/dev.novarustyrar.app.desktop ~/.local/share/applications/dev.novarustyrar.app.desktop
update-desktop-database ~/.local/share/applications
```

## Línea de comandos

```powershell
novarustyrar.exe list paquete.zip
novarustyrar.exe create respaldo.zip .\carpeta --level maximum --password "clave"
novarustyrar.exe extract paquete.7z --to-folder
novarustyrar.exe extract paquete.rar --here
novarustyrar.exe test respaldo.zip
```

## Pruebas

```powershell
cargo test --locked -p novarustyrar-core -p novarustyrar-cli
cargo test --locked --manifest-path crates/novarustyrar-native/Cargo.toml
```

## Estructura

```text
crates/novarustyrar-core     Motor de compresión, cifrado y seguridad
crates/novarustyrar-cli      Herramienta de línea de comandos
crates/novarustyrar-native   Aplicación de escritorio
assets/                      Iconos
scripts/                     Instalador y menú contextual
```

## Privacidad

No recopila datos. Solo se conecta a internet para buscar actualizaciones en `github.com/Gorgogito/NovaRustyrar/releases`.

## Créditos y licencia

NovaRustyrar se basa en [RustyRAR](https://github.com/Sujalx77/Rustyrar), de [Sujalx7](https://github.com/Sujalx77). Licencia MIT: puedes usarlo, copiarlo y modificarlo libremente, conservando el aviso de copyright de [LICENSE](LICENSE).

La extracción de RAR usa la librería `unrar`, cuya licencia permite extraer pero no recrear el algoritmo de compresión RAR.
