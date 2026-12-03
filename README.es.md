# Voxora

[English](README.md) · [Français](README.fr.md) · [Deutsch](README.de.md) · [Español](README.es.md)

Transcripción y traducción de voz gratuitas para Windows y Discord, disponibles sin conexión después de instalar los modelos.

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

En [Releases](https://github.com/SaruTeki/Voxora/releases), descargue los dos archivos de la misma versión:

1. `Voxora-1.4.0-App-Windows.zip`
2. `Voxora-1.4.0-Models.zip`

Extraiga ambos ZIP en la misma carpeta de destino y combine sus carpetas `Voxora`. `Voxora.exe`, `desktop.py`, `python/` y `models/` deben quedar juntos dentro de `Voxora`. Ejecute `Voxora.exe` y conserve todos los archivos. Cada ZIP se extrae normalmente: no son partes numeradas de un archivo.

Requisitos: Windows 10/11 de 64 bits, Microsoft Edge WebView2 y espacio suficiente para los archivos extraídos. El modo GPU requiere una tarjeta NVIDIA y un controlador compatibles. Seleccione CPU si la GPU no está disponible; el rendimiento depende del equipo.

## Uso

1. En Audio, seleccione la misma salida que utiliza Discord y su micrófono.
2. Elija los idiomas de origen y destino en cada columna.
3. Inicie la escucha de la salida y/o del micrófono.
4. Abra las ventanas de subtítulos y personalice cada una por separado en Apariencia.
5. Exporte cada historial con su propio botón Exportar.

Los modelos incluidos permiten trabajar sin conexión. « Preparar los modelos » necesita internet para descargar los modelos que falten. Los demás idiomas disponibles requieren modelos compatibles. La detección automática puede fallar en frases cortas o con ruido; seleccionar un idioma de origen concreto suele dar resultados más previsibles. El reconocimiento y la traducción pueden contener errores y requieren tiempo de procesamiento.

## Privacidad

El reconocimiento y la traducción se realizan en el equipo. La aplicación no guarda el audio. El historial permanece en memoria salvo que lo exporte; los ajustes y perfiles se guardan localmente. Silenciarse en Discord no detiene la captura del micrófono en Voxora: utilice el botón Detener del canal de micrófono de Voxora.

La interfaz utiliza una página local de WebView2. Windows, WebView2 y las bibliotecas de terceros tienen sus propios comportamientos y condiciones. La descarga de modelos adicionales contacta con sus servicios de alojamiento.

## Código y componentes

Las instrucciones para ejecutar el código fuente están en la [guía en inglés](README.md#run-from-source) y las del lanzador en [BUILD.md](BUILD.md). El EXE por sí solo no es independiente: inicia el Python portátil situado a su lado. Consulte [THIRD_PARTY_NOTICES.md](THIRD_PARTY_NOTICES.md) para conocer los componentes y sus condiciones. Voxora se puede utilizar gratuitamente bajo la [Voxora Free-Use License](LICENSE). Modificar el código específico de Voxora o redistribuirlo requiere el permiso escrito de SaruTeki, sin perjuicio de los derechos legales y las condiciones de GitHub. Se permiten los ajustes y la personalización incluidos en la aplicación. Los componentes de terceros conservan sus propias licencias. No es una licencia de código abierto.

## Informar de errores

Utilice [Issues](https://github.com/SaruTeki/Voxora/issues). Indique la versión de Windows, el modo GPU/CPU y los pasos para reproducir el problema. Elimine conversaciones privadas de las capturas y registros antes de publicarlos.
