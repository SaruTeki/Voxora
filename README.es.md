# Voxora

![Versión](https://img.shields.io/badge/versi%C3%B3n-1.7.1-c4a7ff?style=flat-square)
![Plataforma](https://img.shields.io/badge/plataforma-Windows%2010%2F11%20x64-9d78ec?style=flat-square)
![Sin conexión](https://img.shields.io/badge/sin%20conexi%C3%B3n%20tras%20los%20modelos-93e0be?style=flat-square)
![Motor](https://img.shields.io/badge/motor-Rust%20%2B%20Tauri-c4a7ff?style=flat-square)

[English](README.md) · [Français](README.fr.md) · [Deutsch](README.de.md) · [Español](README.es.md)

Transcripción y traducción de voz gratuitas y locales para Windows y Discord, con subtítulos en directo en una sola ventana.

**[Descargar Voxora-1.7.1-Rust-Setup.exe](https://github.com/SaruTeki/Voxora/releases/download/v1.7.1/Voxora-1.7.1-Rust-Setup.exe)** — el instalador sin conexión (unos **31 MB**). Los usuarios de NVIDIA pueden descargar además el [paquete CUDA](https://github.com/SaruTeki/Voxora/releases/download/v1.7.1/Voxora-1.7.1-CUDA-Pack.zip) opcional (unos 419 MB); el asistente lo descarga automáticamente si se elige NVIDIA. Consulta las [notas de la versión 1.7.1](https://github.com/SaruTeki/Voxora/releases/tag/v1.7.1) o [todas las versiones](https://github.com/SaruTeki/Voxora/releases).

## Novedades de la 1.7.1

- **Parpadeo de los subtítulos en directo corregido.** Cada vista previa mantiene ahora la traducción visible hasta la siguiente actualización, por lo que la línea ya no desaparece y vuelve durante el habla tras una pausa más larga que la duración de visualización. La tarjeta de sesión también muestra **EN VIVO** mientras un canal escucha, incluso antes de la primera línea o después de que expire la línea anterior.
- **Reescrita en Rust con Tauri.** La aplicación ya no incluye ni necesita un motor de Python. La interfaz sigue siendo la misma ventana única, ahora con motores nativos en Rust.
- **Instalador de 31 MB en lugar de 1,73 GB.** El instalador contiene la aplicación y sus motores; los modelos Whisper, los paquetes de idioma Argos y las voces Piper se descargan bajo demanda. El paquete CUDA de NVIDIA (419 MB) es una descarga opcional aparte.
- **Arranque más rápido y menos memoria.** Medido en nuestro equipo de prueba (Intel i5-10400, NVIDIA RTX 3060): la ventana aparece en unos 0,25 s en lugar de 3–4 s; el proceso de Voxora usa unos 31–44 MB en lugar de unos 245 MB; el árbol completo de procesos con WebView2 usa unos 457 MB en lugar de unos 660 MB.
- **Reconocimiento y traducción en Rust.** Whisper funciona con whisper.cpp y modelos GGML (`tiny`, `base`, `small`, `medium`, `large-v3`, `turbo`) en el procesador o en una GPU NVIDIA con el paquete CUDA. La traducción usa paquetes Argos con CTranslate2 y SentencePiece en Rust. Todo funciona sin conexión una vez preparados los modelos.
- **Misma interfaz y mismas funciones.** Dos canales de audio (salida de Discord/PC y micrófono), ventanas flotantes de subtítulos, perfiles, historial y exportación TXT/JSON, voces Piper descargables, voces de Windows, asistente, diario técnico, informe de diagnóstico, actualizaciones integradas y desinstalación limpia.
- **Se instala junto a la 1.6.1.** Voxora 1.7.1 usa `%LOCALAPPDATA%\Programs\VoxoraRust` y guarda los datos en `%LOCALAPPDATA%\Voxora-rs`. Su acceso directo y su entrada de Windows se llaman **Voxora (Rust)**. La instalación 1.6.1 y sus datos en `%LOCALAPPDATA%\Voxora` no se modifican. Los ajustes, modelos y voces aún no se migran automáticamente.
- **Rendimiento.** En nuestras pruebas, la transcripción CUDA es algo más rápida que en 1.6.1 (unos 0,31 s en lugar de 0,38 s por frase de prueba), con unos 0,8 GB de VRAM en ambas versiones. La transcripción en CPU (unos 6,8 s en lugar de 2,5 s) y la traducción Argos (unos 0,57 s en lugar de 0,05 s por frase corta) son más lentas que en 1.6.1.

## Una interfaz renovada, una sola ventana para todo

- **Conversación** — dos tarjetas de sesión en directo para **Lo que escucho** (salida de Discord/PC) y **Mi voz** (micrófono), cada una con su par de idiomas, medidor de nivel y botón iniciar/detener; dos paneles con la línea actual y las líneas anteriores; y un panel lateral de **Apariencia** para ajustar los subtítulos sin salir de la conversación.
- **Audio** — elige la salida de Discord y el micrófono, pruébalos con medidores en directo, define un umbral de activación distinto por canal, elige una voz de lectura y ajusta la reactividad de los subtítulos.
- **Apariencia** — estilos independientes para las dos ventanas flotantes de subtítulos (fuente, tamaño, opacidad, colores con selector, alineación, modo sin bordes, texto original y duración), con vista previa en directo y restablecimiento.
- **Perfiles** — guarda y vuelve a cargar combinaciones de idiomas, captura de audio y estilo.
- **Modelos** — elige modelos Whisper, el cálculo (CPU o NVIDIA) y los idiomas de traducción, consulta lo instalado y descarga solo lo que falta, con pausa y reanudación.
- **Historial** — vista combinada o por canal, búsqueda y exportación TXT/JSON. El historial permanece en memoria hasta que lo exportas.
- **Ayuda y diagnóstico** — resumen de versión, Windows, GPU y modelo; estado de la instalación; diario técnico local; copiar o guardar un informe de diagnóstico; actualizaciones integradas desde GitHub con verificación SHA-256; y desinstalación.
- **Asistente** — elección guiada de idiomas, pruebas de audio, ajuste recomendado (NVIDIA + Small o CPU + Base) y descarga solo de lo que falte.

## Capturas de pantalla

Voxora 1.7.1, interfaz en inglés. Estas capturas usan datos de demostración.

![Voxora — Conversación con subtítulos en directo y panel de Apariencia](docs/screenshots/conversation.png)

| | |
|:---:|:---:|
| **Apariencia** — estilos separados para las dos ventanas de subtítulos<br>![Voxora — Apariencia](docs/screenshots/appearance.png) | **Audio** — dispositivos, pruebas y umbrales de activación<br>![Voxora — Audio](docs/screenshots/audio.png) |
| **Historial** — vista combinada, búsqueda y exportación<br>![Voxora — Historial](docs/screenshots/history.png) | **Ayuda y diagnóstico** — diario, informe y actualizaciones<br>![Voxora — Ayuda y diagnóstico](docs/screenshots/help.png) |
| **Modelos** — Whisper e idiomas de traducción<br>![Voxora — Modelos](docs/screenshots/models.png) | **Perfiles** — conjuntos guardados de idiomas, audio y estilo<br>![Voxora — Perfiles](docs/screenshots/profiles.png) |

<details>
<summary>Asistente de configuración</summary>

![Voxora — Asistente](docs/screenshots/assistant.png)

</details>

## Funciones

- **Dos canales de audio independientes:** salida de Discord/PC (**Lo que escucho**) y micrófono (**Mi voz**), cada uno con su par de idiomas, umbral de activación y subtítulos.
- **Dos ventanas flotantes de subtítulos:** cada una con su propia fuente, tamaño, colores, opacidad, alineación, modo sin bordes y texto original.
- **Voces descargables:** 131 voces Piper gratuitas cubren 25 idiomas; descárgalas en la aplicación y reproduce traducciones sin conexión con el motor Piper integrado (ONNX Runtime y eSpeak NG). Las voces de Windows siguen disponibles.
- **Reconocimiento y traducción locales:** whisper.cpp con modelos GGML de Whisper y Argos Translate con CTranslate2. Funcionan sin conexión una vez preparados los modelos. Aceleración NVIDIA con el paquete CUDA opcional, o modo CPU.
- **Idiomas:** 25 idiomas para voces, reconocimiento y traducción (detección automática y 24 idiomas), con interfaz en español, inglés, francés y alemán. Los modelos Whisper se descargan bajo demanda; los paquetes Argos se preparan para las direcciones elegidas, con el inglés como puente cuando hace falta.
- **Historial y perfiles:** las líneas permanecen en memoria mientras escuchas, en vista combinada o por canal, con búsqueda y exportación TXT/JSON; guarda una configuración completa como perfil.
- **Asistente, actualizaciones y desinstalación limpia:** instalador autónomo pequeño, actualizaciones integradas desde GitHub, desinstalación limpia que puede conservar ajustes y modelos, diario técnico local e informe de diagnóstico en un clic, sin audio ni subtítulos.

Voxora captura toda la salida de audio de Windows seleccionada, incluidas otras aplicaciones que la utilicen. No aísla a los usuarios de Discord ni identifica a cada hablante. Los subtítulos del micrófono y del escritorio funcionan de forma independiente. Para mostrar a un amigo la traducción de tu voz, comparte tú mismo la ventana **Voxora — Mi voz** en Discord u OBS.

## Descarga e instalación (Windows)

Descarga **[Voxora-1.7.1-Rust-Setup.exe](https://github.com/SaruTeki/Voxora/releases/download/v1.7.1/Voxora-1.7.1-Rust-Setup.exe)** desde [Releases](https://github.com/SaruTeki/Voxora/releases).

1. Cierra Voxora y ejecuta el instalador. Instala la aplicación para tu cuenta de Windows, sin permisos de administrador, en `%LOCALAPPDATA%\Programs\VoxoraRust`. Verifica su contenido integrado con SHA-256 antes de extraerlo. No se instala ningún motor Python. Para una instalación silenciosa, ejecuta `Voxora-1.7.1-Rust-Setup.exe --silent --no-launch`.
2. Abre Voxora. El asistente te guía para elegir las dos direcciones, probar ambos dispositivos de audio, aplicar el ajuste recomendado y descargar solo lo que falte. Si se elige NVIDIA, el asistente descarga el paquete CUDA opcional (unos 419 MB) y lo instala en la carpeta de datos de Voxora.
3. En **Audio**, prueba ambos dispositivos: guarda silencio dos segundos y luego habla o reproduce audio de Discord. Las pruebas no guardan audio.
4. Aplica el ajuste recomendado (NVIDIA + Small o CPU + Base) y descarga solo los modelos Whisper y paquetes Argos que falten para tus opciones.
5. Termina el asistente cuando los modelos y las pruebas de audio estén listos. Puedes volver a abrirlo desde el raíl como **Asistente**, o elegir Más tarde para continuar manualmente.

Voxora instala un acceso directo **Voxora (Rust)** en el Escritorio y en el menú Inicio, y registra **Voxora (Rust)** en **Configuración de Windows > Aplicaciones > Aplicaciones instaladas**. Los datos (ajustes, perfiles, modelos, paquete CUDA y voces) se guardan en `%LOCALAPPDATA%\Voxora-rs`. La variable `VOXORA_DATA_DIR` permite usar otra carpeta.

Voxora puede actualizarse en **Ayuda y diagnóstico > Actualizar Voxora**: **Buscar actualizaciones** encuentra la última versión de GitHub y **Actualizar ahora** descarga el nuevo instalador, verifica su SHA-256, cierra Voxora, instala la actualización y reinicia la aplicación. Las actualizaciones conservan tus datos. Si la versión no tiene manifiesto de actualización Rust, la tarjeta abre la página de versiones.

Para desinstalar Voxora, usa **Ayuda y diagnóstico > Uninstall Voxora**, **Configuración de Windows > Aplicaciones > Aplicaciones instaladas > Voxora (Rust) > Desinstalar**, o `Uninstall.exe` en la carpeta de la aplicación. Voxora se cierra primero y luego elimina sus archivos, accesos directos y entrada de Windows; eliges si conservar o eliminar tus ajustes, modelos y voces en `%LOCALAPPDATA%\Voxora-rs`.

El archivo de instalación ocupa unos **31 MB (30,8 MiB)**. Requisitos: Windows 10/11 de 64 bits y Microsoft Edge WebView2 Runtime (incluido en Windows 11 y en Windows 10 recientes; instálalo desde Microsoft si falta). El instalador no instala WebView2. Una GPU NVIDIA y un controlador reciente son opcionales; el paquete CUDA añade unos 0,6 GB una vez extraído. Se necesita internet para los modelos, el paquete CUDA y las voces. El reconocimiento y la traducción funcionan sin conexión una vez preparados los modelos. Windows SmartScreen puede avisar porque el instalador no está firmado.

Almacenamiento: unos **85 MB** para la aplicación instalada, **0,3–1,3 GB** para modelos habituales Base/Small y **0,6 GB** más si instalas el paquete CUDA. Los modelos Whisper más grandes pueden necesitar varios GB.

### Junto a Voxora 1.6.1

Voxora 1.7.1 es una aplicación Rust independiente. Se instala en `%LOCALAPPDATA%\Programs\VoxoraRust` y usa `%LOCALAPPDATA%\Voxora-rs`: Voxora 1.6.1 y sus datos en `%LOCALAPPDATA%\Voxora` permanecen intactos. Puedes conservar ambas versiones. Los ajustes, perfiles, voces descargadas y modelos no se migran automáticamente: elige tus idiomas y descarga los modelos necesarios en la 1.7.1.

Requisitos: Windows 10/11 de 64 bits, Microsoft Edge WebView2 Runtime y espacio suficiente. Una GPU NVIDIA y un controlador compatibles son opcionales; se puede utilizar la CPU. El rendimiento y la calidad dependen del equipo, el modelo y el audio.

## Primer uso

1. Abre **Audio**, selecciona la misma salida que utiliza Discord y elige tu micrófono. Prueba ambos y ajusta los umbrales si el ruido de fondo activa líneas. Para leer las traducciones en voz alta, descarga una voz en **Voces descargables** y elígela en **Voz de lectura**.
2. Abre **Conversación** y elige el idioma hablado y el idioma que quieres leer en cada panel.
3. Inicia **Lo que escucho** y/o **Mi voz** con los botones de las tarjetas de sesión.
4. Abre una ventana flotante de subtítulos y personaliza cada estilo por separado en **Apariencia** (o el panel lateral).
5. Examina y busca líneas en **Historial** y exporta la vista activa en TXT o JSON. Guarda tu configuración favorita en **Perfiles**.

Los modelos preparados permiten trabajar sin conexión. «Preparar los modelos» necesita internet para descargar los modelos que falten. La detección automática puede fallar en frases cortas o con ruido; seleccionar un idioma de origen concreto suele dar resultados más previsibles. El reconocimiento y la traducción pueden contener errores y requieren tiempo de procesamiento.

## Privacidad

El reconocimiento y la traducción se realizan en el equipo. La aplicación no guarda el audio. El historial permanece en memoria salvo que lo exportes; los ajustes y perfiles se guardan localmente. El diario técnico solo guarda eventos técnicos: nunca audio ni subtítulos. Silenciarse en Discord no detiene la captura del micrófono en Voxora: utiliza el botón Detener del canal de micrófono de Voxora.

La interfaz utiliza una página local de WebView2. Windows, WebView2 y las bibliotecas de terceros tienen sus propios comportamientos y condiciones. La descarga de modelos adicionales contacta con sus servicios de alojamiento (Hugging Face y el índice de paquetes Argos). La descarga del paquete CUDA y de las voces contacta con GitHub y Hugging Face; los archivos permanecen en la carpeta de datos de Voxora hasta que los elimines.

## Código y componentes

La aplicación está escrita en Rust con Tauri. Requisitos: Windows de 64 bits, Rust stable con la cadena GNU `x86_64-pc-windows-gnu` y `w64devkit` en `%LOCALAPPDATA%\Programs\w64devkit\w64devkit`. Desde PowerShell:

```powershell
.\rust\build.ps1
.\rust\target\debug\voxora-desktop.exe
```

El script prepara las herramientas GNU locales y Ninja, y luego ejecuta Cargo. Para llamar directamente a `cargo`, usa el mismo `PATH` y `CMAKE_GENERATOR=Ninja` que en [rust/README.md](rust/README.md). La compilación debug incluye la sonda de interfaz y las funciones de autoprueba de los motores.

El script `rust/package.py` usa Python 3 solo en el equipo de compilación para ensamblar el instalador y el paquete CUDA; la aplicación instalada no usa Python. Ejecuta `python .\rust\package.py` después de compilar, o `python .\rust\package.py --skip-build` para reutilizar los binarios release existentes. Las salidas van a `rust/dist/`. Consulta [rust/README.md](rust/README.md) y [BUILD.md](BUILD.md) para los motores nativos, el contenido del instalador, las opciones de línea de comandos y las pruebas.

Consulta [THIRD_PARTY_NOTICES.md](THIRD_PARTY_NOTICES.md) para conocer los componentes y sus condiciones. Voxora 1.7.1 usa whisper.cpp, CTranslate2, paquetes de idioma Argos Translate, SentencePiece, Piper, eSpeak NG, ONNX Runtime, Tauri, WebView2 y otros componentes de terceros; sus licencias siguen aplicándose. Voxora se puede utilizar gratuitamente bajo la [Voxora Free-Use License](LICENSE). Modificar el código específico de Voxora o redistribuirlo requiere el permiso escrito de SaruTeki, sin perjuicio de los derechos legales y las condiciones de GitHub. Se permiten los ajustes y la personalización incluidos en la aplicación. Los componentes de terceros conservan sus propias licencias. No es una licencia de código abierto.

## Informar de errores

Usa [Issues](https://github.com/SaruTeki/Voxora/issues). Indica la versión de Windows, el modo GPU/CPU y los pasos para reproducir el problema. Elimina conversaciones privadas de las capturas y registros antes de publicarlos.

Haz clic en **Copiar diagnóstico** al final del raíl lateral para copiar la versión, la versión de Windows, la GPU, el modelo y el último error. El archivo `journal.log` indicado solo contiene eventos técnicos: ni audio ni subtítulos.
