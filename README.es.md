# Voxora

![Versión](https://img.shields.io/badge/versi%C3%B3n-1.6.1-c4a7ff?style=flat-square)
![Plataforma](https://img.shields.io/badge/plataforma-Windows%2010%2F11%20x64-9d78ec?style=flat-square)
![Sin conexión](https://img.shields.io/badge/sin%20conexi%C3%B3n%20tras%20los%20modelos-93e0be?style=flat-square)

[English](README.md) · [Français](README.fr.md) · [Deutsch](README.de.md) · [Español](README.es.md)

Transcripción y traducción de voz gratuitas y locales para Windows y Discord, con subtítulos en directo en una sola ventana.

**[Descargar Voxora-1.6.1-Setup.exe](https://github.com/SaruTeki/Voxora/releases/download/v1.6.1/Voxora-1.6.1-Setup.exe)** — el instalador autónomo completo (unos 1,73 GB). No hace falta ningún ZIP de parche. Consulta las [notas de la versión 1.6.1](https://github.com/SaruTeki/Voxora/releases/tag/v1.6.1) o [todas las versiones](https://github.com/SaruTeki/Voxora/releases).

## Novedades de la 1.6.1

- **Desinstalar desde Voxora:** **Ayuda y diagnóstico > Desinstalar Voxora** cierra Voxora, elimina los archivos de la aplicación, sus accesos directos y su entrada de Windows, y pregunta si quieres conservar tus ajustes y modelos.
- **Conservar o eliminar tus datos:** conserva ajustes, modelos, perfiles y voces descargadas para una próxima instalación, o elimínalo todo. El desinstalador espera a que Voxora libere sus archivos: Windows ya no bloquea la carpeta.
- **Configuración de Windows:** Voxora aparece en **Configuración de Windows > Aplicaciones > Aplicaciones instaladas**, y un acceso directo del menú Inicio abre el mismo desinstalador.

## Una interfaz renovada, una sola ventana para todo

Voxora 1.5 presenta una nueva interfaz de ventana única con un raíl de navegación:

- **Conversación** — dos tarjetas de sesión en directo para **Lo que escucho** (salida de Discord/PC) y **Mi voz** (micrófono), cada una con su par de idiomas, medidor de nivel y botón iniciar/detener; dos paneles con la línea actual y las líneas anteriores; y un panel lateral de **Apariencia** para ajustar los subtítulos sin salir de la conversación.
- **Audio** — elige la salida de Discord y el micrófono, pruébalos con medidores en directo, define un umbral de activación distinto por canal y ajusta la reactividad de los subtítulos.
- **Apariencia** — estilos independientes para las dos ventanas flotantes de subtítulos (fuente, tamaño, opacidad, colores con selector, alineación, modo sin bordes, texto original y duración), con vista previa en directo y restablecimiento.
- **Perfiles** — guarda y vuelve a cargar combinaciones de idiomas, captura de audio y estilo.
- **Modelos** — elige modelos Whisper e idiomas de traducción, consulta lo instalado y descarga solo lo que falta, con pausa y reanudación.
- **Historial** — vista combinada o por canal, búsqueda y exportación TXT/JSON. El historial permanece en memoria hasta que lo exportas.
- **Ayuda y diagnóstico** — resumen de versión, Windows, GPU y modelo; estado de la instalación; diario técnico local; copiar o guardar un informe de diagnóstico; y actualizaciones integradas desde GitHub con verificación SHA-256 y reinicio automático.
- **Asistente** — elección guiada de idiomas, pruebas de audio, ajuste recomendado (NVIDIA + Small o CPU + Base) y descarga solo de los modelos que faltan.

## Capturas de pantalla

Voxora, interfaz en inglés.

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
- **Voces descargables:** 131 voces Piper gratuitas cubren 25 idiomas; descárgalas en la aplicación y reproduce traducciones sin conexión. Las voces de Windows siguen disponibles.
- **Reconocimiento y traducción locales:** faster-whisper con VAD Silero y Argos Translate. Funcionan sin conexión una vez preparados los modelos. Aceleración NVIDIA o modo CPU.
- **Idiomas:** 25 idiomas para voces, reconocimiento y traducción (detección automática y 24 idiomas), con interfaz en español, inglés, francés y alemán. Los modelos de traducción se preparan bajo demanda; el inglés sirve de puente cuando hace falta.
- **Historial y perfiles:** las líneas permanecen en memoria mientras escuchas, en vista combinada o por canal, con búsqueda y exportación TXT/JSON; guarda una configuración completa como perfil.
- **Asistente, actualizaciones y desinstalación sencillos:** instalador autónomo, actualización rápida en el sitio, actualizaciones integradas desde GitHub, desinstalación limpia que puede conservar ajustes y modelos, diario técnico local e informe de diagnóstico en un clic, sin audio ni subtítulos.

Voxora captura toda la salida de audio de Windows seleccionada, incluidas otras aplicaciones que la utilicen. No aísla a los usuarios de Discord ni identifica a cada hablante. Los subtítulos del micrófono y del escritorio funcionan de forma independiente. Para mostrar a un amigo la traducción de tu voz, comparte tú mismo la ventana **Voxora — Mi voz** en Discord u OBS.

## Descarga e instalación (Windows)

Descarga **[Voxora-1.6.1-Setup.exe](https://github.com/SaruTeki/Voxora/releases/download/v1.6.1/Voxora-1.6.1-Setup.exe)** desde [Releases](https://github.com/SaruTeki/Voxora/releases).

1. Cierra Voxora y ejecuta el instalador. Instala la aplicación y su motor de Python para tu cuenta de Windows sin permisos de administrador. Verifica su contenido e instala Microsoft WebView2 si falta, tras comprobar la firma de Microsoft.
2. Abre Voxora. El asistente te guía para elegir las dos direcciones, probar ambos dispositivos de audio, aplicar el ajuste recomendado y descargar solo los modelos que falten.
3. En **Audio**, prueba ambos dispositivos: guarda silencio dos segundos y luego habla o reproduce audio de Discord. Las pruebas no guardan audio.
4. Aplica el ajuste recomendado (NVIDIA + Small o CPU + Base) y descarga solo los modelos que falten para tus opciones.
5. Termina el asistente cuando los modelos y las pruebas de audio estén listos. Puedes volver a abrirlo desde el raíl como **Asistente**, o elegir Más tarde para continuar manualmente.

Si Voxora ya está instalado, el instalador lo detecta y ofrece **Actualizar Voxora**. Esta actualización rápida solo reemplaza los archivos de la aplicación y elimina la carpeta `__pycache__` antigua; el motor Python, los ajustes y los modelos se conservan.

Voxora también puede actualizarse en **Ayuda y diagnóstico > Actualizar Voxora**: **Buscar actualizaciones** encuentra la última versión de GitHub y **Actualizar ahora** descarga el paquete, verifica su SHA-256, lo instala y reinicia Voxora. Si la versión no tiene paquete de actualización, la tarjeta abre la página de versiones.

Para desinstalar Voxora, usa **Ayuda y diagnóstico > Desinstalar Voxora**, **Configuración de Windows > Aplicaciones > Aplicaciones instaladas**, el acceso directo **Desinstalar Voxora** del menú Inicio o `Uninstall.exe` en la carpeta de la aplicación. Voxora se cierra primero y luego elimina sus archivos; eliges si conservar o eliminar tus ajustes y modelos.

Examinar permite elegir la unidad y la carpeta de instalación. Con una ubicación personalizada, los modelos y las descargas permanecen en la misma unidad, dentro de la carpeta Voxora elegida. La instalación predeterminada conserva los datos en LocalAppData/Voxora. La ubicación se recuerda. Pausa detiene la instalación y elimina la copia parcial.

El instalador es autónomo: no descarga la aplicación. Los modelos de traducción admiten pausa/reanudación; los modelos de voz usan la caché reanudable de Hugging Face. Reinicia una descarga interrumpida para reanudarla. Automático prepara francés, inglés, alemán y español; un idioma de origen concreto limita las descargas a las direcciones necesarias. Algunas traducciones pasan por el inglés.

El archivo de instalación ocupa unos **1,73 GB (1,61 GiB)**. Se necesita internet para los modelos y, si falta, para Microsoft WebView2. El reconocimiento y la traducción funcionan sin conexión una vez preparados los modelos. Windows SmartScreen puede avisar porque el instalador no está firmado.

Almacenamiento: unos **3,4 GB** para la aplicación, **0,3–1,3 GB** para modelos habituales Base/Small y un archivo de instalación de **1,73 GB**. El instalador exige **7 GB libres**. Los modelos más grandes pueden necesitar más espacio.

### Instalación manual / portátil

El instalador 1.6.1 es la instalación admitida. Instala la aplicación y su motor de Python juntos y no descarga la aplicación. No se publica un ZIP portátil separado para esta versión.

La versión instalada conserva ajustes y modelos en `%LOCALAPPDATA%/Voxora`; una instalación personalizada los guarda en su carpeta `Data`. No copies `data-location.txt` de una instalación a una carpeta portátil.

Requisitos: Windows 10/11 de 64 bits, Microsoft Edge WebView2 y espacio suficiente. Una GPU NVIDIA y un controlador compatibles son opcionales; se puede utilizar la CPU. El rendimiento y la calidad dependen del equipo, el modelo y el audio.

## Primer uso

1. Abre **Audio**, selecciona la misma salida que utiliza Discord y elige tu micrófono. Prueba ambos y ajusta los umbrales si el ruido de fondo activa líneas. Para leer las traducciones en voz alta, descarga una voz en **Voces descargables** y elígela en **Voz de lectura**.
2. Abre **Conversación** y elige el idioma hablado y el idioma que quieres leer en cada panel.
3. Inicia **Lo que escucho** y/o **Mi voz** con los botones de las tarjetas de sesión.
4. Abre una ventana flotante de subtítulos y personaliza cada estilo por separado en **Apariencia** (o el panel lateral).
5. Examina y busca líneas en **Historial** y exporta la vista activa en TXT o JSON. Guarda tu configuración favorita en **Perfiles**.

Los modelos preparados permiten trabajar sin conexión. «Preparar los modelos» necesita internet para descargar los modelos que falten. La detección automática puede fallar en frases cortas o con ruido; seleccionar un idioma de origen concreto suele dar resultados más previsibles. El reconocimiento y la traducción pueden contener errores y requieren tiempo de procesamiento.

## Privacidad

El reconocimiento y la traducción se realizan en el equipo. La aplicación no guarda el audio. El historial permanece en memoria salvo que lo exportes; los ajustes y perfiles se guardan localmente. El diario técnico solo guarda eventos técnicos: nunca audio ni subtítulos. Silenciarse en Discord no detiene la captura del micrófono en Voxora: utiliza el botón Detener del canal de micrófono de Voxora.

La interfaz utiliza una página local de WebView2. Windows, WebView2 y las bibliotecas de terceros tienen sus propios comportamientos y condiciones. La descarga de modelos adicionales contacta con sus servicios de alojamiento. La descarga de una voz contacta con Hugging Face; los archivos permanecen en la carpeta de datos de Voxora hasta que los elimines en la aplicación.

## Código y componentes

Las instrucciones para ejecutar el código fuente están en la [guía en inglés](README.md#run-from-source) y las del lanzador en [BUILD.md](BUILD.md). El EXE por sí solo no es independiente: inicia el Python portátil situado a su lado. El motor de voz Piper se incluye en `vendor/` y se carga desde la carpeta de la aplicación. Consulta [THIRD_PARTY_NOTICES.md](THIRD_PARTY_NOTICES.md) para conocer los componentes y sus condiciones. Voxora se puede utilizar gratuitamente bajo la [Voxora Free-Use License](LICENSE). Modificar el código específico de Voxora o redistribuirlo requiere el permiso escrito de SaruTeki, sin perjuicio de los derechos legales y las condiciones de GitHub. Se permiten los ajustes y la personalización incluidos en la aplicación. Los componentes de terceros conservan sus propias licencias. No es una licencia de código abierto.

## Informar de errores

Usa [Issues](https://github.com/SaruTeki/Voxora/issues). Indica la versión de Windows, el modo GPU/CPU y los pasos para reproducir el problema. Elimina conversaciones privadas de las capturas y registros antes de publicarlos.

Haz clic en **Copiar diagnóstico** al final del raíl lateral para copiar la versión, la versión de Windows, la GPU, el modelo y el último error. El archivo `journal.log` indicado solo contiene eventos técnicos: ni audio ni subtítulos.
