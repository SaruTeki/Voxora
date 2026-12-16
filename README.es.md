# Voxora

[English](README.md) · [Français](README.fr.md) · [Deutsch](README.de.md) · [Español](README.es.md)

Transcripción y traducción de voz gratuitas para Windows y Discord, disponibles sin conexión después de instalar los modelos.

**1.5.3:** Nueva interfaz de una sola ventana con barra de navegación, tarjetas de sesión, panel de apariencia, historial combinado, perfiles y Ayuda y diagnóstico. Se añadió un diario técnico local y un informe de diagnóstico. Se corrigió la ventana vacía cuando falta un paquete opcional y el bloqueo de las pruebas de audio con dispositivos loopback silenciosos. El instalador ahora es autónomo y sin conexión, y verifica su contenido.

**Descarga recomendada: solo `Voxora-1.5.3-Setup.exe`.** Contiene la aplicación y su motor de Python. No hace falta el ZIP de actualización.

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
- Historial combinado y por canal, con exportación TXT/JSON.
- Reconocimiento local con faster-whisper y traducción local con Argos Translate.
- Interfaz en español, inglés, francés y alemán; modelos de traducción preparados para estos cuatro idiomas.
- Aceleración mediante una GPU NVIDIA compatible o procesamiento en la CPU.

Voxora captura toda la salida de audio seleccionada, incluidas otras aplicaciones que la utilicen. No aísla a los usuarios de Discord ni identifica a cada hablante. Para mostrar la traducción de su voz a un amigo, comparta usted mismo la ventana « Voxora — Mi voz » en Discord u OBS.

## Descarga e instalación

Examinar permite elegir la unidad y la carpeta de instalación. Con una ubicación personalizada, los modelos y las descargas permanecen en la misma unidad, dentro de la carpeta Voxora elegida. La instalación predeterminada conserva los datos en LocalAppData/Voxora. La ubicación se recuerda. Pausa detiene la instalación y elimina la copia parcial.

### Recomendado: un solo programa de instalación

Descarga **[Voxora-1.5.3-Setup.exe](https://github.com/SaruTeki/Voxora/releases/download/v1.5.3/Voxora-1.5.3-Setup.exe)** desde [Releases](https://github.com/SaruTeki/Voxora/releases).

1. Cierra Voxora y ejecuta el instalador. Instala la aplicación y su motor de Python para tu cuenta de Windows sin permisos de administrador. Verifica su contenido e instala Microsoft WebView2 si falta, tras comprobar la firma de Microsoft.
2. Abre Voxora y elige las dos direcciones de traducción en el asistente.
3. Prueba el micrófono y la salida de Discord: guarda silencio dos segundos y luego habla o reproduce audio. La prueba no guarda audio.
4. Aplica la recomendación (NVIDIA + Small o CPU + Base) y descarga solo los modelos que falten para tus opciones.
5. Finaliza tras comprobar los modelos y ambas pruebas de audio. El asistente sigue disponible en el menú; « Más tarde » permite configurar manualmente.

Si Voxora ya está instalado, el instalador lo detecta y ofrece **Actualizar Voxora**. Esta actualización rápida solo reemplaza los archivos de la aplicación; el motor Python, los ajustes y los modelos se conservan. Voxora también puede buscar actualizaciones en **Ayuda y diagnóstico > Actualizar Voxora**: **Buscar actualizaciones** encuentra la última versión de GitHub y **Actualizar ahora** descarga el paquete, verifica su SHA-256, lo instala y reinicia Voxora. Si la versión no tiene paquete de actualización, la tarjeta abre la página de versiones. El instalador es autónomo: no descarga la aplicación. Los modelos de traducción admiten pausa/reanudación; los modelos de voz usan la caché reanudable de Hugging Face. Reinicia una descarga interrumpida para reanudarla. Automático prepara francés, inglés, alemán y español; un idioma de origen concreto limita las descargas a las direcciones necesarias. Algunas traducciones pasan por el inglés.

El archivo de instalación ocupa unos **1,77 GB (1,65 GiB)**. Instala la aplicación sin descargarla. Se necesita internet para los modelos y, si falta, para Microsoft WebView2. El reconocimiento y la traducción funcionan sin conexión una vez preparados los modelos.

Almacenamiento: unos **3,3 GB** para la aplicación, **0,3–1,3 GB** para modelos habituales Base/Small y un archivo de instalación de **1,77 GB**. El instalador exige **7 GB libres**. Los modelos más grandes pueden necesitar más espacio.

### Instalación manual / portátil

El instalador 1.5.3 es la instalación admitida. Instala la aplicación y su motor de Python juntos y no descarga la aplicación. No se publica un ZIP portátil separado para esta versión.

La versión instalada conserva ajustes y modelos en `%LOCALAPPDATA%/Voxora`; una instalación personalizada los guarda en su carpeta `Data`. No copies `data-location.txt` de una instalación a una carpeta portátil.

Requisitos: Windows 10/11 de 64 bits, Microsoft Edge WebView2 y espacio suficiente. Una GPU NVIDIA y un controlador compatibles son opcionales; se puede utilizar la CPU. El rendimiento y la calidad dependen del equipo, el modelo y el audio.

## Uso

1. En Audio, seleccione la misma salida que utiliza Discord y su micrófono.
2. Elija los idiomas de origen y destino en cada columna.
3. Inicie la escucha de la salida y/o del micrófono.
4. Abra las ventanas de subtítulos y personalice cada una por separado en Apariencia.
5. Exporte la vista activa del historial (combinada o por canal) en TXT o JSON.

Los modelos preparados permiten trabajar sin conexión. « Preparar los modelos » necesita internet para descargar los modelos que falten. Los demás idiomas disponibles requieren modelos compatibles. La detección automática puede fallar en frases cortas o con ruido; seleccionar un idioma de origen concreto suele dar resultados más previsibles. El reconocimiento y la traducción pueden contener errores y requieren tiempo de procesamiento.

## Privacidad

El reconocimiento y la traducción se realizan en el equipo. La aplicación no guarda el audio. El historial permanece en memoria salvo que lo exporte; los ajustes y perfiles se guardan localmente. Silenciarse en Discord no detiene la captura del micrófono en Voxora: utilice el botón Detener del canal de micrófono de Voxora.

La interfaz utiliza una página local de WebView2. Windows, WebView2 y las bibliotecas de terceros tienen sus propios comportamientos y condiciones. La descarga de modelos adicionales contacta con sus servicios de alojamiento.

## Código y componentes

Las instrucciones para ejecutar el código fuente están en la [guía en inglés](README.md#run-from-source) y las del lanzador en [BUILD.md](BUILD.md). El EXE por sí solo no es independiente: inicia el Python portátil situado a su lado. Consulte [THIRD_PARTY_NOTICES.md](THIRD_PARTY_NOTICES.md) para conocer los componentes y sus condiciones. Voxora se puede utilizar gratuitamente bajo la [Voxora Free-Use License](LICENSE). Modificar el código específico de Voxora o redistribuirlo requiere el permiso escrito de SaruTeki, sin perjuicio de los derechos legales y las condiciones de GitHub. Se permiten los ajustes y la personalización incluidos en la aplicación. Los componentes de terceros conservan sus propias licencias. No es una licencia de código abierto.

## Informar de errores

Utilice [Issues](https://github.com/SaruTeki/Voxora/issues). Indique la versión de Windows, el modo GPU/CPU y los pasos para reproducir el problema. Elimine conversaciones privadas de las capturas y registros antes de publicarlos.
