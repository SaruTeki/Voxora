# Voxora

[English](README.md) · [Français](README.fr.md) · [Deutsch](README.de.md) · [Español](README.es.md)

Transcripción y traducción de voz gratuitas para Windows y Discord, disponibles sin conexión después de instalar los modelos.

**1.5.2:** Corregidas las barras de nivel de audio entrecortadas. Las mediciones son independientes de las comprobaciones de modelos y la animación es más fluida en ambos canales. Voxora ahora se abre en el centro de la pantalla.

**Corrección 1.5.1:** los clics repetidos para descargar modelos ya no indican una escucha activa inexistente. El asistente aparece automáticamente una sola vez y sigue disponible en el menú. El selector de color mantiene un indicador circular a cualquier anchura. El instalador puede reutilizar la versión 1.5.0 en la misma ubicación; en otro caso descarga el motor verificado y aplica la pequeña corrección 1.5.2.

**Descarga recomendada: solo `Voxora-1.5.2-Setup.exe`.** El instalador descarga automáticamente el motor y la actualización necesarios. No hace falta descargar el ZIP de la actualización manualmente.

## Capturas de pantalla

Conversación y estilos de subtítulos independientes (interfaz en inglés, captura detenida).

![Voxora — Conversation](docs/screenshots/conversation.png)

<details>
<summary>Ajustes de apariencia independientes para ambas ventanas de subtítulos.</summary>

![Voxora — Appearance](docs/screenshots/appearance.png)

</details>

## Funciones

- Dos canales de audio independientes: la salida de Discord/escritorio y el micrófono.
- Dos ventanas de subtítulos con ajustes independientes de fuente, tamaño, colores, opacidad, alineación y texto original.
- Historiales en paralelo y exportaciones TXT/JSON separadas.
- Reconocimiento local con faster-whisper y traducción local con Argos Translate.
- Interfaz en español, inglés, francés y alemán; modelos de traducción preparados para estos cuatro idiomas.
- Aceleración mediante una GPU NVIDIA compatible o procesamiento en la CPU.

Voxora captura toda la salida de audio seleccionada, incluidas otras aplicaciones que la utilicen. No aísla a los usuarios de Discord ni identifica a cada hablante. Para mostrar la traducción de su voz a un amigo, comparta usted mismo la ventana « Voxora — Mi voz » en Discord u OBS.

## Descarga e instalación

Examinar permite elegir la unidad y la carpeta de instalación. Con una ubicación personalizada, los modelos y las descargas permanecen en la misma unidad, dentro de la carpeta Voxora elegida. La instalación predeterminada conserva los datos en LocalAppData/Voxora. La ubicación se recuerda. Las conexiones tienen un tiempo límite, la pausa responde inmediatamente y se informa claramente si falta un archivo de la versión.

### Recomendado: un solo programa de instalación

Descarga **[Voxora-1.5.2-Setup.exe](https://github.com/SaruTeki/Voxora/releases/download/v1.5.2/Voxora-1.5.2-Setup.exe)** desde [Releases](https://github.com/SaruTeki/Voxora/releases).

1. Ejecuta el instalador. Descarga la aplicación y la instala para tu cuenta de Windows sin permisos de administrador. Si falta WebView2, instala el componente oficial tras verificar la firma de Microsoft.
2. Abre Voxora y elige las dos direcciones de traducción en el asistente.
3. Prueba el micrófono y la salida de Discord: guarda silencio dos segundos y luego habla o reproduce audio. La prueba no guarda audio.
4. Aplica la recomendación (NVIDIA + Small o CPU + Base) y descarga solo los modelos que falten para tus opciones.
5. Finaliza tras comprobar los modelos y ambas pruebas de audio. El asistente sigue disponible en el menú; « Más tarde » permite configurar manualmente.

El instalador reanuda las descargas de la aplicación tras una interrupción. Los modelos de traducción admiten pausa/reanudación; los modelos de voz utilizan la caché reanudable de Hugging Face. Inicia de nuevo una descarga interrumpida para reanudarla. Automático prepara francés, inglés, alemán y español; un idioma de origen concreto limita las descargas a las direcciones necesarias. Algunas traducciones pasan por el inglés.

El EXE es pequeño, pero descarga unos **1,75 GB** para la aplicación y después los modelos elegidos. Reserva varios GB libres. Se necesita internet para descargar; después, el reconocimiento y la traducción funcionan sin conexión.

Almacenamiento: unos **3,3 GB** para la aplicación, **0,3–1,3 GB** para modelos habituales Base/Small y **1,75 GB** de descarga temporal. El instalador exige **7 GB libres** y elimina su ZIP tras una instalación correcta. Los modelos más grandes pueden necesitar más espacio.

### Instalación manual / portátil

Para obtener la versión 1.5.2 manualmente, extrae primero el ZIP de la aplicación 1.5.0 y después [Voxora-1.5.2-Patch.zip](https://github.com/SaruTeki/Voxora/releases/download/v1.5.2/Voxora-1.5.2-Patch.zip) en el mismo destino, combinando las carpetas Voxora y reemplazando los archivos. El Setup EXE lo hace automáticamente.

Extrae completamente `Voxora-1.5.0-App-Windows.zip` y ejecuta `Voxora.exe`. Prepara los modelos en el asistente o reutiliza una carpeta `models/` compatible. El [paquete de modelos 1.4.0](https://github.com/SaruTeki/Voxora/releases/download/v1.4.0/Voxora-1.4.0-Models.zip) sigue siendo compatible: incorpora su carpeta `Voxora/models/` a la versión portátil.

La versión instalada conserva los ajustes y modelos en `%LOCALAPPDATA%/Voxora`; la portátil, junto a la aplicación. Conserva todos los archivos juntos y no copies `data-location.txt` desde una instalación a una carpeta portátil.

Requisitos: Windows 10/11 de 64 bits, Microsoft Edge WebView2 y espacio suficiente. Una GPU NVIDIA y un controlador compatibles son opcionales; se puede utilizar la CPU. El rendimiento y la calidad dependen del equipo, el modelo y el audio.

## Uso

1. En Audio, seleccione la misma salida que utiliza Discord y su micrófono.
2. Elija los idiomas de origen y destino en cada columna.
3. Inicie la escucha de la salida y/o del micrófono.
4. Abra las ventanas de subtítulos y personalice cada una por separado en Apariencia.
5. Exporte cada historial con su propio botón Exportar.

Los modelos preparados permiten trabajar sin conexión. « Preparar los modelos » necesita internet para descargar los modelos que falten. Los demás idiomas disponibles requieren modelos compatibles. La detección automática puede fallar en frases cortas o con ruido; seleccionar un idioma de origen concreto suele dar resultados más previsibles. El reconocimiento y la traducción pueden contener errores y requieren tiempo de procesamiento.

## Privacidad

El reconocimiento y la traducción se realizan en el equipo. La aplicación no guarda el audio. El historial permanece en memoria salvo que lo exporte; los ajustes y perfiles se guardan localmente. Silenciarse en Discord no detiene la captura del micrófono en Voxora: utilice el botón Detener del canal de micrófono de Voxora.

La interfaz utiliza una página local de WebView2. Windows, WebView2 y las bibliotecas de terceros tienen sus propios comportamientos y condiciones. La descarga de modelos adicionales contacta con sus servicios de alojamiento.

## Código y componentes

Las instrucciones para ejecutar el código fuente están en la [guía en inglés](README.md#run-from-source) y las del lanzador en [BUILD.md](BUILD.md). El EXE por sí solo no es independiente: inicia el Python portátil situado a su lado. Consulte [THIRD_PARTY_NOTICES.md](THIRD_PARTY_NOTICES.md) para conocer los componentes y sus condiciones. Voxora se puede utilizar gratuitamente bajo la [Voxora Free-Use License](LICENSE). Modificar el código específico de Voxora o redistribuirlo requiere el permiso escrito de SaruTeki, sin perjuicio de los derechos legales y las condiciones de GitHub. Se permiten los ajustes y la personalización incluidos en la aplicación. Los componentes de terceros conservan sus propias licencias. No es una licencia de código abierto.

## Informar de errores

Utilice [Issues](https://github.com/SaruTeki/Voxora/issues). Indique la versión de Windows, el modo GPU/CPU y los pasos para reproducir el problema. Elimine conversaciones privadas de las capturas y registros antes de publicarlos.
