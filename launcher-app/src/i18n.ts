// Сгенерировано из launcher/i18n.py (+ новые строки: saved, search, no_results, columns, clear_search, no_engine, in_use).
export type Lang = 'es' | 'en' | 'ru';
export const LANGS: Record<Lang, string> = { es: 'Español', en: 'English', ru: 'Русский' };
export const T: Record<string, Record<Lang, string>> = {
 "subtitle": {
  "ru": "живые обои с Mimi · анимации Typh",
  "en": "live wallpapers with Mimi · animations by Typh",
  "es": "fondos animados con Mimi · animaciones de Typh"
 },
 "autostart": {
  "ru": "запускать с Windows",
  "en": "start with Windows",
  "es": "iniciar con Windows"
 },
 "sound_on": {
  "ru": "Звук: вкл",
  "en": "Sound: on",
  "es": "Sonido: sí"
 },
 "sound_off": {
  "ru": "Звук: выкл",
  "en": "Sound: off",
  "es": "Sonido: no"
 },
 "settings": {
  "ru": "Настройки",
  "en": "Settings",
  "es": "Ajustes"
 },
 "url_hint": {
  "ru": "Ссылка на ролик Typh с YouTube…",
  "en": "Link to a Typh video on YouTube…",
  "es": "Enlace a un video de Typh en YouTube…"
 },
 "add": {
  "ru": "Добавить",
  "en": "Add",
  "es": "Añadir"
 },
 "downloaded": {
  "ru": "скачано",
  "en": "downloaded",
  "es": "descargado"
 },
 "not_downloaded": {
  "ru": "не скачано",
  "en": "not downloaded",
  "es": "no descargado"
 },
 "on_wallpaper": {
  "ru": "на обоях",
  "en": "on desktop",
  "es": "en el escritorio"
 },
 "sec": {
  "ru": "с",
  "en": "s",
  "es": "s"
 },
 "author": {
  "ru": "Автор",
  "en": "Author",
  "es": "Autor"
 },
 "file": {
  "ru": "Файл",
  "en": "File",
  "es": "Archivo"
 },
 "not_yet": {
  "ru": "Ещё не скачано",
  "en": "Not downloaded yet",
  "es": "Aún no descargado"
 },
 "btn_download": {
  "ru": "Скачать (лучшее качество)",
  "en": "Download (best quality)",
  "es": "Descargar (máxima calidad)"
 },
 "btn_apply": {
  "ru": "Поставить на обои",
  "en": "Set as wallpaper",
  "es": "Poner de fondo"
 },
 "btn_lock": {
  "ru": "На экран блокировки",
  "en": "Set on lock screen",
  "es": "Poner en bloqueo"
 },
 "btn_delete": {
  "ru": "Удалить видео",
  "en": "Delete video",
  "es": "Borrar video"
 },
 "note": {
  "ru": "Видео скачиваются только для ваших обоев. Анимации © Typh.",
  "en": "Videos are downloaded for your own wallpaper only. Animations © Typh.",
  "es": "Los videos se descargan solo para tu fondo. Animaciones © Typh."
 },
 "legal_link": {
  "ru": "Авторские права и условия",
  "en": "Copyright & terms",
  "es": "Derechos y condiciones"
 },
 "no_mpv": {
  "ru": "Не найден видеоплеер mpv — без него движок обоев не работает. Переустановите Mimi Wallpapers.",
  "en": "The mpv video player was not found — the wallpaper engine needs it. Please reinstall Mimi Wallpapers.",
  "es": "No se encontró el reproductor mpv: el motor de fondos lo necesita. Reinstala Mimi Wallpapers."
 },
 "bad_link": {
  "ru": "Не похоже на ссылку YouTube.",
  "en": "This does not look like a YouTube link.",
  "es": "No parece un enlace de YouTube."
 },
 "already": {
  "ru": "Этот ролик уже есть в каталоге.",
  "en": "This video is already in the catalog.",
  "es": "Este video ya está en el catálogo."
 },
 "checking": {
  "ru": "Проверяю ролик…",
  "en": "Checking the video…",
  "es": "Comprobando el video…"
 },
 "no_info": {
  "ru": "Не удалось получить данные ролика.",
  "en": "Could not get video info.",
  "es": "No se pudo obtener la información del video."
 },
 "only_typh": {
  "ru": "Можно добавлять только ролики с канала Typh (@crispytyph). Этот ролик загружен каналом «{ch}».",
  "en": "Only videos from the Typh channel (@crispytyph) can be added. This one is from “{ch}”.",
  "es": "Solo se pueden añadir videos del canal de Typh (@crispytyph). Este es de «{ch}»."
 },
 "added": {
  "ru": "Добавлено: {t}",
  "en": "Added: {t}",
  "es": "Añadido: {t}"
 },
 "dl_video": {
  "ru": "Скачиваю видео…",
  "en": "Downloading video…",
  "es": "Descargando video…"
 },
 "dl_audio": {
  "ru": "Скачиваю звук…",
  "en": "Downloading audio…",
  "es": "Descargando audio…"
 },
 "dl_merge": {
  "ru": "Склеиваю видео и звук…",
  "en": "Merging video and audio…",
  "es": "Uniendo video y audio…"
 },
 "dl_preview": {
  "ru": "Готовлю превью…",
  "en": "Preparing preview…",
  "es": "Preparando vista previa…"
 },
 "dl_done": {
  "ru": "Скачано. Можно ставить на обои.",
  "en": "Downloaded. Ready to set as wallpaper.",
  "es": "Descargado. Listo para poner de fondo."
 },
 "dl_fail": {
  "ru": "Не удалось скачать. Проверьте интернет и попробуйте ещё раз.",
  "en": "Download failed. Check your internet connection and try again.",
  "es": "Error de descarga. Revisa tu conexión e inténtalo de nuevo."
 },
 "applied": {
  "ru": "Обои установлены и крутятся по кругу.",
  "en": "Wallpaper set and looping.",
  "es": "Fondo aplicado en bucle."
 },
 "frame_cut": {
  "ru": "Вырезаю кадр в полном качестве…",
  "en": "Extracting the frame in full quality…",
  "es": "Extrayendo el fotograma en calidad completa…"
 },
 "frame_fail": {
  "ru": "Не удалось вырезать кадр.",
  "en": "Could not extract the frame.",
  "es": "No se pudo extraer el fotograma."
 },
 "lock_ok": {
  "ru": "Экран блокировки обновлён (Win + L, чтобы посмотреть).",
  "en": "Lock screen updated (press Win + L to see it).",
  "es": "Pantalla de bloqueo actualizada (Win + L para verla)."
 },
 "lock_fail": {
  "ru": "Windows не дала сменить экран блокировки.",
  "en": "Windows refused to change the lock screen.",
  "es": "Windows no permitió cambiar la pantalla de bloqueo."
 },
 "delete_q": {
  "ru": "Удалить скачанное видео?",
  "en": "Delete the downloaded video?",
  "es": "¿Borrar el video descargado?"
 },
 "deleted": {
  "ru": "Видео удалено.",
  "en": "Video deleted.",
  "es": "Video borrado."
 },
 "frame_title": {
  "ru": "Кадр для экрана блокировки",
  "en": "Lock screen frame",
  "es": "Fotograma para el bloqueo"
 },
 "frame_ok": {
  "ru": "Поставить этот кадр",
  "en": "Use this frame",
  "es": "Usar este fotograma"
 },
 "of": {
  "ru": "из",
  "en": "of",
  "es": "de"
 },
 "audio_everywhere": {
  "ru": "Звук везде: и в окнах, и во вкладках (по умолчанию — только на рабочем столе)",
  "en": "Sound everywhere: in windows and tabs too (default: desktop only)",
  "es": "Sonido en todas partes: también en ventanas y pestañas (por defecto: solo en el escritorio)"
 },
 "language": {
  "ru": "Язык",
  "en": "Language",
  "es": "Idioma"
 },
 "volume": {
  "ru": "Громкость обоев",
  "en": "Wallpaper volume",
  "es": "Volumen del fondo"
 },
 "save": {
  "ru": "Сохранить",
  "en": "Save",
  "es": "Guardar"
 },
 "close": {
  "ru": "Закрыть",
  "en": "Close",
  "es": "Cerrar"
 },
 "legal_title": {
  "ru": "Авторские права и условия использования",
  "en": "Copyright and terms of use",
  "es": "Derechos de autor y condiciones de uso"
 },
 "saved": {
  "es": "Ajustes guardados",
  "en": "Settings saved",
  "ru": "Настройки сохранены"
 },
 "search": {
  "es": "Buscar video…",
  "en": "Search videos…",
  "ru": "Поиск роликов…"
 },
 "no_results": {
  "es": "Sin resultados para «{q}»",
  "en": "No results for “{q}”",
  "ru": "Ничего не найдено по запросу «{q}»"
 },
 "columns": {
  "es": "Columnas",
  "en": "Columns",
  "ru": "Колонки"
 },
 "clear_search": {
  "es": "Borrar búsqueda",
  "en": "Clear search",
  "ru": "Очистить поиск"
 },
 "no_engine": {
  "es": "No se encontró mimi-engine.exe junto al launcher.",
  "en": "mimi-engine.exe was not found next to the launcher.",
  "ru": "Не найден mimi-engine.exe рядом с лаунчером."
 },
 "in_use": {
  "es": "Este video es el fondo actual: aplica otro antes de borrarlo.",
  "en": "This video is the current wallpaper: apply another one before deleting it.",
  "ru": "Этот ролик сейчас стоит на обоях: сначала примените другой."
 }
};
T.no_tools = {
  es: 'Faltan yt-dlp o ffmpeg: sin ellos no se puede descargar. Ejecuta el instalador de nuevo.',
  en: 'yt-dlp or ffmpeg is missing: downloads are disabled. Run the installer again.',
  ru: 'Не найден yt-dlp или ffmpeg: скачивание недоступно. Запустите установщик ещё раз.',
};
export const TERMS: Record<Lang, string> = {
 "es": "<h3>Condiciones de uso de Mimi Wallpapers</h3>\n<p><b>MimiFanStudio</b> · versión 2.0.1</p>\n<p><b>1. Qué es.</b> Mimi Wallpapers es un proyecto de fans gratuito y sin ánimo de lucro de MimiFanStudio. Te ayuda a poner en el escritorio y en la pantalla de bloqueo fondos hechos con animaciones del personaje Mimi.</p>\n<p><b>2. Derechos de autor de las animaciones.</b> El personaje Mimi y todas las animaciones pertenecen a su creador, el animador <b>Typh</b> (YouTube: @crispytyph). MimiFanStudio es un proyecto de fans independiente. Las imágenes de Mimi y el video incluido en el instalador se usan con permiso de Typh. MimiFanStudio no reclama ningún derecho sobre las obras de Typh. El catálogo se limita a videos del canal oficial de Typh.</p>\n<p><b>3. Solo uso personal.</b> Los videos se descargan en tu equipo únicamente como fondos para uso personal y no comercial. No está permitido redistribuir, subir, vender ni usar comercialmente los videos descargados. Apoya al creador viendo y dando “me gusta” a sus videos en YouTube.</p>\n<p><b>4. Tu responsabilidad.</b> Eres responsable de cumplir las leyes de tu país y las condiciones de YouTube al descargar videos. Si el titular de los derechos pide dejar de usar sus obras, el proyecto se modificará o se cerrará.</p>\n<p><b>5. Software de terceros.</b> La aplicación usa su propio motor de fondos basado en mpv (GPL-2.0+), yt-dlp (Unlicense), FFmpeg (LGPL/GPL) y Qt / PySide6 (LGPL-3.0). Pertenecen a sus respectivos autores.</p>\n<p><b>6. Sin garantía.</b> El software se ofrece “tal cual”, sin garantía de ningún tipo. MimiFanStudio no se hace responsable de daños, pérdida de datos o fallos derivados de su uso.</p>\n<p><b>7. Datos.</b> La aplicación no recopila ni envía datos personales. Acceso a internet: YouTube (miniaturas y videos) y el catálogo winget durante la instalación.</p>\n<p>Al instalar o usar la aplicación aceptas estas condiciones.</p>\n<p>© 2026 MimiFanStudio. Software Mimi Wallpapers. Animaciones y personaje Mimi © Typh.</p>",
 "en": "<h3>Mimi Wallpapers Terms of Use</h3>\n<p><b>MimiFanStudio</b> · version 2.0.1</p>\n<p><b>1. What it is.</b> Mimi Wallpapers is a free, non-commercial fan project by MimiFanStudio. It helps you set wallpapers made from animations featuring the character Mimi on your desktop and lock screen.</p>\n<p><b>2. Copyright of the animations.</b> The character Mimi and all animations belong to their creator, the animator <b>Typh</b> (YouTube: @crispytyph). MimiFanStudio is an independent fan project. Mimi images and the video bundled with the installer are used with Typh’s permission. MimiFanStudio claims no rights to Typh’s works. The catalog is limited to videos from Typh’s official channel.</p>\n<p><b>3. Personal use only.</b> Videos are downloaded to your computer solely as wallpapers for personal, non-commercial use. You may not redistribute, upload, sell or commercially use downloaded videos. Please support the creator by watching and liking the videos on YouTube.</p>\n<p><b>4. Your responsibility.</b> You are responsible for complying with the laws of your country and YouTube’s terms when downloading videos. If the rights holder asks us to stop using their works, the project will be changed or discontinued.</p>\n<p><b>5. Third-party software.</b> The app uses its own wallpaper engine built on mpv (GPL-2.0+), yt-dlp (Unlicense), FFmpeg (LGPL/GPL) and Qt / PySide6 (LGPL-3.0). These belong to their respective authors.</p>\n<p><b>6. No warranty.</b> The software is provided “as is”, without warranty of any kind. MimiFanStudio is not liable for any damage, data loss or malfunction arising from its use.</p>\n<p><b>7. Data.</b> The app does not collect or send personal data. Network access: YouTube (thumbnails and videos) and the winget catalog during setup.</p>\n<p>By installing or using the app you agree to these terms.</p>\n<p>© 2026 MimiFanStudio. Mimi Wallpapers software. Animations and the character Mimi © Typh.</p>",
 "ru": "<h3>Условия использования Mimi Wallpapers</h3>\n<p><b>MimiFanStudio</b> · версия 2.0.1</p>\n<p><b>1. Что это.</b> Mimi Wallpapers — бесплатный некоммерческий фанатский проект MimiFanStudio. Программа помогает поставить на рабочий стол и экран блокировки обои из анимаций с персонажем Mimi.</p>\n<p><b>2. Авторские права на анимации.</b> Персонаж Mimi и все анимации принадлежат их автору, аниматору <b>Typh</b> (YouTube: @crispytyph). MimiFanStudio — независимый фан-проект. Изображения Mimi и первый ролик в установщике используются с разрешения Typh. MimiFanStudio не претендует на какие-либо права на работы Typh. Каталог ограничен роликами с официального канала Typh.</p>\n<p><b>3. Только личное использование.</b> Видео скачиваются на ваш компьютер исключительно как обои для личного некоммерческого использования. Запрещено распространять, выкладывать, продавать скачанные видео или использовать их в коммерческих целях. Пожалуйста, поддерживайте автора: смотрите и лайкайте его ролики на YouTube.</p>\n<p><b>4. Ответственность пользователя.</b> Вы самостоятельно отвечаете за соблюдение законов вашей страны и правил YouTube при скачивании видео. Если правообладатель попросит прекратить использование его работ, проект будет изменён или закрыт.</p>\n<p><b>5. Сторонние программы.</b> Программа использует свой движок обоев на основе mpv (GPL-2.0+), yt-dlp (Unlicense), FFmpeg (LGPL/GPL) и Qt / PySide6 (LGPL-3.0). Права на них принадлежат их авторам.</p>\n<p><b>6. Без гарантий.</b> Программа предоставляется «как есть», без каких-либо гарантий. MimiFanStudio не отвечает за возможные убытки, потерю данных или неполадки, связанные с её использованием.</p>\n<p><b>7. Данные.</b> Программа не собирает и не отправляет личные данные. Обращения в интернет: YouTube (превью и видео) и каталог программ winget при установке.</p>\n<p>Устанавливая или используя программу, вы соглашаетесь с этими условиями.</p>\n<p>© 2026 MimiFanStudio. Программа Mimi Wallpapers. Анимации и персонаж Mimi © Typh.</p>"
};
