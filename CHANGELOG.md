# Changelog

Todas las versiones relevantes de IngeCalc se documentan aquí.

## [Unreleased]

### Fixed

- **Punto de miles en CSV con `;`.** `1.500` se leía como 1,5; ahora es 1500
  cuando la columna tiene comas decimales o todos sus números con punto van en
  grupos de tres. `5.2` y `0.125` siguen siendo decimales.
- **Celdas vacías en columnas de números.** Una celda vacía dejaba toda la
  columna fuera de las fórmulas. Ahora es un dato que falta (`NaN`): `sum`,
  `mean`, `max`, `min`, `median`, `stdev`, `var`, `count`, `cumsum` e `interp`
  la omiten, como Excel, y un índice, `pick`, `lookup` o `vlookup` que pida ese
  dato da un error claro. En Excel y CSV exportados queda como celda vacía.
- **`(T)` y `(C)` en encabezados** ya no se toman como tesla y culombio; la
  columna queda sin unidad (usa `(t)`, `(tf)` o `(degC)`).

## [0.1.9] - 2026-12-06

### Added

- **Importación de datos de CSV y Excel.** Un documento puede guardar tablas
  leídas de archivos `.csv`, `.tsv`, `.txt`, `.xlsx`, `.xlsm`, `.xls` y `.ods`.
  - La tabla queda copiada dentro del `.smj`, así que el documento sigue
    calculando aunque el archivo original se mueva o falte.
  - Una tabla llamada `vigas` da la matriz `vigas` con sus columnas numéricas y
    un vector por columna, como `vigas_Luz` o `vigas_Carga`.
  - En CSV se detecta el separador (`,`, `;` o tabulador) y se acepta la coma
    decimal con `;` o tabulador, como en los archivos de Excel en español.
  - Se reconocen unidades en el encabezado (`Carga (kN/m)`, `Luz [m]`) o en una
    segunda fila.
  - CLI: `ingecalc import-data documento.smj datos.csv --name vigas` y
    `ingecalc refresh-data documento.smj`.
  - Escritorio: **Insertar → + Datos** abre un diálogo con vista previa y
    nombres de variable; la tabla se inserta como una región nueva.
  - La región de tabla avisa cuando el archivo de origen cambió, tiene un botón
    **Actualizar** y un control de filas visibles.
  - Las tablas se exportan a LaTeX, ODT, Excel y PDF.
  - El autocompletado ofrece las tablas importadas y sus columnas numéricas.

- **Funciones para procesar datos**, con nombre en inglés y en español:
  `max`/`min` de un vector, `median`, `stdev`, `var`, `cumsum`,
  `filter`/`find`/`count` con una condición (`filter(x, v, x > 5)`), `pick`,
  `lookup`, `vlookup` (BUSCARV exacto), `interp` (lineal) e `interp2`
  (bilineal). Aparecen en el autocompletado y en la paleta de Estadística.

- **Exportación de resultados.** **Exportar → Resultados CSV** (y
  `ingecalc export doc.smj csv salida.csv`) guarda los vectores y matrices
  calculados como columnas, con `;` y coma decimal. El libro de Excel añade la
  hoja **Resultados** y una hoja **Datos <nombre>** por tabla importada. Los
  dos archivos se pueden volver a importar en IngeCalc.

- **Múltiplos y submúltiplos SI.** El motor reconoce `kN`, `MN`, `kPa`, `MPa`,
  `GPa`, `kN·m` (y `kNm`), `kJ`, `kW`, `mA`, `µs`/`us`, `nm`, `dm` y el resto
  de prefijos de `p` a `G` sobre N, Pa, J, W, V, A, Hz, Ω, C, F, H, S, Wb, T,
  s y m, además de la tonelada `t` y la tonelada fuerza `tf`. Un nombre que ya
  existía (`min`, `cd`, `mm`) conserva su significado, y una variable con el
  mismo nombre que una unidad sigue teniendo prioridad.

- **Unidades en las columnas importadas.** Una columna con una unidad conocida
  en el encabezado da un vector con esa unidad: `vigas_Luz[2]` es `6 m`, el
  momento `for(i, 1, n, vigas_Carga[i]*vigas_Luz[i]^2/8)` sale en kN·m, y
  `max`, `sum`, `mean`, `filter`, `pick`, `lookup` o `interp` conservan la
  unidad. Las condiciones comparan con unidades (`x > 5 m`), `v/(1 m)` quita
  la unidad y los vectores y matrices escritos con cantidades (`[1 m, 250 cm]`)
  también la llevan. El CSV de resultados pone la unidad en el encabezado
  (`M (kN·m)`), y un CSV de una sola columna acepta la coma decimal.

- **Sistema de unidades Estructural** en **Página → Unidades…**: fuerzas en kN,
  momentos en kN·m (no en J), cargas lineales en kN/m, presiones en kPa y
  pesos específicos en kN/m³. Los resultados que ya están en una unidad
  estructural habitual (`MPa`, `N/mm²`, `kN/m²`, `tf`, `mm`, `cm⁴`…) se
  respetan. El modo Personalizado también ofrece kN, MN, tf, kPa, MPa, GPa,
  kJ y kN·m.

### Changed

- Los documentos nuevos usan el sistema de resultados **Estructural** en vez de
  **Métrico (SI)**. Los documentos guardados conservan el sistema que tenían.
- Un índice único sobre un vector (una fila o una columna) devuelve el
  elemento: `[10;20;30][2] = 20`. En matrices de varias filas y columnas,
  `A[i]` sigue devolviendo la fila `i`.

## [0.1.8] - 2026-11-20

### Changed

- Un clic en una zona vacía de la hoja coloca el cursor de inserción sin crear
  una región. La región matemática se crea al empezar a escribir.
- Con el cursor sobre la hoja, `Enter` desplaza el contenido inferior hacia
  abajo y `Backspace` lo desplaza hacia arriba cuando hay espacio.
- La ayuda integrada y el manual describen el nuevo cursor y el desplazamiento
  de contenido.

## [0.1.7] - 2026-11-17

### Added

- **Exportación a Excel (`.xlsx`)** desde **Exportar → Exportar Excel** y desde
  la CLI (`ingecalc export documento.smj xlsx salida.xlsx`).
  - Hoja **Documento**: vista formateada con títulos, texto, fórmulas y
    resultados, similar al documento.
  - Hoja **Cálculos**: una fila por fórmula, con la expresión original, la
    fórmula Excel equivalente y una celda con la fórmula real.
  - Las definiciones se enlazan por referencia de celda, de modo que al editar
    un valor Excel recalcula el resto.
  - Las expresiones con unidades o funciones no traducibles conservan el valor
    calculado y su unidad.

### Changed

- La ayuda integrada (F1) y `docs/manual.md` describen la exportación a Excel,
  sus hojas y el comportamiento con unidades.
- La lista de publicación exige actualizar la ayuda y el manual antes de cada
  release.

## [0.1.6] - 2026-11-17

### Fixed

- La ayuda integrada (F1) y el manual describen ahora los archivos recientes,
  las versiones del borrador, el aviso de cambios sin guardar, el contador de
  errores, `Tab`/`Shift+Tab`, `Ctrl+Z` local en fórmulas y el zoom con
  `Ctrl` + rueda.
- Se añadió una prueba que comprueba que la ayuda en español e inglés contenga
  estas funciones.

### Changed

- La lista de publicación en `docs/publicacion-github.md` exige actualizar la
  ayuda y el manual antes de cada release.

## [0.1.5] - 2026-11-17

### Added

- Botón **▾ Archivos recientes** junto a Abrir: guarda hasta 8 documentos y
  permite volver a abrirlos con un clic.
- Historial de borradores: instantáneas cada 5 minutos (máximo 10) y menú
  **Versiones** en la pancarta de recuperación.
- Aviso **“Tienes cambios sin guardar”** con opciones Guardar / Descartar /
  Cancelar al crear un documento nuevo, abrir otro archivo o cerrar la ventana.
- Indicador **●** junto al nombre de IngeCalc cuando hay cambios sin guardar.
- Botón **Errores (N)** y contador **N con error** para ir a la siguiente
  fórmula con error.
- Navegación con `Tab` / `Shift+Tab` entre fórmulas.
- Deshacer y rehacer local dentro de cada fórmula con `Ctrl+Z` / `Ctrl+Y`.

### Changed

- `Ctrl+C` / `Ctrl+V` respetan la selección de texto dentro de párrafos; el
  portapapeles de regiones sigue funcionando cuando no hay selección de texto.
- `Ctrl` + rueda cambia el zoom; el porcentaje vuelve al 100 % con un clic.
- Se añadieron `aria-keyshortcuts` y etiquetas accesibles a los botones
  principales.

## [0.1.4] - 2026-11-16

### Changed

- Actualización de dependencias: `zip` 9.5.1, `uuid` 1.29.2, grupo `@tiptap/*`
  3.33.1, `immer` 11.2.10 y `vite` 8.3.8 (desarrollo).
- `zip` corrige `raw_copy_file` para mantener descifrable una entrada cifrada.

## [0.1.3] - 2026-11-11

### Added

- Botón 👁 junto al de fijar en la barra superior para ocultar o mostrar las
  respuestas automáticas verdes. Las regiones que terminan en `=` conservan su
  resultado.

### Changed

- Se retiró del repositorio el ejemplo `examples/dinamico-cisterna.smj`.

## [0.1.2] - 2026-11-11

### Fixed

- Valor absoluto `|x|` en el parser y normalización de `|x|`, `⌊x⌋`, `⌈x⌉`
  y `‖x‖` generados por MathLive.
- Subíndices de varias letras (`p_{y2}` → `p_y2`) al editar fórmulas.
- `log₁₀`, raíces n-ésimas, `arcsin`/`arccos`/`arctan` y sumatorios/productorios
  visuales al convertirlos desde la paleta.

## [0.1.1] - 2026-11-11

### Fixed

- Arranque seguro en Windows cuando `NahimicService` está activo: IngeCalc
  solicita UAC, detiene el servicio, abre la aplicación y lo reactiva.
- Mitigación de puntos de extensión heredados en el proceso principal.
- Documentado el conflicto con `NahimicOSD.dll` y sus alternativas.

## [0.1.0] - 2026-11-08

Primera versión pública. Bundles disponibles para Windows x64, Linux x64
(AppImage/DEB) y macOS Apple Silicon/Intel (DMG).

### Added

- Pestaña **Ayuda** con manual navegable, búsqueda y atajos.
- Botón `?` y atajo `F1` para abrir la ayuda desde cualquier parte.
- Manual de usuario completo en `docs/manual.md`.
- Guía de desarrollo, visión del proyecto y gobernanza.
- `CODEOWNERS` y plantilla de errores de cálculo.
- Documento `.smj`, regiones matemáticas y de texto, unidades, matrices,
  cálculo simbólico, control de flujo, gráficos 2D/3D y exportación
  LaTeX/ODT/PDF.
- Autoguardado, recuperación de borrador y corrector ortográfico.
- Interfaz en español, inglés, francés, hindi, árabe y chino simplificado.

### Changed

- Renombrado público de MathDoc a **IngeCalc**.
- Nuevos paquetes `ingecalc`, `@ingecalc/desktop`, `ingecalc-cli` y
  `ingecalc-desktop`.
- Nuevo identificador Tauri `org.ingecalc.app`.
- Variables de entorno `INGECALC_*`; se mantiene compatibilidad con `MATHDOC_*`.
- Formato de documento `ingecalc-json`; el cargador acepta `mathdoc-json`.
- Identidad visual multidisciplinar con nodos de civil, eléctrica, mecánica e
  hidráulica.
- Documentación de uso, arquitectura, publicación y contribución.
- Dependabot configurado con actualizaciones agrupadas.

### Fixed

- Actualizado `zip` a 9.5.0 para corregir vulnerabilidades de extracción y
  autenticación.
- Documentada la dependencia transitiva `glib 0.18` de Tauri/GTK.

### Removed

- Ejemplo `perlin-clavador.smj` y sus exportaciones generadas.
- Referencias al ejemplo retirado en la documentación.
